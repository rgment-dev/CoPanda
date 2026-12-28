use crate::kind::Kind;
use crate::paste_as::{Content, Form, PREVIEW_CHARS, Rendered, folded, forms_and_previews, render};
use proptest::prelude::*;
use serde_json::Value;

const AS_WRITTEN: &str = r#"{"z":1,"big":123456789012345678901234567890,"dec":0.1000000000000000055511151231257827,"dup":1,"dup":2,"f":1.50,"a":-0,"e":1E+2}"#;

fn json(text: &str) -> Content<'_> {
    Content {
        kind: Some(Kind::Json),
        text: Some(text.into()),
        ..Default::default()
    }
}

fn made(form: Form, text: &str) -> String {
    match render(form, &json(text)) {
        Some(Rendered::Text(made)) => made,
        other => panic!("{form:?} of {text} was {other:?}"),
    }
}

fn token_of(payload: &str) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let encode = |raw: &str| {
        let mut out = String::new();
        for chunk in raw.as_bytes().chunks(3) {
            let buffer = chunk
                .iter()
                .enumerate()
                .fold(0u32, |all, (i, b)| all | u32::from(*b) << (16 - 8 * i));
            for i in 0..=chunk.len() {
                out.push(TABLE[((buffer >> (18 - 6 * i)) & 63) as usize] as char);
            }
        }
        out
    };
    format!("{}.{}.c2ln", encode(r#"{"alg":"HS256"}"#), encode(payload))
}

#[test]
fn minifying_what_has_no_spaces_changes_nothing() {
    assert_eq!(made(Form::JsonMinified, AS_WRITTEN), AS_WRITTEN);
}

#[test]
fn formatting_keeps_the_numbers_and_the_repeated_keys_as_they_were_written() {
    assert_eq!(
        made(Form::JsonPretty, AS_WRITTEN),
        "{\n  \"z\": 1,\n  \"big\": 123456789012345678901234567890,\n  \
         \"dec\": 0.1000000000000000055511151231257827,\n  \"dup\": 1,\n  \"dup\": 2,\n  \
         \"f\": 1.50,\n  \"a\": -0,\n  \"e\": 1E+2\n}"
    );
}

#[test]
fn the_escapes_and_the_marks_inside_a_string_are_left_alone() {
    let text = r#"{"caf\u00e9 \/": "\\\" , : { [ ] }  \n", "\\": ["é😀", "\ud83d\ude00"]}"#;
    assert_eq!(
        made(Form::JsonMinified, text),
        r#"{"caf\u00e9 \/":"\\\" , : { [ ] }  \n","\\":["é😀","\ud83d\ude00"]}"#
    );
    assert_eq!(
        made(Form::JsonPretty, text),
        "{\n  \"caf\\u00e9 \\/\": \"\\\\\\\" , : { [ ] }  \\n\",\n  \"\\\\\": [\n    \"é😀\",\n    \"\\ud83d\\ude00\"\n  ]\n}"
    );
}

#[test]
fn what_is_empty_stays_on_one_line_however_it_was_spaced() {
    let text = "{ \"a\" : { } ,\r\n\t\"b\" : [ \n ] , \"c\" : [ { } , [ ] ] }";
    assert_eq!(
        made(Form::JsonMinified, text),
        r#"{"a":{},"b":[],"c":[{},[]]}"#
    );
    assert_eq!(
        made(Form::JsonPretty, text),
        "{\n  \"a\": {},\n  \"b\": [],\n  \"c\": [\n    {},\n    []\n  ]\n}"
    );
    for alone in ["{}", "[]", "1.50", "\"a b\"", "null"] {
        assert_eq!(made(Form::JsonPretty, alone), alone);
        assert_eq!(made(Form::JsonMinified, alone), alone);
    }
}

#[test]
fn a_table_shows_the_numbers_as_written_and_a_line_for_each_repeated_key() {
    assert_eq!(
        made(Form::JsonTable, AS_WRITTEN),
        "z\t1\nbig\t123456789012345678901234567890\ndec\t0.1000000000000000055511151231257827\n\
         dup\t1\ndup\t2\nf\t1.50\na\t-0\ne\t1E+2"
    );
    assert_eq!(
        made(
            Form::JsonTable,
            r#"[{"n": 1.50, "in": {"x": [ -0, 2.0 ]}}, {"n": 12345678901234567890123}]"#
        ),
        "n\tin\n1.50\t{\"x\":[-0,2.0]}\n12345678901234567890123\t"
    );
}

#[test]
fn a_row_that_repeats_a_key_has_a_column_for_each_time() {
    let text = r#"[{"a": 1, "b": 2, "a": 3}, {"b": 4, "a": 5}]"#;
    assert_eq!(
        made(Form::JsonTable, text),
        "a\tb\ta\n1\t2\t3\n5\t4\t",
        "no value is dropped"
    );
    assert_eq!(
        made(Form::JsonKeys, text),
        "a\nb",
        "the list of keys names each one once"
    );
    assert_eq!(
        made(Form::JsonKeys, AS_WRITTEN),
        "z\nbig\ndec\ndup\nf\na\ne"
    );
}

#[test]
fn a_table_reads_the_text_of_its_keys_and_of_its_strings() {
    assert_eq!(
        made(
            Form::JsonTable,
            r#"{"caf\u00e9": "uno\tdos\ntres \"x\"", "n": null}"#
        ),
        "café\tuno dos tres \"x\"\nn\t"
    );
    assert_eq!(
        made(Form::JsonTable, r#"[{"a\nb": 1, "c\td": 2}]"#),
        "a b\tc d\n1\t2",
        "a key never opens a line or a column of its own"
    );
    assert_eq!(made(Form::JsonKeys, r#"{"caf\u00e9": 1, "": 2}"#), "café\n");
}

#[test]
fn the_claims_of_a_token_are_shown_as_they_were_written() {
    let token = token_of(r#"{"sub":"a\u00f1o","id":12345678901234567890123,"r":1.50,"r":-0}"#);
    let content = Content {
        kind: Some(Kind::Token),
        text: Some(token.into()),
        ..Default::default()
    };
    let claims = "{\n  \"sub\": \"a\\u00f1o\",\n  \"id\": 12345678901234567890123,\n  \"r\": 1.50,\n  \"r\": -0\n}";
    let wanted = Some(Rendered::Text(claims.into()));
    assert_eq!(render(Form::TokenClaims, &content), wanted);
    assert!(forms_and_previews(&content).contains(&(Form::TokenClaims, wanted)));
}

#[test]
fn the_previews_show_the_numbers_as_written_too() {
    let long = format!(r#"[{{"n": 1.50, "s": "{}", "z": -0}}]"#, "ñ ".repeat(9_000));
    for text in [AS_WRITTEN, long.as_str()] {
        for (form, preview) in forms_and_previews(&json(text)) {
            let Some(Rendered::Text(preview)) = preview else {
                panic!("{form:?} has no preview");
            };
            assert_eq!(
                folded(&preview, PREVIEW_CHARS),
                folded(&made(form, text), PREVIEW_CHARS),
                "{form:?}"
            );
        }
    }
}

fn any_value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<String>().prop_map(Value::from),
    ];
    leaf.prop_recursive(5, 48, 6, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..6).prop_map(Value::from),
            prop::collection::vec((any::<String>(), inner), 0..6)
                .prop_map(|pairs| Value::Object(pairs.into_iter().collect())),
        ]
    })
}

proptest! {
    #[test]
    fn plain_values_look_the_way_serde_json_writes_them(value in any_value()) {
        let pretty = serde_json::to_string_pretty(&value).expect("pretty");
        let minified = serde_json::to_string(&value).expect("minified");
        for written in [&pretty, &minified] {
            prop_assert_eq!(&made(Form::JsonPretty, written), &pretty);
            prop_assert_eq!(&made(Form::JsonMinified, written), &minified);
        }
    }
}
