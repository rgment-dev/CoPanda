use super::tests::*;
use super::*;
use proptest::prelude::*;

const TAGS: &str = "</?(table|thead|tbody|tr|td|th|ul|ol|li|p|div|b|i|u|s|a|pre|h1|h6|blockquote|span|font|sub|sup|code)>";

const WORDS: &str =
    "[a-z é€ñ日😀&<>\"';:=\\\\{}\n\t\r\u{0}\u{8}\u{b}\u{7f}\u{85}\u{2028}\u{fffe}\u{ffff}]{0,8}";

fn html_atom() -> impl Strategy<Value = String> {
    let fixed =
        |atoms: &'static [&'static str]| prop::sample::select(atoms).prop_map(str::to_owned);
    prop_oneof![
        8 => TAGS.prop_map(|tag| tag),
        8 => WORDS.prop_map(|words| words),
        4 => fixed(&[
            "<table><tr><td>", "</td><td>", "</td></tr><tr><td>", "</td></tr></table>",
            "<td colspan=2>", "<td rowspan=3>", "<td colspan=0 rowspan=0>",
            "<td colspan=999 rowspan=65535>", "<td colspan=40>", "<tr></tr>", "<ul><li>",
            "<ol start=99999999><li>", "<ol start=-1><li>",
        ]),
        3 => fixed(&[
            "<a href=\"https://example.com/?a=1&amp;b=2\">", "<a href='javascript:alert(1)'>",
            "<a href=file:///etc/passwd>", "<a href=\"mailto:a@b.c\">", "<a href=\"tel:1\">",
            "<a href=\"http://[\">", "<a href=\"https://é.com/\u{0}<\">",
            "<img src=x.png alt=\"a<&\">", "<br>", "<hr>", "<br/>",
        ]),
        3 => fixed(&[
            "<span style=\"color:#f00;font-size:12px\">", "<p style=\"display:none\">",
            "<p style=\"white-space:pre\">", "<div style=\"white-space:pre-line\">",
            "<span style=\"font-size:1e40em;vertical-align:super\">",
            "<p style=\"mso-list:l0 level99 lfo1\">", "<span style=\"mso-list:Ignore\">1.",
            "<li style=\"list-style:none\">", "<b style=\"font-weight:normal\">",
            "<font size=99 color=red>", "<font size=0>",
        ]),
        3 => fixed(&[
            "&#0;", "&#8;", "&#xFFFF;", "&#xD800;", "&#x110000;", "&amp;", "&", "&nbsp;",
            "&#60;", "<!---->", "<!--StartFragment-->", "<!--EndFragment-->", "<![if !x]>",
            "<style>td{color:red}.a{font-weight:700}</style>", "<p class=a>", "<script></script>",
        ]),
        1 => fixed(&["<p title=\"", "<a href='", "<!--", "<", "<style>", "<svg/>", "</"]),
    ]
}

fn html_soup() -> impl Strategy<Value = String> {
    prop::collection::vec(html_atom(), 0..60).prop_map(|atoms| atoms.concat())
}

fn rtf_atom() -> impl Strategy<Value = String> {
    let fixed =
        |atoms: &'static [&'static str]| prop::sample::select(atoms).prop_map(str::to_owned);
    prop_oneof![
        8 => "[a-z .;1]{0,6}".prop_map(|words| words),
        6 => fixed(&[
            "\\trowd ", "\\cell ", "\\row ", "\\intbl ", "\\par ", "\\pard ", "\\nestcell ",
            "\\line ", "\\tab ", "\\sect ", "\\page ", "\\\n",
        ]),
        5 => fixed(&[
            "\\u-10179 ", "\\u-8704 ", "\\u0 ", "\\u8 ", "\\u-1 ", "\\u-2 ", "\\u233?", "\\'e1",
            "\\'00", "\\'93", "\\'zz", "\\'", "\\fs-5 ", "\\fs99999999999 ", "\\cf99 ", "\\cf1 ",
            "\\uc-1 ", "\\uc3 ", "\\b ", "\\i0 ", "\\ul ", "\\v ", "\\plain ", "\\ansicpg932 ",
            "\\ansicpg0 ", "\\f1 ", "\\~", "\\{", "\\\\", "\\*",
        ]),
        3 => fixed(&[
            "{", "}", "{\\colortbl;\\red300\\green0\\blue0;}", "{\\fonttbl{\\f1\\fcharset128 x;}}",
            "{\\field{\\*\\fldinst HYPERLINK \"https://example.com/a<&>\"}{\\fldrslt x}}",
            "{\\field{\\*\\fldinst HYPERLINK \"javascript:alert(1)\"}{\\fldrslt x}}",
            "{\\field{\\*\\fldinst{HYPERLINK \"file:///a\"}}{\\fldrslt x}}",
            "{\\listtext 1.\\tab}", "{\\listtext\\uc0\\u8226 }", "\\ls1 ", "\\ls2 ", "\\ilvl99 ",
            "\\outlinelevel3 ", "\\sa200 ", "{\\pict abc}", "{\\*\\unknown y}",
        ]),
        1 => fixed(&["\\bin9999999 ", "\\bin2 ", "\\"]),
    ]
}

fn rtf_soup() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(rtf_atom(), 0..60)
        .prop_map(|atoms| format!("{{\\rtf1 {}}}", atoms.concat()).into_bytes())
}

fn attributes<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    xml.split(&format!(" {name}=\""))
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

fn columns_of_each_row_fill_the_grid(xml: &str) -> Result<(), String> {
    let mut grids: Vec<usize> = Vec::new();
    let mut rows: Vec<usize> = Vec::new();
    for tag in xml
        .split('<')
        .map(|one| one.split('>').next().unwrap_or(one))
    {
        let value = || {
            attributes(tag, "w:val")
                .first()
                .and_then(|said| said.parse().ok())
        };
        match tag.split(' ').next().unwrap_or(tag) {
            "w:tbl" => grids.push(0),
            "w:gridCol" => *grids.last_mut().ok_or("a column outside a table")? += 1,
            "w:tr" => rows.push(0),
            "w:tc" => *rows.last_mut().ok_or("a cell outside a row")? += 1,
            "w:gridSpan" => {
                *rows.last_mut().ok_or("a span outside a row")? +=
                    value().map_or(0, |span: usize| span - 1);
            }
            "w:gridAfter" => {
                *rows.last_mut().ok_or("a gap outside a row")? += value().unwrap_or(0);
            }
            "/w:tr" => {
                let filled = rows.pop();
                if filled.as_ref() != grids.last() {
                    return Err(format!(
                        "a row of {filled:?} in a grid of {:?}",
                        grids.last()
                    ));
                }
            }
            "/w:tbl" => drop(grids.pop()),
            _ => {}
        }
    }
    Ok(())
}

fn holds(docx: &[u8]) -> Result<(), TestCaseError> {
    for name in names(docx) {
        let xml = part(docx, &name);
        let checked = well_formed(&xml);
        prop_assert!(checked.is_ok(), "{}: {:?}\n{}", name, checked, xml);
    }
    let xml = body(docx);
    for (at, _) in xml.match_indices("</w:tc>") {
        let before = &xml[..at];
        prop_assert!(
            before.ends_with("</w:p>") || before.ends_with("<w:p/>"),
            "{}",
            xml
        );
    }
    prop_assert!(!xml.contains("instrText"), "{}", xml);
    prop_assert!(!xml.contains("fldSimple"), "{}", xml);
    let grid = columns_of_each_row_fill_the_grid(&xml);
    prop_assert!(grid.is_ok(), "{:?}\n{}", grid, xml);
    let relations = part(docx, "word/_rels/document.xml.rels");
    prop_assert!(!relations.contains("relationships/image"), "{}", relations);
    for one in relations.split("<Relationship ").skip(1) {
        if one.contains("TargetMode=\"External\"") {
            let target = attributes(one, "Target");
            let safe = ["http://", "https://", "mailto:", "tel:"];
            prop_assert!(
                target.len() == 1 && safe.iter().any(|scheme| target[0].starts_with(scheme)),
                "{}",
                relations
            );
        }
    }
    for scheme in ["javascript:", "file:"] {
        prop_assert!(!relations.contains(scheme), "{}", relations);
    }
    let known = attributes(&relations, "Id");
    for used in attributes(&xml, "r:id") {
        prop_assert!(known.contains(&used), "{} has no relationship", used);
    }
    Ok(())
}

fn survives(html: Option<&str>, rtf: Option<&[u8]>) -> Result<(), TestCaseError> {
    prop_assert_eq!(is_formatted(html, rtf), is_formatted(html, rtf));
    match docx_of(html, rtf) {
        Some(docx) => holds(&docx),
        None => Ok(()),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(600))]

    #[test]
    fn any_pair_of_copies_is_survived(
        html in prop::option::of(".{0,200}"),
        rtf in prop::option::of(prop::collection::vec(any::<u8>(), 0..400))
    ) {
        survives(html.as_deref(), rtf.as_deref())?;
    }

    #[test]
    fn any_soup_of_tags_gives_a_sound_document(html in html_soup()) {
        survives(Some(&html), None)?;
    }

    #[test]
    fn any_soup_of_control_words_gives_a_sound_document(rtf in rtf_soup()) {
        survives(None, Some(&rtf))?;
        if let Some(docx) = docx_of(None, Some(&rtf)) {
            let xml = body(&docx);
            for leaked in ["javascript:", "file:", "HYPERLINK"] {
                prop_assert!(!xml.contains(leaked), "{}", xml);
            }
        }
    }

    #[test]
    fn any_bytes_after_an_rtf_opening_are_survived(
        bytes in prop::collection::vec(any::<u8>(), 0..400)
    ) {
        let mut rtf = b"{\\rtf1 ".to_vec();
        rtf.extend(bytes);
        survives(None, Some(&rtf))?;
    }

    #[test]
    fn any_plain_text_gives_a_sound_document(text in "(?s).{0,200}") {
        holds(&docx_of_text(&text))?;
    }
}
