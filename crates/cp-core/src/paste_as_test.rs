use super::*;

fn text_of(kind: Kind, text: &str) -> Content<'_> {
    Content {
        kind: Some(kind),
        text: Some(text.into()),
        ..Default::default()
    }
}

fn rendered(form: Form, content: &Content) -> String {
    match render(form, content).expect("renders") {
        Rendered::Text(text) => text,
        other => panic!("wasn't text: {other:?}"),
    }
}

#[test]
fn every_form_has_a_stable_name_that_comes_back() {
    for form in Form::ALL {
        assert_eq!(Form::from_name(form.as_str()), Some(form));
    }
    let mut names: Vec<&str> = Form::ALL.iter().map(|form| form.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), Form::ALL.len());
    assert_eq!(Form::from_name("Markdown"), None, "the name is exact");
}

#[test]
fn what_was_rendered_can_be_written_back_as_an_item() {
    let text = Rendered::Text("hola".into()).into_item();
    assert_eq!(text.formats[0].id, crate::item::SYNTHETIC_TEXT);
    assert_eq!(
        text.fingerprint(),
        crate::item::Item::plain("hola").fingerprint()
    );
    let jpeg = Rendered::Jpeg(vec![0xFF, 0xD8, 0xFF]).into_item();
    assert_eq!(jpeg.kind, Some(Kind::Image));
    assert_eq!(jpeg.formats[0].id, crate::item::SYNTHETIC_JPEG);
    assert!(matches!(
        jpeg.formats[0].payload,
        crate::item::Payload::Inline(ref bytes) if bytes == &[0xFF, 0xD8, 0xFF]
    ));
    let content = Content {
        text: Some("x".into()),
        ..Default::default()
    };
    let owned = Content {
        text: Some(String::from("propio").into()),
        ..content.clone()
    };
    assert_eq!(
        owned.text.as_deref(),
        Some("propio"),
        "the text can be borrowed or owned"
    );
}

#[test]
fn plain_text_is_offered_as_quote_and_case() {
    assert_eq!(
        forms_for(&text_of(Kind::Text, "hola")),
        vec![Form::TextQuote, Form::TextUpper, Form::TextLower]
    );
    assert!(
        forms_for(&Content::default()).is_empty(),
        "with no text there's nothing to offer"
    );
    let two_lines = text_of(
        Kind::Text,
        "una
otra",
    );
    assert_eq!(
        forms_for(&two_lines),
        vec![
            Form::CodeOneLine,
            Form::TextQuote,
            Form::TextUpper,
            Form::TextLower
        ],
        "joining lines is only offered when there is more than one"
    );
}

#[test]
fn a_quote_marks_every_line_and_keeps_the_empty_ones() {
    let content = text_of(
        Kind::Text,
        "una

otra",
    );
    assert_eq!(
        rendered(Form::TextQuote, &content),
        "> una
>
> otra"
    );
}

#[test]
fn case_forms_change_the_letters_and_nothing_else() {
    let content = text_of(Kind::Text, "Hola Ñandú");
    assert_eq!(rendered(Form::TextUpper, &content), "HOLA ÑANDÚ");
    assert_eq!(rendered(Form::TextLower, &content), "hola ñandú");
}

#[test]
fn a_file_is_also_offered_by_its_name_alone() {
    let content = Content {
        kind: Some(Kind::File),
        paths: vec![
            "C:\\Users\\Mario\\Documentos\\informe.pdf".into(),
            "/tmp/otro.txt".into(),
        ],
        ..Default::default()
    };
    assert_eq!(
        rendered(Form::FileName, &content),
        "informe.pdf
otro.txt"
    );
    let nameless = Content {
        kind: Some(Kind::Folder),
        paths: vec!["/".into()],
        ..Default::default()
    };
    assert!(
        !forms_for(&nameless).contains(&Form::FileName),
        "a path with no name is not offered"
    );
    let padded = Content {
        kind: Some(Kind::File),
        paths: vec!["/tmp/  con espacios.txt  ".into()],
        ..Default::default()
    };
    assert_eq!(
        rendered(Form::FileName, &padded),
        "con espacios.txt",
        "the name arrives clear of spaces"
    );
}

#[test]
fn every_form_that_is_offered_can_be_rendered() {
    let png = tiny_png();
    let jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJjcC0zIn0.firma";
    let contents = [
        Content {
            kind: Some(Kind::Text),
            text: Some("hola".into()),
            html: Some("<b>hola</b>".into()),
            rich: true,
            ..Default::default()
        },
        text_of(Kind::Json, r#"[{"a": 1}, {"b": 2}]"#),
        text_of(Kind::Json, "[1, 2]"),
        text_of(Kind::Color, "hsla(10, 20%, 30%, 40%)"),
        text_of(Kind::Color, "#FFA500"),
        Content {
            title: Some("Ejemplo".into()),
            ..text_of(Kind::Link, "https://ejemplo.test/a b")
        },
        text_of(Kind::Link, "https://localhost/"),
        text_of(Kind::Code, "  x\n  y"),
        text_of(Kind::Token, jwt),
        text_of(Kind::Token, "ghp_not_a_real_token_for_tests_0000000000"),
        Content {
            kind: Some(Kind::Image),
            image: Some(&png),
            ocr: Some("leído"),
            paths: vec!["/tmp/a.png".into()],
            ..Default::default()
        },
    ];
    for content in &contents {
        let forms = forms_for(content);
        assert!(!forms.is_empty(), "{content:?}");
        for form in forms {
            assert!(render(form, content).is_some(), "{form:?} on {content:?}");
        }
    }
}

#[test]
fn a_rich_text_offers_plain_and_markdown_only_with_html() {
    let with_html = Content {
        kind: Some(Kind::Text),
        text: Some("hola".into()),
        html: Some("<b>hola</b>".into()),
        rich: true,
        ..Default::default()
    };
    assert_eq!(
        forms_for(&with_html),
        vec![
            Form::PlainText,
            Form::Markdown,
            Form::TextQuote,
            Form::TextUpper,
            Form::TextLower
        ]
    );
    assert_eq!(rendered(Form::Markdown, &with_html), "**hola**");
    let spaced = Content {
        text: Some("  hola \n".into()),
        ..with_html.clone()
    };
    assert_eq!(
        rendered(Form::PlainText, &spaced),
        "  hola \n",
        "plain text is delivered exactly as copied, untrimmed"
    );
    let rtf_only = Content {
        rich: true,
        ..text_of(Kind::Text, "hola")
    };
    assert_eq!(
        forms_for(&rtf_only),
        vec![
            Form::PlainText,
            Form::TextQuote,
            Form::TextUpper,
            Form::TextLower
        ]
    );
}

#[test]
fn json_is_offered_formatted_minified_by_keys_and_as_a_table() {
    let content = text_of(
        Kind::Json,
        r#"{"b": 1, "a": {"x": [1, 2]}, "c": "hola\tque tal"}"#,
    );
    assert_eq!(
        forms_for(&content),
        vec![
            Form::JsonPretty,
            Form::JsonMinified,
            Form::JsonKeys,
            Form::JsonTable
        ]
    );
    assert_eq!(
        rendered(Form::JsonPretty, &content),
        "{\n  \"b\": 1,\n  \"a\": {\n    \"x\": [\n      1,\n      2\n    ]\n  },\n  \"c\": \"hola\\tque tal\"\n}",
        "in the order the keys were in"
    );
    assert_eq!(
        rendered(Form::JsonMinified, &content),
        r#"{"b":1,"a":{"x":[1,2]},"c":"hola\tque tal"}"#
    );
    assert_eq!(rendered(Form::JsonKeys, &content), "b\na\nc");
    assert_eq!(
        rendered(Form::JsonTable, &content),
        "b\t1\na\t{\"x\":[1,2]}\nc\thola que tal",
        "a tab between key and value; nested ones go minified"
    );
}

#[test]
fn a_list_of_objects_becomes_a_table_with_a_header() {
    let content = text_of(
        Kind::Json,
        r#"[{"name": "ana", "age": 3}, {"name": "bo", "city": "Lima"}]"#,
    );
    assert_eq!(rendered(Form::JsonKeys, &content), "name\nage\ncity");
    assert_eq!(
        rendered(Form::JsonTable, &content),
        "name\tage\tcity\nana\t3\t\nbo\t\tLima",
        "the columns are the union of the keys; what's missing stays empty"
    );
}

#[test]
fn json_that_is_not_an_object_has_no_keys_and_no_table() {
    let content = text_of(Kind::Json, "[1, 2, 3]");
    assert_eq!(
        forms_for(&content),
        vec![Form::JsonPretty, Form::JsonMinified]
    );
    assert_eq!(render(Form::JsonKeys, &content), None);
    let broken = text_of(Kind::Json, "{no es json}");
    assert!(forms_for(&broken).is_empty());
}

#[test]
fn nesting_right_up_to_serde_jsons_depth_limit_still_renders() {
    let depth = 127;
    let nested = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
    assert_eq!(crate::kind::classify_text(&nested), Kind::Json);
    let content = text_of(Kind::Json, &nested);
    let pretty = rendered(Form::JsonPretty, &content);
    assert!(pretty.starts_with("[\n"));
    assert!(pretty.trim_end().ends_with(']'));
}

#[test]
fn one_level_past_serde_jsons_depth_limit_is_still_called_json_but_offers_no_json_form() {
    let depth = 128;
    let nested = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
    assert_eq!(
        crate::kind::classify_text(&nested),
        Kind::Json,
        "classify_text only checks that the brackets balance, so it keeps calling \
         this JSON regardless of depth"
    );
    let content = text_of(Kind::Json, &nested);
    assert!(
        forms_for(&content).is_empty(),
        "serde_json::from_str refuses anything past 127 levels of nesting, so the item \
         is tagged as JSON but paste-as offers none of the JSON forms for it, with \
         nothing telling the person why it has no conversions"
    );
}

#[test]
fn a_colour_goes_round_the_three_notations() {
    let content = text_of(Kind::Color, "#FF8800");
    assert_eq!(
        forms_for(&content),
        vec![
            Form::ColorHex,
            Form::ColorRgb,
            Form::ColorHsl,
            Form::ColorName
        ]
    );
    assert_eq!(rendered(Form::ColorHex, &content), "#FF8800");
    assert_eq!(rendered(Form::ColorRgb, &content), "rgb(255, 136, 0)");
    assert_eq!(rendered(Form::ColorHsl, &content), "hsl(32, 100%, 50%)");
    assert_eq!(
        rendered(Form::ColorHex, &text_of(Kind::Color, "rgb(255, 136, 0)")),
        "#FF8800"
    );
    assert_eq!(
        rendered(Form::ColorRgb, &text_of(Kind::Color, "hsl(32, 100%, 50%)")),
        "rgb(255, 136, 0)"
    );
    assert_eq!(
        rendered(Form::ColorHex, &text_of(Kind::Color, "#f80")),
        "#FF8800"
    );
}

#[test]
fn a_colour_that_has_a_css_name_is_called_by_it() {
    for (text, name) in [
        ("#FFA500", "orange"),
        ("#ffa500", "orange"),
        ("rgb(255, 0, 0)", "red"),
        ("hsl(0, 0%, 50%)", "gray"),
        ("#000", "black"),
        ("#fff", "white"),
        ("#663399", "rebeccapurple"),
        ("rgba(255, 165, 0, 1)", "orange"),
    ] {
        assert_eq!(rendered(Form::ColorName, &text_of(Kind::Color, text)), name);
    }
}

#[test]
fn a_colour_close_to_a_name_borrows_it() {
    for (text, name) in [
        ("#FF8800", "darkorange"),
        ("#FF9500", "darkorange"),
        ("#FFCC00", "gold"),
        ("#050505", "black"),
        ("#FEFEFE", "white"),
        ("#F0F0F0", "whitesmoke"),
        ("#0000CC", "mediumblue"),
    ] {
        assert_eq!(rendered(Form::ColorName, &text_of(Kind::Color, text)), name);
    }
}

#[test]
fn a_colour_far_from_every_name_is_not_offered_one() {
    for text in [
        "#123456", "#3B82F6", "#1DB954", "#222222", "#00CC00", "#CC0000",
    ] {
        let content = text_of(Kind::Color, text);
        assert!(!forms_for(&content).contains(&Form::ColorName), "{text}");
        assert_eq!(render(Form::ColorName, &content), None, "{text}");
    }
}

#[test]
fn a_translucent_colour_has_no_name() {
    for text in [
        "#FF880080",
        "rgba(255, 165, 0, 0.5)",
        "hsla(39, 100%, 50%, 99%)",
    ] {
        let content = text_of(Kind::Color, text);
        assert!(!forms_for(&content).contains(&Form::ColorName), "{text}");
        assert_eq!(render(Form::ColorName, &content), None, "{text}");
    }
}

#[test]
fn the_spelling_that_wins_is_the_common_one() {
    for (text, name) in [
        ("#00FFFF", "cyan"),
        ("#FF00FF", "magenta"),
        ("#808080", "gray"),
        ("#2F4F4F", "darkslategray"),
        ("#A9A9A9", "darkgray"),
    ] {
        assert_eq!(rendered(Form::ColorName, &text_of(Kind::Color, text)), name);
    }
}

#[test]
fn the_named_table_has_no_two_names_for_one_colour() {
    let mut values: Vec<[u8; 3]> = NAMED.iter().map(|(_, rgb)| *rgb).collect();
    values.sort_unstable();
    values.dedup();
    assert_eq!(values.len(), NAMED.len());
    for (name, _) in NAMED {
        assert!(name.bytes().all(|b| b.is_ascii_lowercase()), "{name}");
    }
}

#[test]
fn the_distance_is_a_metric_that_weighs_green_most() {
    assert_eq!(redmean_squared([0, 0, 0], [0, 0, 0]), 0);
    assert_eq!(
        redmean_squared([10, 20, 30], [40, 50, 60]),
        redmean_squared([40, 50, 60], [10, 20, 30])
    );
    let red = redmean_squared([128, 0, 0], [128 + 15, 0, 0]);
    let green = redmean_squared([0, 128, 0], [0, 128 + 15, 0]);
    let blue = redmean_squared([0, 0, 128], [0, 0, 128 + 15]);
    assert!(green > red && green > blue);
    assert!(
        redmean_squared([250, 0, 0], [235, 0, 0]) > redmean_squared([10, 0, 0], [25, 0, 0]),
        "a difference in red weighs more where there is a lot of red"
    );
    assert!(
        redmean_squared([250, 0, 0], [250, 0, 15]) < redmean_squared([10, 0, 0], [10, 0, 15]),
        "and one in blue weighs more where there is little red"
    );
    assert_eq!(
        redmean_squared([255, 0, 0], [240, 0, 0]),
        (1024 + 495) * 225
    );
    assert_eq!(
        redmean_squared([0, 0, 255], [0, 0, 240]),
        (1024 + 510) * 225
    );
    assert!(named_color(parse_color("#FF9500").unwrap()).is_some());
    assert_eq!(NAME_WITHIN, 30);
}

#[test]
fn transparency_survives_every_notation() {
    let content = text_of(Kind::Color, "rgba(255, 136, 0, 0.5)");
    assert_eq!(rendered(Form::ColorHex, &content), "#FF880080");
    assert_eq!(rendered(Form::ColorRgb, &content), "rgba(255, 136, 0, 0.5)");
    assert_eq!(
        rendered(Form::ColorHsl, &content),
        "hsla(32, 100%, 50%, 0.5)"
    );
    assert_eq!(
        rendered(Form::ColorRgb, &text_of(Kind::Color, "#FF880080")),
        "rgba(255, 136, 0, 0.5)"
    );
}

#[test]
fn grey_has_no_hue_and_the_extremes_do_not_divide_by_zero() {
    assert_eq!(
        rendered(Form::ColorHsl, &text_of(Kind::Color, "#808080")),
        "hsl(0, 0%, 50%)"
    );
    assert_eq!(
        rendered(Form::ColorHsl, &text_of(Kind::Color, "#000000")),
        "hsl(0, 0%, 0%)"
    );
    assert_eq!(
        rendered(Form::ColorHsl, &text_of(Kind::Color, "#FFFFFF")),
        "hsl(0, 0%, 100%)"
    );
    assert_eq!(
        rendered(
            Form::ColorRgb,
            &text_of(Kind::Color, "hsl(400, 150%, -10%)")
        ),
        "rgb(0, 0, 0)",
        "out of range it gets clamped, not broken"
    );
}

#[test]
fn every_sextant_of_the_hue_wheel_round_trips_against_a_reference_table() {
    for (hex, hsl) in [
        ("#FF0000", "hsl(0, 100%, 50%)"),
        ("#FFFF00", "hsl(60, 100%, 50%)"),
        ("#00FF00", "hsl(120, 100%, 50%)"),
        ("#00FFFF", "hsl(180, 100%, 50%)"),
        ("#0000FF", "hsl(240, 100%, 50%)"),
        ("#FF00FF", "hsl(300, 100%, 50%)"),
        ("#FF0080", "hsl(330, 100%, 50%)"),
        ("#80FF00", "hsl(90, 100%, 50%)"),
        ("#00FF80", "hsl(150, 100%, 50%)"),
        ("#0080FF", "hsl(210, 100%, 50%)"),
        ("#8000FF", "hsl(270, 100%, 50%)"),
        ("#3498DB", "hsl(204, 70%, 53%)"),
        ("#2ECC71", "hsl(145, 63%, 49%)"),
        ("#9B59B6", "hsl(283, 39%, 53%)"),
        ("#E67E22", "hsl(28, 80%, 52%)"),
        ("#1A0B2E", "hsl(266, 61%, 11%)"),
        ("#F0E68C", "hsl(54, 77%, 75%)"),
    ] {
        assert_eq!(
            rendered(Form::ColorHsl, &text_of(Kind::Color, hex)),
            hsl,
            "{hex}"
        );
    }
    for (hsl, hex) in [
        ("hsl(0, 100%, 50%)", "#FF0000"),
        ("hsl(60, 100%, 50%)", "#FFFF00"),
        ("hsl(120, 100%, 50%)", "#00FF00"),
        ("hsl(180, 100%, 50%)", "#00FFFF"),
        ("hsl(240, 100%, 50%)", "#0000FF"),
        ("hsl(300, 100%, 50%)", "#FF00FF"),
        ("hsl(330, 100%, 50%)", "#FF0080"),
        ("hsl(32, 50%, 50%)", "#BF8440"),
        ("hsl(210, 40%, 70%)", "#94B2D1"),
        ("hsl(90, 60%, 30%)", "#4D7A1F"),
        ("hsl(270, 25%, 80%)", "#CCBFD9"),
        ("hsl(15, 80%, 20%)", "#5C1F0A"),
        ("hsl(400, 50%, 50%)", "#BF9540"),
        ("hsl(-60, 100%, 50%)", "#FF00FF"),
    ] {
        assert_eq!(
            rendered(Form::ColorHex, &text_of(Kind::Color, hsl)),
            hex,
            "{hsl}"
        );
    }
}

#[test]
fn short_and_eight_digit_hex_expand_digit_by_digit() {
    assert_eq!(
        rendered(Form::ColorRgb, &text_of(Kind::Color, "#0af")),
        "rgb(0, 170, 255)"
    );
    assert_eq!(
        rendered(Form::ColorRgb, &text_of(Kind::Color, "#FF880099")),
        "rgba(255, 136, 0, 0.6)"
    );
    assert_eq!(
        rendered(Form::ColorRgb, &text_of(Kind::Color, "#12345678")),
        "rgba(18, 52, 86, 0.47)"
    );
    assert_eq!(
        rendered(
            Form::ColorHex,
            &text_of(Kind::Color, "hsla(200, 50%, 40%, 0.25)")
        ),
        "#33779940"
    );
}

#[test]
fn a_colour_that_does_not_parse_offers_nothing_extra() {
    assert!(forms_for(&text_of(Kind::Color, "#GGGGGG")).is_empty());
    assert_eq!(parse_color("rgb(1, 2)"), None);
    assert_eq!(parse_color("hsl(1, 2, 3, 4, 5)"), None);
    assert_eq!(parse_color("#12345"), None);
}

#[test]
fn a_link_is_offered_as_markdown_domain_and_with_its_title() {
    let bare = text_of(Kind::Link, "https://www.ejemplo.test/ruta?x=1#f");
    assert_eq!(forms_for(&bare), vec![Form::LinkMarkdown, Form::LinkDomain]);
    assert_eq!(
        rendered(Form::LinkMarkdown, &bare),
        "[https://www.ejemplo.test/ruta?x=1#f](https://www.ejemplo.test/ruta?x=1#f)"
    );
    assert_eq!(rendered(Form::LinkDomain, &bare), "ejemplo.test");
    assert_eq!(
        rendered(
            Form::LinkDomain,
            &text_of(Kind::Link, "https://EJEMPLO.TEST/X")
        ),
        "ejemplo.test",
        "a domain does not distinguish case"
    );
    let titled = Content {
        title: Some(" Ejemplo, la página ".into()),
        ..bare.clone()
    };
    assert_eq!(forms_for(&titled).last(), Some(&Form::LinkTitled));
    assert_eq!(
        rendered(Form::LinkMarkdown, &titled),
        "[Ejemplo, la página](https://www.ejemplo.test/ruta?x=1#f)"
    );
    assert_eq!(
        rendered(Form::LinkTitled, &titled),
        "Ejemplo, la página — https://www.ejemplo.test/ruta?x=1#f"
    );
}

#[test]
fn the_domain_drops_credentials_port_and_path_but_not_a_subdomain() {
    assert_eq!(
        domain_of("https://user:pw@api.ejemplo.test:8443/v1"),
        Some("api.ejemplo.test")
    );
    assert_eq!(
        domain_of("ftp://files.ejemplo.test"),
        Some("files.ejemplo.test")
    );
    assert_eq!(
        domain_of("mailto:alguien@ejemplo.test"),
        Some("ejemplo.test")
    );
    assert_eq!(
        domain_of("https://localhost:3000/"),
        None,
        "no dot means no domain"
    );
    assert_eq!(domain_of("https://"), None);
    assert_eq!(domain_of(""), None);
    assert_eq!(
        domain_of("192.168.0.1:8080"),
        Some("192.168.0.1"),
        "with no scheme, what's before the port is the host"
    );
    assert_eq!(
        domain_of("https://ejemplo.test:abc/"),
        Some("ejemplo.test:abc"),
        "a port that is not a number is not trimmed off"
    );
    assert_eq!(domain_of("https://ejemplo.test:/"), Some("ejemplo.test:"));
    assert_eq!(
        domain_of(":ejemplo.test"),
        Some(":ejemplo.test"),
        "an empty scheme is no scheme"
    );
}

#[test]
fn code_can_be_one_line_a_block_or_dedented() {
    let source = "    fn main() {\n        println!(\"hola\");\n    }\n";
    let content = text_of(Kind::Code, source);
    assert_eq!(
        forms_for(&content),
        vec![Form::CodeOneLine, Form::CodeBlock, Form::CodeDedented]
    );
    assert_eq!(
        rendered(Form::CodeOneLine, &content),
        "fn main() { println!(\"hola\"); }"
    );
    assert_eq!(
        rendered(Form::CodeBlock, &content),
        "```\nfn main() {\n        println!(\"hola\");\n    }\n```"
    );
    assert_eq!(
        rendered(Form::CodeDedented, &content),
        "fn main() {\n    println!(\"hola\");\n}\n",
        "what's stripped is only what every line shares, nothing more"
    );
    assert_eq!(
        dedent("\n  a\n\n    b\n"),
        "\na\n\n  b\n",
        "empty lines don't count"
    );
}

#[test]
fn a_token_becomes_a_header_or_a_curl_and_a_jwt_shows_its_claims() {
    let opaque = text_of(Kind::Token, "ghp_not_a_real_token_for_tests_0000000000");
    assert_eq!(forms_for(&opaque), vec![Form::TokenHeader, Form::TokenCurl]);
    assert_eq!(
        rendered(Form::TokenHeader, &opaque),
        "Authorization: Bearer ghp_not_a_real_token_for_tests_0000000000"
    );
    assert_eq!(
        rendered(Form::TokenCurl, &opaque),
        "curl -H 'Authorization: Bearer ghp_not_a_real_token_for_tests_0000000000' \"$URL\""
    );
    let jwt = text_of(
        Kind::Token,
        "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJjcC0zIiwiZW52Ijoic3RhZ2luZyJ9.firma",
    );
    assert_eq!(forms_for(&jwt).last(), Some(&Form::TokenClaims));
    assert_eq!(
        rendered(Form::TokenClaims, &jwt),
        "{\n  \"sub\": \"cp-3\",\n  \"env\": \"staging\"\n}"
    );
}

fn tiny_png() -> Vec<u8> {
    let mut out = Vec::new();
    let mut image = image::RgbaImage::new(2, 2);
    image.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
    image.put_pixel(1, 0, image::Rgba([0, 0, 0, 0]));
    image.put_pixel(0, 1, image::Rgba([0, 255, 0, 255]));
    image.put_pixel(1, 1, image::Rgba([0, 0, 255, 128]));
    image
        .write_with_encoder(image::codecs::png::PngEncoder::new(&mut out))
        .expect("png");
    out
}

fn solid_png(pixel: [u8; 4]) -> Vec<u8> {
    let mut out = Vec::new();
    let image = image::RgbaImage::from_pixel(16, 16, image::Rgba(pixel));
    image
        .write_with_encoder(image::codecs::png::PngEncoder::new(&mut out))
        .expect("png");
    out
}

fn middle_of_jpeg(bytes: &[u8]) -> [u8; 3] {
    assert_eq!(&bytes[..2], &[0xFF, 0xD8], "JPEG header");
    let back = image::load_from_memory(bytes).expect("reads").to_rgb8();
    back.get_pixel(8, 8).0
}

#[test]
fn an_image_is_offered_as_jpeg_and_as_what_was_read_in_it() {
    let png = tiny_png();
    let silent = Content {
        kind: Some(Kind::Image),
        image: Some(&png),
        ..Default::default()
    };
    assert_eq!(forms_for(&silent), vec![Form::ImageJpeg]);
    let read = Content {
        ocr: Some(" Pedido 4417 "),
        ..silent.clone()
    };
    assert_eq!(forms_for(&read), vec![Form::ImageJpeg, Form::ImageOcr]);
    assert_eq!(rendered(Form::ImageOcr, &read), "Pedido 4417");
    let blank = Content {
        ocr: Some("   "),
        ..silent.clone()
    };
    assert_eq!(forms_for(&blank), vec![Form::ImageJpeg]);
}

#[test]
fn the_jpeg_is_a_real_jpeg_with_transparency_laid_on_white() {
    let near = |got: [u8; 3], wanted: [u8; 3]| {
        got.iter()
            .zip(wanted)
            .all(|(got, wanted)| got.abs_diff(wanted) <= 6)
    };
    let jpeg_of_solid = |pixel: [u8; 4]| {
        let png = solid_png(pixel);
        let content = Content {
            image: Some(&png),
            ..Default::default()
        };
        match render(Form::ImageJpeg, &content) {
            Some(Rendered::Jpeg(bytes)) => middle_of_jpeg(&bytes),
            other => panic!("no JPEG came out: {other:?}"),
        }
    };
    assert!(
        near(jpeg_of_solid([200, 30, 30, 255]), [200, 30, 30]),
        "opaque untouched"
    );
    assert!(
        near(jpeg_of_solid([0, 0, 0, 0]), [255, 255, 255]),
        "transparent turns white, not black"
    );
    assert!(
        near(jpeg_of_solid([0, 0, 255, 128]), [127, 127, 255]),
        "blue at 50% over white"
    );
    assert!(
        near(jpeg_of_solid([0, 0, 255, 64]), [191, 191, 255]),
        "blue at 25% over white"
    );
    assert!(
        near(jpeg_of_solid([200, 30, 30, 128]), [227, 142, 142]),
        "a muted red at 50% lightens channel by channel"
    );
    assert_eq!(
        render(Form::ImageJpeg, &text_of(Kind::Image, "no bytes")),
        None
    );
    let broken = Content {
        image: Some(b"no es png"),
        ..Default::default()
    };
    assert_eq!(render(Form::ImageJpeg, &broken), None);
}

#[test]
fn a_tiff_from_safari_becomes_a_jpeg_too() {
    let mut tiff = Vec::new();
    let image = image::RgbaImage::from_pixel(16, 16, image::Rgba([10, 200, 30, 255]));
    image
        .write_with_encoder(image::codecs::tiff::TiffEncoder::new(std::io::Cursor::new(
            &mut tiff,
        )))
        .expect("tiff");
    let content = Content {
        kind: Some(Kind::Image),
        image: Some(&tiff),
        ..Default::default()
    };
    let Some(Rendered::Jpeg(bytes)) = render(Form::ImageJpeg, &content) else {
        panic!("a TIFF becomes a JPEG too");
    };
    let middle = middle_of_jpeg(&bytes);
    assert!(
        middle[0].abs_diff(10) <= 6 && middle[1].abs_diff(200) <= 6 && middle[2].abs_diff(30) <= 6,
        "{middle:?}"
    );
}

#[test]
fn a_null_cell_is_empty_in_the_table() {
    let content = text_of(Kind::Json, r#"[{"a": null, "b": true}]"#);
    assert_eq!(rendered(Form::JsonTable, &content), "a\tb\n\ttrue");
    assert_eq!(
        rendered(Form::JsonTable, &text_of(Kind::Json, r#"{"k": null}"#)),
        "k\t"
    );
}

#[test]
fn files_are_offered_by_their_paths() {
    let content = Content {
        kind: Some(Kind::File),
        paths: vec!["/tmp/uno.txt".into(), "/tmp/dos.txt".into()],
        ..Default::default()
    };
    assert_eq!(forms_for(&content), vec![Form::Path, Form::FileName]);
    assert_eq!(rendered(Form::Path, &content), "/tmp/uno.txt\n/tmp/dos.txt");
}

#[test]
fn a_form_that_does_not_apply_renders_nothing() {
    let plain = text_of(Kind::Text, "hola");
    for form in [
        Form::Markdown,
        Form::JsonPretty,
        Form::ColorHex,
        Form::LinkDomain,
        Form::TokenClaims,
        Form::ImageJpeg,
        Form::ImageOcr,
    ] {
        assert_eq!(render(form, &plain), None, "{form:?}");
    }
}

#[test]
fn percentages_in_rgb_channels_and_in_alpha_are_scaled() {
    assert_eq!(
        rendered(Form::ColorHex, &text_of(Kind::Color, "rgb(100%, 0%, 50%)")),
        "#FF0080"
    );
    assert_eq!(
        rendered(Form::ColorRgb, &text_of(Kind::Color, "rgba(0, 0, 0, 50%)")),
        "rgba(0, 0, 0, 0.5)"
    );
    assert_eq!(
        rendered(
            Form::ColorHsl,
            &text_of(Kind::Color, "hsla(0, 100%, 50%, 25%)")
        ),
        "hsla(0, 100%, 50%, 0.25)"
    );
}

#[test]
fn dedent_counts_characters_not_bytes_and_only_strips_what_every_line_shares() {
    assert_eq!(
        dedent("\u{a0}\u{a0}x\n   y"),
        "\u{a0}\u{a0}x\n   y",
        "nothing in common"
    );
    assert_eq!(dedent("\u{a0}\u{a0}x\n\u{a0}\u{a0}\u{a0}y"), "x\n\u{a0}y");
    assert_eq!(dedent("\tx\n\t\ty"), "x\n\ty");
    assert_eq!(
        dedent("\tx\n  y"),
        "\tx\n  y",
        "a tab and spaces are not the same"
    );
    assert_eq!(
        dedent("  x\n \n  y"),
        "x\n\ny",
        "a short blank line does not get in the way"
    );
}

#[test]
fn a_curl_form_cannot_break_out_of_its_quotes() {
    let odd = Content {
        kind: Some(Kind::Token),
        text: Some("abc'; rm -rf / #".into()),
        ..Default::default()
    };
    assert_eq!(
        rendered(Form::TokenCurl, &odd),
        "curl -H 'Authorization: Bearer abc'\\''; rm -rf / #' \"$URL\""
    );
}

#[test]
fn a_markdown_link_survives_odd_urls_and_titles() {
    let spaced = Content {
        title: Some(" [Sección] ".into()),
        ..text_of(Kind::Link, "https://ejemplo.test/a b(c)")
    };
    assert_eq!(
        rendered(Form::LinkMarkdown, &spaced),
        "[Sección](<https://ejemplo.test/a b(c)>)"
    );
    let blank_title = Content {
        title: Some("   ".into()),
        ..text_of(Kind::Link, "https://ejemplo.test")
    };
    assert_eq!(
        rendered(Form::LinkMarkdown, &blank_title),
        "[https://ejemplo.test](https://ejemplo.test)"
    );
    assert!(!forms_for(&blank_title).contains(&Form::LinkTitled));
    assert!(!forms_for(&text_of(Kind::Link, "https://localhost/")).contains(&Form::LinkDomain));
}

#[test]
fn a_code_fence_is_always_longer_than_any_backticks_inside() {
    assert_eq!(
        rendered(Form::CodeBlock, &text_of(Kind::Code, "x")),
        "```\nx\n```"
    );
    assert_eq!(
        rendered(Form::CodeBlock, &text_of(Kind::Code, "a ``` b")),
        "````\na ``` b\n````"
    );
    assert_eq!(
        rendered(Form::CodeBlock, &text_of(Kind::Code, "`````")),
        "``````\n`````\n``````"
    );
}

#[test]
fn plain_is_the_text_whether_or_not_it_came_styled() {
    let styled = Content {
        rich: true,
        html: Some("<b>hola</b>".into()),
        ..text_of(Kind::Text, "hola")
    };
    assert_eq!(plainest(&styled), Some(Form::PlainText));
    assert_eq!(
        plainest(&text_of(Kind::Json, "{\"a\":1}")),
        Some(Form::PlainText)
    );
    assert_eq!(
        plainest(&text_of(Kind::Link, "https://a.test")),
        Some(Form::PlainText)
    );
}

#[test]
fn plain_from_a_picture_is_the_text_read_in_it() {
    let png = [0u8; 4];
    let read = Content {
        kind: Some(Kind::Image),
        text: Some("alt".into()),
        image: Some(&png),
        ocr: Some(" Factura 10 "),
        ..Default::default()
    };
    assert_eq!(plainest(&read), Some(Form::ImageOcr));
    let unread = Content {
        kind: Some(Kind::Image),
        image: Some(&png),
        ocr: Some("   "),
        ..Default::default()
    };
    assert_eq!(plainest(&unread), None);
}

#[test]
fn plain_from_files_is_where_they_live() {
    let files = Content {
        kind: Some(Kind::File),
        paths: vec!["/tmp/a.txt".into(), "/tmp/b.txt".into()],
        ..Default::default()
    };
    assert_eq!(plainest(&files), Some(Form::Path));
    let named_by_finder = Content {
        text: Some("a.txt".into()),
        ..files
    };
    assert_eq!(plainest(&named_by_finder), Some(Form::Path));
    assert_eq!(plainest(&Content::default()), None);
    assert_eq!(plainest(&text_of(Kind::Text, "")), None);
    assert_eq!(
        plainest(&text_of(Kind::Text, " \n\t ")),
        Some(Form::PlainText)
    );
}

fn kind_for(form: Form) -> Kind {
    match form {
        Form::LinkMarkdown | Form::LinkTitled => Kind::Link,
        Form::CodeOneLine | Form::CodeBlock | Form::CodeDedented => Kind::Code,
        Form::TokenHeader | Form::TokenCurl => Kind::Token,
        _ => Kind::Text,
    }
}

fn shown_of(rendered: Option<Rendered>) -> Option<String> {
    match rendered? {
        Rendered::Text(text) => Some(text),
        other => panic!("wasn't text: {other:?}"),
    }
}

fn long_content(form: Form, text: &str, title: Option<&str>) -> Content<'static> {
    Content {
        kind: Some(kind_for(form)),
        text: Some(text.to_owned().into()),
        title: title.map(|title| title.to_owned().into()),
        rich: true,
        ..Default::default()
    }
}

fn assert_cut_like_render(label: &str, text: &str, title: Option<&str>) {
    for form in Form::ALL.into_iter().filter(|form| cut_short(*form)) {
        let content = long_content(form, text, title);
        let whole = shown_of(render(form, &content));
        let cut = shown_of(preview(form, &content));
        assert_eq!(whole.is_some(), cut.is_some(), "{label}: {form:?}");
        if let (Some(whole), Some(cut)) = (whole, cut) {
            assert_eq!(
                folded(&cut, 64),
                folded(&whole, 64),
                "{label}: {form:?} shows something else when cut"
            );
        }
    }
}

fn words_of(bytes: usize) -> String {
    let mut out = String::new();
    while out.len() < bytes {
        out.push_str("lorem ípsum dólar 日本語 sit 😀 ñandú amet\tconsectetur\n");
    }
    out
}

#[test]
fn folding_keeps_the_first_chars_with_every_run_of_blanks_as_one_space() {
    assert_eq!(folded("", 5), (String::new(), false));
    assert_eq!(folded("abc", 5), ("abc".into(), false));
    assert_eq!(folded("abcde", 5), ("abcde".into(), false));
    assert_eq!(folded("abcdef", 5), ("abcde".into(), true));
    assert_eq!(folded("a \t\r\n b", 10), ("a b".into(), false));
    assert_eq!(folded("a\u{7}\u{0}b", 10), ("a b".into(), false));
    assert_eq!(
        folded("a\u{a0}b", 10),
        ("a b".into(), false),
        "a hard space is whitespace"
    );
}

#[test]
fn folding_never_starts_with_a_space_and_drops_the_trailing_one() {
    assert_eq!(folded("  \n\tabc", 10), ("abc".into(), false));
    assert_eq!(folded("abc   \n", 10), ("abc".into(), false));
    assert_eq!(folded(" \t\n", 10), (String::new(), false));
}

#[test]
fn folding_counts_the_folded_space_as_a_char() {
    assert_eq!(folded("ab cd", 3), ("ab ".into(), true));
    assert_eq!(folded("ab cd", 4), ("ab c".into(), true));
    assert_eq!(folded("ab cd", 5), ("ab cd".into(), false));
    assert_eq!(folded("ab   ", 3), ("ab".into(), false));
}

#[test]
fn folding_counts_chars_and_not_bytes() {
    assert_eq!(folded("ñandú日本語😀x", 4), ("ñand".into(), true));
    assert_eq!(folded("日本語", 3), ("日本語".into(), false));
    assert_eq!(folded("anything", 0), (String::new(), true));
    assert_eq!(folded("", 0), (String::new(), false));
    assert_eq!(folded("   ", 0), (String::new(), false));
}

#[test]
fn only_the_forms_that_read_text_one_for_one_are_cut_short() {
    let cut: Vec<Form> = Form::ALL
        .into_iter()
        .filter(|form| cut_short(*form))
        .collect();
    assert_eq!(cut.len(), 11);
    for form in Form::ALL {
        if is_json_form(form) {
            assert!(!cut_short(form), "{form:?}");
        }
    }
    assert!(!cut_short(Form::Markdown));
    assert!(!cut_short(Form::ImageJpeg));
    assert!(!cut_short(Form::TokenClaims));
}

#[test]
fn a_short_text_is_previewed_exactly_as_it_is_rendered() {
    let text = "  some words\n  and more words\n";
    for form in Form::ALL.into_iter().filter(|form| cut_short(*form)) {
        let content = long_content(form, text, Some("title"));
        assert_eq!(preview(form, &content), render(form, &content), "{form:?}");
    }
}

#[test]
fn a_long_text_is_previewed_from_a_small_prefix_that_reads_like_the_render() {
    let text = words_of(1 << 20);
    for form in Form::ALL.into_iter().filter(|form| cut_short(*form)) {
        let content = long_content(form, &text, Some("a title"));
        let cut = shown_of(preview(form, &content)).expect("previews");
        assert!(cut.len() < 64 * 1024, "{form:?} made {} bytes", cut.len());
        let whole = shown_of(render(form, &content)).expect("renders");
        assert_eq!(folded(&cut, 64), folded(&whole, 64), "{form:?}");
    }
}

#[test]
fn cutting_unicode_text_at_any_byte_reads_like_the_whole_render() {
    for pad in 0..8 {
        let text = format!("{}{}", "x".repeat(pad), words_of(70_000));
        assert_cut_like_render("unicode", &text, Some("título"));
        assert_cut_like_render("unicode untitled", &text, None);
    }
}

#[test]
fn a_greek_capital_sigma_is_lowercased_the_same_wherever_the_cut_falls() {
    for pad in 0..80 {
        let text = format!("{}{}", "x".repeat(pad), "ΑΣ ΟΔΟΣ ΣΟΦΟΣ ΑΣΑΣ ".repeat(6_000));
        assert_cut_like_render("sigma", &text, None);
    }
    let bare = "Σ".repeat(40_000);
    assert_cut_like_render("only sigmas", &bare, None);
    let spaced = format!("ΑΣ{}ΑΣ", " ".repeat(30_000));
    assert_cut_like_render("sigma then a long gap", &spaced, None);
}

#[test]
fn text_with_windows_line_ends_previews_like_its_render() {
    let text = "line one\r\n  line two\r\n\r\n".repeat(6_000);
    assert_cut_like_render("crlf", &text, Some("t"));
    let lone = "a\r".repeat(50_000);
    assert_cut_like_render("lone returns", &lone, None);
}

#[test]
fn many_blank_lines_and_leading_blanks_do_not_starve_the_preview() {
    let blanks = format!("{}tail words after a lot of nothing", "\n".repeat(100_000));
    assert_cut_like_render("blank lines", &blanks, None);
    let leading = format!("{}{}", " \t\r\n".repeat(30_000), words_of(5_000));
    assert_cut_like_render("leading blanks", &leading, None);
    let content = long_content(Form::PlainText, &leading, None);
    let cut = shown_of(preview(Form::PlainText, &content)).expect("previews");
    assert!(
        folded(&cut, 64).1,
        "it reached far enough to fill the glimpse"
    );
}

#[test]
fn a_long_run_of_backticks_late_in_the_text_still_sets_the_fence() {
    let text = format!(
        "{}{}{}",
        words_of(100_000),
        "`".repeat(12),
        words_of(10_000)
    );
    assert_cut_like_render("fence", &text, None);
    let content = long_content(Form::CodeBlock, &text, None);
    let cut = shown_of(preview(Form::CodeBlock, &content)).expect("previews");
    assert!(
        cut.starts_with(&format!("{}\n", "`".repeat(13))),
        "{:?}",
        &cut[..20]
    );
    let whole = shown_of(render(Form::CodeBlock, &content)).expect("renders");
    assert!(whole.starts_with(&format!("{}\n", "`".repeat(13))));
}

#[test]
fn the_fence_is_one_longer_than_the_longest_run_and_never_shorter_than_three() {
    assert_eq!(fence_for("no ticks"), "```");
    assert_eq!(fence_for("a ` b"), "```");
    assert_eq!(fence_for("a ``` b ````` c"), "``````");
    assert_eq!(fenced_by("x", "````"), "````\nx\n````");
    assert_eq!(fenced("a ``` b"), "````\na ``` b\n````");
}

#[test]
fn the_common_indent_comes_from_a_late_line_too() {
    let mut text = "        let x = 1;\n".repeat(5_000);
    text.push_str("  end\n");
    text.push_str(&"        let y = 2;\n".repeat(5_000));
    assert_cut_like_render("indent", &text, None);
    let content = long_content(Form::CodeDedented, &text, None);
    let cut = shown_of(preview(Form::CodeDedented, &content)).expect("previews");
    let whole = shown_of(render(Form::CodeDedented, &content)).expect("renders");
    assert!(
        cut.starts_with("      let x = 1;\n      let x = 1;"),
        "{:?}",
        &cut[..40]
    );
    assert!(whole.starts_with(&cut[..cut.rfind('\n').expect("a line")]));
    assert_eq!(common_indent(&text), "  ");
}

#[test]
fn the_common_indent_is_shared_by_every_non_blank_line() {
    assert_eq!(common_indent(""), "");
    assert_eq!(common_indent("    a\n\n      b\n"), "    ");
    assert_eq!(common_indent("\ta\n\tb"), "\t");
    assert_eq!(common_indent("\ta\n  b"), "");
    assert_eq!(dedent_by("    a\n      b\n", "    "), "a\n  b\n");
    assert_eq!(dedent_by("  a\n    b", "    "), "a\nb");
}

#[test]
fn a_space_late_in_a_long_link_still_wraps_it_in_angles() {
    let spaced = format!("http://example.com/{} tail", "a".repeat(10_000));
    for title in [Some("T"), None] {
        assert_cut_like_render("link with a space", &spaced, title);
    }
    let content = long_content(Form::LinkMarkdown, &spaced, Some("T"));
    let cut = shown_of(preview(Form::LinkMarkdown, &content)).expect("previews");
    assert!(
        cut.starts_with("[T](<http://example.com/"),
        "{:?}",
        &cut[..30]
    );
    let tight = format!("http://example.com/{}", "a".repeat(10_000));
    let content = long_content(Form::LinkMarkdown, &tight, Some("T"));
    let cut = shown_of(preview(Form::LinkMarkdown, &content)).expect("previews");
    assert!(
        cut.starts_with("[T](http://example.com/"),
        "{:?}",
        &cut[..30]
    );
    for text in [&spaced, &tight] {
        assert_cut_like_render("link", text, Some("A [long] title"));
    }
}

#[test]
fn a_link_with_a_parenthesis_late_on_is_angled_and_without_one_is_not() {
    assert!(angled("a b"));
    assert!(angled("a(b"));
    assert!(angled("a)b"));
    assert!(angled("a<b"));
    assert!(angled("a>b"));
    assert!(!angled("http://a.b/c"));
    assert_eq!(markdown_link_as("x", "u v", true), "[x](<u v>)");
    assert_eq!(markdown_link_as("x", "u v", false), "[x](u v)");
    assert_eq!(markdown_link("x", "u"), "[x](u)");
}

#[test]
fn a_titled_link_is_cut_like_its_render_and_untitled_has_no_such_form() {
    let url = format!("http://example.com/{}", "a".repeat(10_000));
    let titled = long_content(Form::LinkTitled, &url, Some("Title"));
    assert!(shown_of(preview(Form::LinkTitled, &titled)).is_some());
    let untitled = long_content(Form::LinkTitled, &url, None);
    assert_eq!(preview(Form::LinkTitled, &untitled), None);
}

#[test]
fn the_forms_that_are_not_cut_short_are_previewed_by_rendering_them() {
    let content = text_of(Kind::Color, "#ff0000");
    for form in [Form::ColorHex, Form::ColorRgb, Form::ColorName] {
        assert_eq!(preview(form, &content), render(form, &content));
    }
    let long = owned(Kind::Text, words_of(100_000));
    assert_eq!(
        preview(Form::Markdown, &long),
        render(Form::Markdown, &long)
    );
}

fn b64url(raw: &str) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in raw.as_bytes().chunks(3) {
        let mut buffer = 0u32;
        for (i, b) in chunk.iter().enumerate() {
            buffer |= u32::from(*b) << (16 - 8 * i);
        }
        for i in 0..=chunk.len() {
            out.push(TABLE[((buffer >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    out
}

fn jwt_of(payload: &str) -> String {
    format!(
        "{}.{}.c2ln",
        b64url(r#"{"alg":"HS256","typ":"JWT"}"#),
        b64url(payload)
    )
}

fn json_rows(count: usize) -> String {
    let rows: Vec<String> = (0..count)
        .map(|i| {
            format!(
                r#"{{"id":{i},"name":"usér {i}","tags":["a","b"],"on":{},"n":null}}"#,
                i % 2 == 0
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

fn deep_json(levels: usize) -> String {
    format!("{}1{}", "[".repeat(levels), "]".repeat(levels))
}

fn json_content(text: &str) -> Content<'_> {
    text_of(Kind::Json, text)
}

fn assert_previews_read_like_renders(content: &Content) {
    let both = forms_and_previews(content);
    let forms: Vec<Form> = both.iter().map(|(form, _)| *form).collect();
    assert_eq!(forms, forms_for(content));
    for (form, cut) in both {
        let whole = shown_of(render(form, content));
        let cut = shown_of(cut);
        assert_eq!(whole.is_some(), cut.is_some(), "{form:?}");
        if let (Some(whole), Some(cut)) = (whole, cut) {
            assert_eq!(folded(&cut, 64), folded(&whole, 64), "{form:?}");
        }
    }
}

#[test]
fn forms_and_previews_of_json_offer_the_forms_and_read_like_the_renders() {
    let object = format!(
        r#"{{"zeta":1,"alpha":"{}","list":[1,2,3],"nested":{{"k":"v"}}}}"#,
        "x".repeat(50_000)
    );
    let rows = json_rows(5_000);
    let small_rows = json_rows(3);
    let deep = deep_json(100);
    let big_deep = format!(
        r#"{{"a":{},"b":"{}"}}"#,
        deep_json(100),
        "y ".repeat(30_000)
    );
    for text in [
        r#"{"a":1}"#,
        "[1,2,3]",
        "42",
        r#""just a string""#,
        "null",
        "true",
        "{}",
        "[]",
        "[{}]",
        r#"[{"a":1},2]"#,
        r#"[{"":1},{"":2}]"#,
        &object,
        &rows,
        &small_rows,
        &deep,
        &big_deep,
        "not json at all {",
        "",
    ] {
        assert_previews_read_like_renders(&json_content(text));
    }
}

#[test]
fn json_that_is_not_json_offers_nothing_but_likely_forms_guess_all_four() {
    let content = json_content("{ broken");
    assert!(forms_for(&content).is_empty());
    assert!(forms_and_previews(&content).is_empty());
    assert_eq!(
        likely_forms(&content),
        vec![
            Form::JsonPretty,
            Form::JsonMinified,
            Form::JsonKeys,
            Form::JsonTable
        ]
    );
}

#[test]
fn a_json_scalar_has_a_pretty_and_a_minified_form_only() {
    let content = json_content("42");
    assert_eq!(
        forms_for(&content),
        vec![Form::JsonPretty, Form::JsonMinified]
    );
    let both = forms_and_previews(&content);
    assert_eq!(
        both,
        vec![
            (Form::JsonPretty, Some(Rendered::Text("42".into()))),
            (Form::JsonMinified, Some(Rendered::Text("42".into()))),
        ]
    );
}

#[test]
fn the_json_table_is_offered_exactly_when_there_are_keys() {
    for (text, offered) in [
        (r#"{"a":1}"#, true),
        (r#"[{"a":1},{"b":2}]"#, true),
        ("{}", false),
        ("[]", false),
        ("[{}]", false),
        (r#"[{"a":1},3]"#, false),
        ("[1,2]", false),
    ] {
        let content = json_content(text);
        let forms = forms_for(&content);
        assert_eq!(forms.contains(&Form::JsonTable), offered, "{text}");
        assert_eq!(forms.contains(&Form::JsonKeys), offered, "{text}");
        assert_eq!(
            render(Form::JsonTable, &content).is_some(),
            offered,
            "{text}"
        );
    }
}

#[test]
fn forms_and_previews_of_a_token_read_the_claims_once() {
    let payload = format!(
        r#"{{"sub":"cp","roles":[{}]}}"#,
        r#""ñ","b","c","#.repeat(8_000) + r#""z""#
    );
    let token = jwt_of(&payload);
    let content = text_of(Kind::Token, &token);
    assert_previews_read_like_renders(&content);
    let forms = forms_for(&content);
    assert!(forms.contains(&Form::TokenClaims));
    let small = owned(Kind::Token, jwt_of(r#"{"sub":"a"}"#));
    assert_previews_read_like_renders(&small);
    let broken = text_of(Kind::Token, "abc.def");
    assert_previews_read_like_renders(&broken);
    assert!(!forms_for(&broken).contains(&Form::TokenClaims));
}

#[test]
fn forms_and_previews_agree_with_forms_for_on_every_other_kind() {
    let link = Content {
        kind: Some(Kind::Link),
        text: Some("https://Example.com/a b".into()),
        title: Some("Example".into()),
        ..Default::default()
    };
    let color = text_of(Kind::Color, "rgb(255, 0, 0)");
    let code = text_of(Kind::Code, "    fn a() {}\n    fn b() {}\n");
    let plain = Content {
        kind: Some(Kind::Text),
        text: Some("a\nb".into()),
        html: Some("<b>a</b>".into()),
        rich: true,
        paths: vec!["/tmp/x.txt".into()],
        ..Default::default()
    };
    for content in [link, color, code, plain, Content::default()] {
        assert_previews_read_like_renders(&content);
    }
}

#[test]
fn the_likely_forms_hold_every_form_that_is_really_offered() {
    let rows = json_rows(20);
    let jwt = jwt_of(r#"{"sub":"a"}"#);
    let unsigned = jwt.rsplit_once('.').expect("a signature").0.to_owned();
    for content in [
        json_content(&rows),
        json_content("42"),
        json_content("{}"),
        json_content("nope"),
        text_of(Kind::Token, &jwt),
        text_of(Kind::Token, &unsigned),
        text_of(Kind::Token, "plain.looking.thing"),
        text_of(Kind::Text, "a\nb"),
        text_of(Kind::Code, "x"),
        text_of(Kind::Color, "#fff"),
    ] {
        let likely = likely_forms(&content);
        for form in forms_for(&content) {
            assert!(
                likely.contains(&form),
                "{form:?} is offered but not guessed"
            );
        }
    }
}

#[test]
fn the_likely_forms_of_an_array_of_objects_are_the_real_ones() {
    let content = owned(Kind::Json, json_rows(10));
    assert_eq!(likely_forms(&content), forms_for(&content));
}

#[test]
fn the_likely_forms_of_a_token_ask_only_the_header_about_its_claims() {
    let token = owned(Kind::Token, jwt_of(r#"{"sub":"a"}"#));
    assert!(likely_forms(&token).contains(&Form::TokenClaims));
    let junk = text_of(Kind::Token, "just-a-secret");
    assert_eq!(
        likely_forms(&junk),
        vec![Form::TokenHeader, Form::TokenCurl]
    );
}

#[test]
fn the_json_table_stops_at_the_first_row_past_the_room_and_says_so() {
    let rows = json_rows(500);
    let table = Keyed::of(&rows).expect("a table");
    let (cut, whole) = table.table_within(200);
    assert!(!whole);
    assert!(cut.len() > 200 && cut.len() < 400, "{}", cut.len());
    let full = table.table();
    assert!(full.starts_with(&cut));
    assert!(full.len() > 10_000);
    let (all, whole) = table.table_within(usize::MAX);
    assert!(whole);
    assert_eq!(all, full);
    let (roomy, whole) = table.table_within(full.len());
    assert!(whole);
    assert_eq!(roomy, full);
}

#[test]
fn the_json_table_of_an_object_stops_early_too() {
    let object = r#"{"a":"one","b":"two","c":"three","d":"four"}"#;
    let table = Keyed::of(object).expect("a table");
    assert_eq!(table.table(), "a\tone\nb\ttwo\nc\tthree\nd\tfour");
    let (cut, whole) = table.table_within(8);
    assert!(!whole);
    assert_eq!(cut, "a\tone\nb\ttwo");
    let (cut, whole) = table.table_within(0);
    assert!(!whole);
    assert_eq!(cut, "a\tone");
}

#[test]
fn the_json_table_of_what_has_no_rows_is_nothing() {
    for text in ["{}", "[]", "[{}]", "1", r#""s""#, "[1]", r#"[{"a":1},2]"#] {
        assert!(Keyed::of(text).is_none(), "{text}");
    }
}

#[test]
fn the_json_table_cuts_a_big_clip_only_as_far_as_the_glimpse_needs() {
    let text = json_rows(100_000);
    let content = json_content(&text);
    let cut = shown_of(Parsed::of(&content).preview(Form::JsonTable, &content)).expect("previews");
    assert!(cut.len() < 64 * 1024, "{}", cut.len());
    let pretty =
        shown_of(Parsed::of(&content).preview(Form::JsonPretty, &content)).expect("previews");
    assert!(pretty.len() < 64 * 1024, "{}", pretty.len());
}

fn sized(len: usize) -> String {
    "a".repeat(len)
}

#[test]
fn the_weight_of_a_form_is_the_bytes_it_reads() {
    let png = vec![0u8; 300];
    let content = Content {
        kind: Some(Kind::Text),
        text: Some(sized(1_000).into()),
        html: Some(sized(2_000).into()),
        image: Some(&png),
        ocr: Some("four"),
        paths: vec!["abc".into(), "de".into()],
        ..Default::default()
    };
    assert_eq!(weight(Form::PlainText, &content), 1_000);
    assert_eq!(weight(Form::JsonPretty, &content), 1_000);
    assert_eq!(weight(Form::Markdown, &content), 2_000);
    assert_eq!(weight(Form::ImageJpeg, &content), 300);
    assert_eq!(weight(Form::ImageOcr, &content), 4);
    assert_eq!(weight(Form::Path, &content), 5);
    assert_eq!(weight(Form::FileName, &content), 5);
    assert_eq!(weight(Form::Markdown, &Content::default()), 0);
    assert_eq!(weight(Form::PlainText, &Content::default()), 0);
}

fn near(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-9, "{left} is not {right}");
}

#[test]
fn the_cost_of_rendering_grows_with_the_weight() {
    let mib = sized(1024 * 1024);
    let content = text_of(Kind::Json, &mib);
    near(render_ms(Form::JsonPretty, &content), 30.0);
    near(render_ms(Form::JsonTable, &content), 36.0);
    near(render_ms(Form::CodeBlock, &content), 8.0);
    near(render_ms(Form::ColorHex, &content), 1.0);
    near(preview_ms(Form::JsonPretty, &content), 24.0);
    near(preview_ms(Form::PlainText, &content), 0.0);
    near(preview_ms(Form::CodeBlock, &content), 2.0);
    near(render_ms(Form::JsonPretty, &Content::default()), 0.0);
    let double = owned(Kind::Json, sized(2 * 1024 * 1024));
    near(
        render_ms(Form::JsonPretty, &double),
        2.0 * render_ms(Form::JsonPretty, &content),
    );
}

#[test]
fn every_form_has_a_cost_and_a_preview_never_costs_more_than_the_render() {
    for form in Form::ALL {
        assert!(cost_per_mb(form) > 0.0, "{form:?}");
        assert!(preview_cost_per_mb(form) <= cost_per_mb(form), "{form:?}");
    }
}

#[test]
fn the_json_forms_are_parsed_once_when_their_previews_are_counted() {
    let mib = sized(1024 * 1024);
    let content = text_of(Kind::Json, &mib);
    let all = [
        Form::JsonPretty,
        Form::JsonMinified,
        Form::JsonKeys,
        Form::JsonTable,
    ];
    near(previews_ms(&content, &all), 24.0);
    near(previews_ms(&content, &[Form::JsonKeys]), 24.0);
    near(previews_ms(&content, &[]), 0.0);
}

#[test]
fn the_previews_of_other_forms_are_added_to_the_one_parse() {
    let mib = sized(1024 * 1024);
    let content = Content {
        kind: Some(Kind::Code),
        text: Some(mib.into()),
        ..Default::default()
    };
    near(
        previews_ms(
            &content,
            &[Form::CodeBlock, Form::CodeDedented, Form::CodeOneLine],
        ),
        4.0,
    );
    near(
        previews_ms(
            &content,
            &[Form::JsonPretty, Form::JsonTable, Form::CodeBlock],
        ),
        26.0,
    );
}

fn owned(kind: Kind, text: String) -> Content<'static> {
    Content {
        kind: Some(kind),
        text: Some(text.into()),
        ..Default::default()
    }
}

#[test]
fn a_table_whose_only_column_has_an_empty_name_keeps_one_line_per_row() {
    let content = text_of(Kind::Json, r#"[{"":1},{"":2}]"#);
    assert_eq!(rendered(Form::JsonTable, &content), "\n1\n2");
}
