use super::*;

const PICTURES: [(&[u8], &str); 7] = [
    (b"\x89PNG\r\n\x1a\n rest", "png"),
    (b"\xFF\xD8\xFF\xE0 rest", "jpg"),
    (b"GIF89a rest", "gif"),
    (b"BM rest", "bmp"),
    (b"RIFF\x10\0\0\0WEBPVP8 ", "webp"),
    (b"II*\0 rest", "tiff"),
    (b"MM\0* rest", "tiff"),
];

const EVERY_SETTING: [Undetected; 3] = [Undetected::Txt, Undetected::Md, Undetected::Docx];

fn worded(kind: Option<Kind>, text: &str) -> Content<'_> {
    Content {
        kind,
        text: Some(text.into()),
        ..Default::default()
    }
}

fn pictured(bytes: &[u8]) -> Content<'_> {
    Content {
        kind: Some(Kind::Image),
        image: Some(bytes),
        ..Default::default()
    }
}

fn file_of(content: &Content, undetected: Undetected) -> File {
    made(content, undetected).expect("a file")
}

#[test]
fn every_picture_goes_out_as_it_is_under_the_extension_of_its_bytes() {
    for (bytes, extension) in PICTURES {
        let content = pictured(bytes);
        assert_eq!(found(&content), Some(Found::Picture(extension)));
        for undetected in EVERY_SETTING {
            let file = file_of(&content, undetected);
            assert_eq!(file.bytes, bytes, "{extension}");
            assert_eq!(file.extension, extension);
            assert_eq!(file.kind, Some(Kind::Image));
        }
    }
}

fn tiff_of(side: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let shades = vec![90; (side * side) as usize];
    tiff::encoder::TiffEncoder::new(std::io::Cursor::new(&mut bytes))
        .and_then(|mut to| to.write_image::<tiff::encoder::colortype::Gray8>(side, side, &shades))
        .expect("a TIFF");
    bytes
}

#[test]
fn a_tiff_goes_out_as_a_png_and_the_row_says_so() {
    let bytes = tiff_of(2);
    let content = pictured(&bytes);
    assert_eq!(found(&content), Some(Found::Picture("png")));
    let file = file_of(&content, Undetected::Txt);
    assert_eq!(file.extension, "png");
    assert_eq!(file.kind, Some(Kind::Image));
    assert_eq!(extension_of(&file.bytes), Some("png"));
}

#[test]
fn a_tiff_whose_pixels_are_missing_makes_no_file_instead_of_a_wrong_one() {
    let mut bytes = tiff_of(64);
    let strips = bytes
        .windows(4)
        .position(|four| four == [0x11, 1, 4, 0])
        .expect("where the pixels are");
    bytes[strips + 8..strips + 12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(found(&pictured(&bytes)), Some(Found::Picture("png")));
    assert_eq!(made(&pictured(&bytes), Undetected::Txt), None);
}

#[test]
fn a_big_tiff_costs_more_than_the_same_bytes_copied_and_a_png_does_not() {
    let bytes = tiff_of(2_048);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.resize(bytes.len(), 0);
    assert!(making_ms(&pictured(&bytes)) > 3.0 * making_ms(&pictured(&png)));
    assert_eq!(finding_ms(&pictured(&bytes)), 0.0);
}

#[test]
fn a_text_that_carries_a_tiff_is_not_charged_for_drawing_it() {
    let bytes = tiff_of(2_048);
    let text = Content {
        image: Some(&bytes),
        ..worded(Some(Kind::Text), "words")
    };
    assert!(3.0 * making_ms(&text) < making_ms(&pictured(&bytes)));
}

#[test]
fn a_picture_of_unknown_bytes_or_no_bytes_is_no_file() {
    for bytes in [&b""[..], b"not a picture", b"RIFF\x10\0\0\0WAVEfmt "] {
        assert_eq!(found(&pictured(bytes)), None, "{bytes:?}");
        assert_eq!(made(&pictured(bytes), Undetected::Txt), None);
    }
    let bare = Content {
        kind: Some(Kind::Image),
        ..Default::default()
    };
    assert_eq!(found(&bare), None);
}

#[test]
fn json_goes_out_byte_for_byte_as_it_was_copied() {
    for text in [
        "  { \"año\" :  2026 ,\r\n\t\"b\": [ ] }  \r\n\n",
        "{\"broken\": [1, 2,,  \r\n",
    ] {
        let content = worded(Some(Kind::Json), text);
        assert_eq!(found(&content), Some(Found::Written("json")));
        for undetected in EVERY_SETTING {
            let file = file_of(&content, undetected);
            assert_eq!(file.bytes, text.as_bytes());
            assert_eq!(file.extension, "json");
        }
    }
}

#[test]
fn plain_text_is_a_txt_by_default_and_an_md_when_asked() {
    let text = "  primera línea\r\nsegunda: ñandú 漢字 \r\n";
    let content = worded(Some(Kind::Text), text);
    for (undetected, extension) in [(Undetected::default(), "txt"), (Undetected::Md, "md")] {
        let file = file_of(&content, undetected);
        assert_eq!(file.extension, extension);
        assert_eq!(file.bytes, text.as_bytes());
    }
}

#[test]
fn a_copy_of_no_kind_is_treated_as_text() {
    let bare = worded(None, "hola");
    let text = worded(Some(Kind::Text), "hola");
    assert_eq!(found(&bare), found(&text));
    for undetected in [Undetected::Txt, Undetected::Md] {
        let file = file_of(&bare, undetected);
        assert_eq!(file.bytes, file_of(&text, undetected).bytes);
        assert_eq!(file.extension, file_of(&text, undetected).extension);
        assert_eq!(file.kind, None);
    }
}

#[test]
fn blank_or_missing_text_is_no_file() {
    for kind in [None, Some(Kind::Text), Some(Kind::Json), Some(Kind::Code)] {
        for text in ["", "   ", " \r\n\t "] {
            assert_eq!(found(&worded(kind, text)), None, "{kind:?} {text:?}");
            assert_eq!(made(&worded(kind, text), Undetected::Txt), None);
        }
        let missing = Content {
            kind,
            ..Default::default()
        };
        assert_eq!(found(&missing), None, "{kind:?}");
    }
}

#[test]
fn kinds_that_are_not_offered_give_nothing_even_with_text_and_a_picture() {
    for kind in [
        Kind::Link,
        Kind::Color,
        Kind::Email,
        Kind::Phone,
        Kind::Ip,
        Kind::Uuid,
        Kind::Token,
        Kind::File,
        Kind::Folder,
        Kind::Audio,
        Kind::Video,
    ] {
        let content = Content {
            image: Some(PICTURES[0].0),
            ..worded(Some(kind), "something")
        };
        assert_eq!(found(&content), None, "{kind:?}");
        assert_eq!(made(&content, Undetected::Txt), None, "{kind:?}");
    }
}

#[test]
fn anything_with_paths_is_already_a_file() {
    let held = [
        worded(None, "hola"),
        worded(Some(Kind::Text), "hola"),
        worded(Some(Kind::Json), "{}"),
        worded(Some(Kind::Code), "let a = 1;"),
        pictured(PICTURES[0].0),
    ];
    for bare in held {
        assert!(found(&bare).is_some(), "{:?}", bare.kind);
        let with_paths = Content {
            paths: vec!["C:\\datos\\foto.png".into()],
            ..bare
        };
        assert_eq!(found(&with_paths), None, "{:?}", with_paths.kind);
        assert_eq!(made(&with_paths, Undetected::Txt), None);
    }
}

#[test]
fn a_text_that_also_carries_a_picture_goes_out_by_its_text() {
    let content = Content {
        image: Some(PICTURES[0].0),
        ..worded(Some(Kind::Text), "las palabras")
    };
    let file = file_of(&content, Undetected::Txt);
    assert_eq!(file.bytes, "las palabras".as_bytes());
    assert_eq!(file.extension, "txt");
}

#[test]
fn each_thing_found_says_its_extension_under_every_setting() {
    for undetected in EVERY_SETTING {
        assert_eq!(Found::Picture("png").extension(undetected), "png");
        assert_eq!(Found::Written("json").extension(undetected), "json");
        assert_eq!(Found::Formatted.extension(undetected), "docx");
    }
    assert_eq!(Found::Unsure.extension(Undetected::Txt), "txt");
    assert_eq!(Found::Unsure.extension(Undetected::Md), "md");
    assert_eq!(Found::Unsure.extension(Undetected::Docx), "docx");
}

#[test]
fn the_file_made_carries_the_extension_of_what_was_found() {
    let held = [
        worded(None, "hola"),
        worded(Some(Kind::Text), "hola"),
        worded(Some(Kind::Json), "{}"),
        worded(Some(Kind::Code), "fn main() {}\r\n"),
        pictured(PICTURES[1].0),
    ];
    for content in held {
        for undetected in [Undetected::Txt, Undetected::Md] {
            let found = found(&content).expect("offered");
            assert_eq!(
                file_of(&content, undetected).extension,
                found.extension(undetected),
                "{:?}",
                content.kind
            );
        }
    }
}

#[test]
fn code_goes_out_with_its_bytes_untouched() {
    let text = "fn main() {\r\n    println!(\"año\");\r\n}\r\n";
    let file = file_of(&worded(Some(Kind::Code), text), Undetected::Txt);
    assert_eq!(file.bytes, text.as_bytes());
    assert_eq!(file.kind, Some(Kind::Code));
}

const WORD_FILE: &[u8] = b"PK\x03\x04";

fn copied<'a>(kind: Kind, html: Option<&'a str>, rtf: Option<&'a [u8]>) -> Content<'a> {
    Content {
        kind: Some(kind),
        text: Some("hola mundo".into()),
        html: html.map(Into::into),
        rich: true,
        rtf,
        ..Default::default()
    }
}

#[test]
fn text_with_real_formatting_becomes_a_word_file_whatever_the_setting() {
    let rtf: &[u8] = b"{\\rtf1 hola {\\b mundo}}";
    for content in [
        copied(Kind::Text, Some("<p>hola <b>mundo</b></p>"), None),
        copied(Kind::Text, None, Some(rtf)),
    ] {
        assert_eq!(found(&content), Some(Found::Formatted));
        for setting in EVERY_SETTING {
            let file = made(&content, setting).expect("a file");
            assert_eq!(file.extension, "docx");
            assert!(file.bytes.starts_with(WORD_FILE));
        }
    }
}

#[test]
fn text_copied_with_markup_but_no_formatting_goes_out_as_the_setting_says() {
    let content = copied(Kind::Text, Some("<p><span>hola mundo</span></p>"), None);
    assert_eq!(found(&content), Some(Found::Unsure));
    let file = made(&content, Undetected::Txt).expect("a file");
    assert_eq!(
        (file.extension, file.bytes.as_slice()),
        ("txt", &b"hola mundo"[..])
    );
}

#[test]
fn an_unclear_text_becomes_a_word_file_when_the_setting_asks_for_one() {
    let content = Content {
        text: Some("hola\r\nmundo".into()),
        ..Default::default()
    };
    let file = made(&content, Undetected::Docx).expect("a file");
    assert_eq!(file.extension, "docx");
    assert!(file.bytes.starts_with(WORD_FILE));
}

#[test]
fn json_and_code_copied_with_formatting_never_become_a_word_file() {
    for kind in [Kind::Json, Kind::Code] {
        let content = copied(kind, Some("<pre><b>hola</b> mundo</pre>"), None);
        let file = made(&content, Undetected::Txt).expect("a file");
        assert_ne!(file.extension, "docx", "{kind:?}");
        assert_eq!(file.bytes, b"hola mundo", "{kind:?}");
    }
}

const PYTHON: &str = "import os\n\ndef main():\n    for name in os.listdir('.'):\n        print(name)\n\nif __name__ == '__main__':\n    main()\n";

#[test]
fn code_goes_out_in_its_own_language_whatever_the_setting_and_its_formatting() {
    for html in [None, Some("<pre><b>import</b> os</pre>")] {
        let content = Content {
            kind: Some(Kind::Code),
            text: Some(PYTHON.into()),
            html: html.map(Into::into),
            ..Default::default()
        };
        for setting in EVERY_SETTING {
            let file = made(&content, setting).expect("a file");
            assert_eq!((file.extension, file.kind), ("py", Some(Kind::Code)));
            assert_eq!(file.bytes, PYTHON.as_bytes());
        }
    }
}

#[test]
fn plain_text_that_turns_out_to_be_code_is_called_code() {
    for kind in [Some(Kind::Text), None] {
        let content = Content {
            kind,
            text: Some(PYTHON.into()),
            html: Some("<p>import os</p>".into()),
            ..Default::default()
        };
        let file = made(&content, Undetected::Docx).expect("a file");
        assert_eq!((file.extension, file.kind), ("py", Some(Kind::Code)));
    }
}

#[test]
fn formatted_text_goes_out_as_word_even_when_it_reads_like_code() {
    let content = Content {
        text: Some(PYTHON.into()),
        ..copied(Kind::Text, Some("<p><b>import</b> os</p>"), None)
    };
    let file = made(&content, Undetected::Txt).expect("a file");
    assert_eq!((file.extension, file.kind), ("docx", Some(Kind::Text)));
}

#[test]
fn a_file_is_called_by_the_kind_of_what_comes_out() {
    let text = Some(Kind::Text);
    assert_eq!(kind_of(Found::Written("rs"), text), Some(Kind::Code));
    assert_eq!(kind_of(Found::Written("json"), text), Some(Kind::Json));
    assert_eq!(kind_of(Found::Written("md"), text), text);
    assert_eq!(kind_of(Found::Unsure, text), text);
    assert_eq!(
        kind_of(Found::Picture("png"), Some(Kind::Image)),
        Some(Kind::Image)
    );
}
