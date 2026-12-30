use super::*;
use std::time::{Duration, Instant};

fn shape(text: &str) -> String {
    String::from_utf8(shape_of(text)).expect("the shape of a text is text")
}

fn assert_shapes(cases: &[(&str, &str)]) {
    for (text, wanted) in cases {
        assert_eq!(shape(text), *wanted, "{text:?}");
    }
}

#[test]
fn what_a_string_says_is_blanked() {
    assert_shapes(&[
        (r#"a = "hi there";"#, r#"a = "";"#),
        ("a = 'hi there';", "a = '';"),
        (r#"a = "say \"no\" now"; b"#, r#"a = ""; b"#),
        (r"a = 'it\'s here'; b", "a = ''; b"),
        ("x = \"\"\"one\n\"two\"\n\"\"\"\ny", "x = \"\"\"\"\"\"\ny"),
    ]);
}

#[test]
fn a_template_keeps_only_that_it_has_a_hole() {
    assert_shapes(&[
        ("a = `hi ${name}!`;", "a = `${}`;"),
        ("a = `one\n${two}\n`;", "a = `${}`;"),
        ("a = `one\ntwo`;", "a = ``;"),
        ("a `div` b", "a `div` b"),
    ]);
}

#[test]
fn code_between_two_backtick_spans_is_kept() {
    assert_shapes(&[("a `x` b\nc `y` d", "a `x` b\nc `y` d")]);
}

#[test]
fn what_a_comment_says_is_blanked() {
    assert_shapes(&[
        ("a /* one\ntwo */ b", "a /**/ b"),
        ("a // one \"two\"\nb", "a //\nb"),
        ("// whole line", "//"),
        ("x = 1 # a note\ny", "x = 1 #\ny"),
        ("x = 1\t# a note", "x = 1\t#"),
    ]);
}

#[test]
fn an_address_is_not_a_comment() {
    assert_shapes(&[(
        "see http://example.test/a now",
        "see http://example.test/a now",
    )]);
}

#[test]
fn an_apostrophe_inside_a_word_is_kept() {
    assert_shapes(&[("don't stop, it's fine", "don't stop, it's fine")]);
}

#[test]
fn a_lifetime_is_kept_and_a_letter_in_quotes_is_not() {
    assert_shapes(&[
        ("f<'a>(x: &'a str, 'c')", "f<'a>(x: &'a str, '')"),
        ("f<'a, 'b>(x: &'b str)", "f<'a, 'b>(x: &'b str)"),
        ("cat <<'END'\na", "cat <<''\na"),
    ]);
}

#[test]
fn an_unclosed_opener_is_kept_and_eats_nothing() {
    assert_shapes(&[
        ("a = \"open\nb = 'x'", "a = \"open\nb = ''"),
        ("a = 'open\nb = \"x\"", "a = 'open\nb = \"\""),
        ("a /* open\nc = \"x\"", "a /* open\nc = \"\""),
        ("x = \"\"\"open\ny = 'z'", "x = \"\"\"open\ny = ''"),
        ("x = `open\ny = 'z'", "x = `open\ny = ''"),
    ]);
}

#[test]
fn script_and_style_bodies_are_emptied() {
    assert_shapes(&[
        (
            "<script>\nlet a = \"</p>\";\n</script>\n<p>x</p>",
            "<script></script>\n<p>x</p>",
        ),
        (
            "<style scoped>\na { color: red; }\n</style>\n<p>x</p>",
            "<style scoped></style>\n<p>x</p>",
        ),
    ]);
}

#[test]
fn windows_line_ends_become_plain_ones() {
    assert_shapes(&[
        ("a\r\nb\r\n", "a\nb\n"),
        ("a // one\r\nb", "a //\nb"),
        ("a\rb", "a\rb"),
    ]);
}

#[test]
fn many_unclosed_openers_finish_quickly() {
    let openers = [
        "/*", "\"\"\"", "`", "\"", "'", " '", "\"\\", "<script", "<style>", "// ", " # ", "${",
    ];
    for opener in openers {
        let text = opener.repeat(4 * 1024 / opener.len());
        let started = Instant::now();
        let shaped = shape_of(&text);
        let took = started.elapsed();
        assert!(shaped.len() <= text.len() * 3, "{opener:?}");
        assert!(took < Duration::from_secs(1), "{opener:?}: {took:?}");
    }
}
