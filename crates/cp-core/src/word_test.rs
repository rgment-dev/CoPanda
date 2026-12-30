use super::*;
use std::io::{Cursor, Read as _};

pub(super) const CHROME: &str = include_str!("../../../fixtures/word/chrome.html");
pub(super) const GOOGLE_DOCS: &str = include_str!("../../../fixtures/word/google-docs.html");
pub(super) const MICROSOFT_WORD: &str = include_str!("../../../fixtures/word/word.html");
pub(super) const TEXTEDIT: &[u8] = include_bytes!("../../../fixtures/word/textedit.rtf");

pub(super) fn part(docx: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(docx)).unwrap();
    let mut text = String::new();
    zip.by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

pub(super) fn names(docx: &[u8]) -> Vec<String> {
    let zip = zip::ZipArchive::new(Cursor::new(docx)).unwrap();
    zip.file_names()
        .map(|name| name.unwrap().into_owned())
        .collect()
}

pub(super) fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | ' '..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

pub(super) fn references_hold(text: &str) -> Result<(), String> {
    for (at, _) in text.match_indices('&') {
        let after = &text[at + 1..];
        let named = ["amp;", "lt;", "gt;", "quot;", "apos;", "#"];
        if !named.iter().any(|name| after.starts_with(name)) {
            return Err(format!("a bare & before {:.20}", after));
        }
    }
    Ok(())
}

pub(super) fn well_formed(xml: &str) -> Result<(), String> {
    if let Some(c) = xml.chars().find(|c| !is_xml_char(*c)) {
        return Err(format!("illegal character {c:?}"));
    }
    let mut open: Vec<&str> = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find('<') {
        references_hold(&rest[..at])?;
        let after = &rest[at + 1..];
        let end = after.find('>').ok_or("a tag never ends")?;
        let tag = &after[..end];
        rest = &after[end + 1..];
        references_hold(tag)?;
        if tag.contains('<') || tag.matches('"').count() % 2 == 1 {
            return Err(format!("broken tag {tag}"));
        }
        if let Some(name) = tag.strip_prefix('/') {
            if open.pop() != Some(name) {
                return Err(format!("</{name}> closes nothing"));
            }
        } else if !tag.starts_with('?') && !tag.ends_with('/') {
            open.push(tag.split(' ').next().unwrap_or(tag));
        }
    }
    references_hold(rest)?;
    match open.last() {
        Some(name) => Err(format!("<{name}> is never closed")),
        None => Ok(()),
    }
}

pub(super) fn checked(docx: Vec<u8>) -> Vec<u8> {
    for name in names(&docx) {
        let xml = part(&docx, &name);
        if let Err(why) = well_formed(&xml) {
            panic!("{name}: {why}\n{xml}");
        }
    }
    docx
}

pub(super) fn made(html: Option<&str>, rtf: Option<&[u8]>) -> Vec<u8> {
    checked(docx_of(html, rtf).expect("a document"))
}

pub(super) fn body(docx: &[u8]) -> String {
    part(docx, "word/document.xml")
}

pub(super) fn of_html(html: &str) -> String {
    body(&made(Some(html), None))
}

pub(super) fn of_rtf(rtf: &str) -> String {
    body(&made(None, Some(rtf.as_bytes())))
}

pub(super) fn of_text(text: &str) -> String {
    body(&checked(docx_of_text(text)))
}

pub(super) fn around<'a>(xml: &'a str, text: &str, opens: &str, closes: &str) -> &'a str {
    let start = xml.find("<w:body>").map_or(0, |at| at + "<w:body>".len());
    let at = start
        + xml[start..]
            .find(text)
            .unwrap_or_else(|| panic!("{text:?} is not in {xml}"));
    let from = xml[..at].rfind(opens).unwrap();
    let to = at + xml[at..].find(closes).unwrap() + closes.len();
    &xml[from..to]
}

pub(super) fn run_with<'a>(xml: &'a str, text: &str) -> &'a str {
    around(xml, text, "<w:r>", "</w:r>")
}

pub(super) fn paragraph_with<'a>(xml: &'a str, text: &str) -> &'a str {
    around(xml, text, "<w:p>", "</w:p>")
}

pub(super) fn words(xml: &str) -> String {
    xml.split("<w:t xml:space=\"preserve\">")
        .skip(1)
        .filter_map(|rest| rest.split("</w:t>").next())
        .collect()
}

pub(super) fn count(xml: &str, what: &str) -> usize {
    xml.matches(what).count()
}

pub(super) const BOLD: &str = "<w:b/>";
pub(super) const ITALIC: &str = "<w:i/>";
pub(super) const UNDERLINE: &str = "<w:u w:val=\"single\"/>";
pub(super) const STRIKE: &str = "<w:strike/>";
pub(super) const BULLET_LIST: &str = "<w:numId w:val=\"1\"/>";

pub(super) fn level(level: u8) -> String {
    format!("<w:ilvl w:val=\"{level}\"/>")
}

pub(super) fn numbered(id: u32) -> String {
    format!("<w:numId w:val=\"{id}\"/>")
}

pub(super) fn heading(level: u8) -> String {
    format!("<w:pStyle w:val=\"Heading{level}\"/>")
}

pub(super) fn colour(hex: &str) -> String {
    format!("<w:color w:val=\"{hex}\"/>")
}

pub(super) fn size(half_points: u16) -> String {
    format!("<w:sz w:val=\"{half_points}\"/>")
}

#[test]
fn the_xml_checker_refuses_what_is_not_well_formed() {
    assert_eq!(
        well_formed("<?xml v=\"1\"?><a x=\"&amp;\"><b/>\t</a>"),
        Ok(())
    );
    for broken in [
        "<a><b></a>",
        "<a>",
        "</a>",
        "<a>one & two</a>",
        "<a>1 < 2</a>",
        "<a>\u{8}</a>",
        "<a>\u{ffff}</a>",
        "<a x=\"1></a>",
    ] {
        assert!(well_formed(broken).is_err(), "{broken:?}");
    }
}

#[test]
fn the_package_holds_every_part_a_word_document_needs() {
    let docx = made(Some("<p>x</p>"), None);
    let mut found = names(&docx);
    found.sort();
    assert_eq!(
        found,
        [
            "[Content_Types].xml",
            "_rels/.rels",
            "word/_rels/document.xml.rels",
            "word/document.xml",
            "word/numbering.xml",
            "word/settings.xml",
            "word/styles.xml",
        ]
    );
}

#[test]
fn nothing_to_copy_gives_no_document() {
    assert_eq!(docx_of(None, None), None);
    assert_eq!(docx_of(Some(""), None), None);
    assert_eq!(docx_of(Some("<p></p><div> </div>"), None), None);
    assert_eq!(docx_of(None, Some(b"")), None);
    assert_eq!(docx_of(None, Some(b"not rtf at all")), None);
    assert_eq!(docx_of(Some(""), Some(b"{\\rtf1}")), None);
}

#[test]
fn unformatted_html_still_gives_a_document() {
    assert_eq!(words(&of_html("<p>just words</p>")), "just words");
}

#[test]
fn html_wins_over_rtf_when_both_are_there() {
    let docx = made(Some("<p>from html</p>"), Some(b"{\\rtf1 from rtf}"));
    assert_eq!(words(&body(&docx)), "from html");
}

#[test]
fn rtf_is_read_when_there_is_no_html_or_it_says_nothing() {
    for html in [None, Some(""), Some("<p></p>")] {
        let docx = made(html, Some(b"{\\rtf1 from rtf}"));
        assert_eq!(words(&body(&docx)), "from rtf", "{html:?}");
    }
}

#[test]
fn html_past_the_largest_copy_is_passed_over_for_the_rtf() {
    let html = format!("<p>{}</p>", "a".repeat(LARGEST_COPY));
    let docx = made(Some(&html), Some(b"{\\rtf1 from rtf}"));
    assert_eq!(words(&body(&docx)), "from rtf");
}

#[test]
fn a_sentence_as_chrome_copies_it_is_not_formatted() {
    let html = "<meta charset='utf-8'><span style=\"color: rgb(31, 35, 40); \
        font-family: -apple-system, sans-serif; font-size: 16px; font-style: normal; \
        font-variant-ligatures: normal; font-weight: 400; text-align: start; \
        text-decoration-style: initial; text-decoration-color: initial; \
        display: inline !important; float: none;\">A plain sentence.</span>\
        <br class=\"Apple-interchange-newline\">";
    assert!(!is_formatted(Some(html), None));
}

#[test]
fn several_plain_paragraphs_are_not_formatted() {
    let html = "<p>one</p><p style=\"margin-bottom: 16px\">two</p><div>three<br>four</div>";
    assert!(!is_formatted(Some(html), None));
}

#[test]
fn plain_google_docs_text_inside_its_wrapping_bold_is_not_formatted() {
    let html = "<meta charset='utf-8'><b style=\"font-weight:normal;\" id=\"docs-internal-guid-1\">\
        <p dir=\"ltr\" style=\"margin-top:0pt\"><span style=\"font-size:11pt;color:#000000;\
        font-weight:400;font-style:normal;text-decoration:none;vertical-align:baseline;\
        white-space:pre-wrap\">plain</span></p></b>";
    assert!(!is_formatted(Some(html), None));
}

#[test]
fn a_plain_paragraph_from_word_is_not_formatted() {
    let html = "<html><head><style><!-- p.MsoNormal {margin-bottom:8.0pt;font-size:12.0pt;} \
        --></style></head><body><!--StartFragment--><p class=MsoNormal><span lang=EN-US>Plain\
        <o:p></o:p></span></p><!--EndFragment--></body></html>";
    assert!(!is_formatted(Some(html), None));
}

#[test]
fn a_table_of_one_cell_is_not_formatted() {
    assert!(!is_formatted(
        Some("<table><tr><td>alone</td></tr></table>"),
        None
    ));
}

#[test]
fn nothing_at_all_is_not_formatted() {
    assert!(!is_formatted(None, None));
    assert!(!is_formatted(Some(""), None));
}

#[test]
fn plain_rtf_is_not_formatted() {
    let rtf =
        b"{\\rtf1\\ansi{\\fonttbl\\f0\\fswiss Helvetica;}{\\colortbl;\\red255\\green255\\blue255;}\
        \\pard\\f0\\fs24 \\cf0 text\\par second}";
    assert!(!is_formatted(None, Some(rtf)));
}

#[test]
fn each_kind_of_formatting_counts_as_formatted() {
    for html in [
        "<p>a <b>b</b></p>",
        "<p>a <i>b</i></p>",
        "<p>a <u>b</u></p>",
        "<p>a <s>b</s></p>",
        "<h2>title</h2>",
        "<ul><li>item</li></ul>",
        "<ol><li>item</li></ol>",
        "<table><tr><td>a</td><td>b</td></tr></table>",
        "<p><a href=\"https://example.com\">link</a></p>",
    ] {
        assert!(is_formatted(Some(html), None), "{html}");
    }
}

#[test]
fn bold_in_rtf_counts_as_formatted() {
    assert!(is_formatted(None, Some(b"{\\rtf1 a \\b b}")));
}

#[test]
fn an_empty_bold_tag_formats_nothing() {
    assert!(!is_formatted(Some("<p><b></b>plain</p>"), None));
    assert!(!is_formatted(Some("<p>plain<b> </b>words</p>"), None));
}

#[test]
fn each_line_of_plain_text_is_a_paragraph() {
    let xml = of_text("one\ntwo\r\nthree\rfour");
    assert_eq!(count(&xml, "<w:p>"), 4);
    assert_eq!(words(&xml), "onetwothreefour");
    assert!(!xml.contains('\r'));
}

#[test]
fn tabs_in_plain_text_become_tab_stops() {
    let xml = of_text("a\tb\t\tc");
    assert_eq!(count(&xml, "<w:tab/>"), 3);
    assert_eq!(words(&xml), "abc");
}

#[test]
fn indentation_in_plain_text_is_kept() {
    let xml = of_text("fn x() {\n    y  =  1\n}");
    assert!(
        xml.contains("<w:t xml:space=\"preserve\">    y  =  1</w:t>"),
        "{xml}"
    );
}

#[test]
fn blank_lines_in_plain_text_are_kept_wherever_they_are() {
    let xml = of_text("\na\n\n\nb\n");
    assert_eq!(count(&xml, "<w:p>"), 6);
    assert_eq!(count(&xml, "<w:p></w:p>"), 4);
}

#[test]
fn plain_text_is_escaped_and_never_read_as_markup() {
    let xml = of_text("<b>a & \"b\"</b> &amp;");
    assert_eq!(
        words(&xml),
        "&lt;b&gt;a &amp; &quot;b&quot;&lt;/b&gt; &amp;amp;"
    );
    assert!(!xml.contains(BOLD));
}

#[test]
fn control_characters_in_plain_text_are_left_out() {
    let xml = of_text("a\u{0}\u{8}\u{b}\u{c}\u{1b}\u{fffe}\u{ffff}b");
    assert_eq!(words(&xml), "ab");
}

#[test]
fn empty_plain_text_is_still_a_document() {
    let xml = of_text("");
    assert!(xml.contains("<w:body><w:p></w:p><w:sectPr>"), "{xml}");
}

#[test]
fn rtf_bold_italic_underline_and_strike_are_kept() {
    let xml = of_rtf(
        "{\\rtf1\\ansi plain \\b heavy\\b0  \\i slant\\i0  \\ul under\\ulnone  \
         \\strike gone\\strike0  end}",
    );
    assert!(run_with(&xml, "heavy").contains(BOLD));
    assert!(run_with(&xml, "slant").contains(ITALIC));
    assert!(run_with(&xml, "under").contains(UNDERLINE));
    assert!(run_with(&xml, "gone").contains(STRIKE));
    for plain in ["plain", " end"] {
        assert!(!run_with(&xml, plain).contains("<w:rPr>"), "{xml}");
    }
}

#[test]
fn rtf_colours_come_from_the_colour_table() {
    let xml = of_rtf(
        "{\\rtf1{\\colortbl;\\red200\\green0\\blue10;\\red0\\green100\\blue0;}\
         \\cf2 green \\cf1 red\\cf0  back}",
    );
    assert!(run_with(&xml, "green").contains(&colour("006400")), "{xml}");
    assert!(run_with(&xml, "red").contains(&colour("C8000A")), "{xml}");
    assert!(!run_with(&xml, "back").contains("<w:color"), "{xml}");
}

#[test]
fn rtf_font_sizes_are_half_points() {
    let xml = of_rtf("{\\rtf1 \\fs36 big \\plain usual}");
    assert!(run_with(&xml, "big").contains(&size(36)), "{xml}");
    assert!(!run_with(&xml, "usual").contains("<w:sz"), "{xml}");
}

#[test]
fn rtf_unicode_replaces_its_fallback_and_joins_surrogate_pairs() {
    let xml = of_rtf("{\\rtf1\\ansi\\uc1 caf\\u233?! \\u-10179?\\u-8704?.}");
    assert_eq!(words(&xml), "café! 😀.");
}

#[test]
fn rtf_bytes_are_read_in_code_page_1252() {
    let xml = of_rtf("{\\rtf1\\ansi\\ansicpg1252 \\'93se\\'f1al\\'94 \\'80}");
    assert_eq!(words(&xml), "“señal” €");
}

#[test]
fn rtf_bytes_follow_the_character_set_of_their_font() {
    let xml = of_rtf(
        "{\\rtf1\\ansi{\\fonttbl{\\f0\\fcharset0 A;}{\\f1\\fcharset128 B;}}\
         \\f1 \\'93\\'fa\\'96\\'7b\\f0  \\'e9}",
    );
    assert_eq!(words(&xml), "日本 é");
}

#[test]
fn an_rtf_link_field_becomes_an_external_relationship() {
    let docx = made(
        None,
        Some(
            b"{\\rtf1 {\\field{\\*\\fldinst{HYPERLINK \"https://example.com/x\"}}\
              {\\fldrslt here}} after}",
        ),
    );
    let xml = body(&docx);
    assert!(
        around(&xml, "here", "<w:hyperlink ", "</w:hyperlink>").contains("r:id=\"link0\""),
        "{xml}"
    );
    assert_eq!(words(&xml), "here after");
    assert!(!xml.contains("HYPERLINK"));
    assert_eq!(count(&xml, "<w:hyperlink "), 1);
    let relations = part(&docx, "word/_rels/document.xml.rels");
    assert!(
        relations.contains("Target=\"https://example.com/x\" TargetMode=\"External\""),
        "{relations}"
    );
}

#[test]
fn an_unsafe_rtf_link_stays_as_text() {
    let docx = made(
        None,
        Some(b"{\\rtf1 {\\field{\\*\\fldinst{HYPERLINK \"file:///etc/passwd\"}}{\\fldrslt here}}}"),
    );
    assert_eq!(words(&body(&docx)), "here");
    assert!(!body(&docx).contains("<w:hyperlink"));
    assert!(!part(&docx, "word/_rels/document.xml.rels").contains("External"));
}

#[test]
fn rtf_list_text_makes_bullets_and_numbers_without_writing_the_markers() {
    let xml = of_rtf(
        "{\\rtf1\\pard\\ls1\\ilvl0{\\listtext\\uc0\\u8226 \\tab}apple\\par\
         \\pard\\ls1\\ilvl1{\\listtext\\uc0\\u9702 \\tab}pear\\par\
         \\pard\\ls2\\ilvl0{\\listtext 1.\\tab}first\\par\
         \\pard\\ls2\\ilvl0{\\listtext 2.\\tab}second\\par}",
    );
    assert!(paragraph_with(&xml, "apple").contains(BULLET_LIST), "{xml}");
    assert!(paragraph_with(&xml, "apple").contains(&level(0)));
    assert!(paragraph_with(&xml, "pear").contains(&level(1)));
    for item in ["first", "second"] {
        assert!(paragraph_with(&xml, item).contains(&numbered(2)), "{xml}");
    }
    assert_eq!(words(&xml), "applepearfirstsecond");
}

#[test]
fn an_rtf_table_keeps_its_rows_and_cells() {
    let xml = of_rtf(
        "{\\rtf1\\trowd\\cellx100\\cellx200\\pard\\intbl a\\cell b\\cell\\row\
         \\trowd\\cellx100\\cellx200\\pard\\intbl c\\cell d\\cell\\row\\pard after\\par}",
    );
    assert_eq!(count(&xml, "<w:tbl>"), 1);
    assert_eq!(count(&xml, "<w:tr>"), 2);
    assert_eq!(count(&xml, "<w:tc>"), 4);
    assert_eq!(words(&xml), "abcdafter");
    assert!(xml.find("</w:tbl>").unwrap() < xml.find("after").unwrap());
}

#[test]
fn rtf_outline_levels_use_heading_styles() {
    let xml = of_rtf(
        "{\\rtf1\\pard\\outlinelevel0 Title\\par\\pard\\outlinelevel2 Part\\par\\pard body\\par}",
    );
    assert!(paragraph_with(&xml, "Title").contains(&heading(1)), "{xml}");
    assert!(paragraph_with(&xml, "Part").contains(&heading(3)), "{xml}");
    assert!(!paragraph_with(&xml, "body").contains("pStyle"), "{xml}");
}

#[test]
fn an_rtf_binary_run_past_the_end_keeps_what_came_before() {
    let xml = of_rtf("{\\rtf1 before\\bin9999999 xx}");
    assert_eq!(words(&xml), "before");
}

#[test]
fn hidden_rtf_text_is_left_out() {
    let xml = of_rtf("{\\rtf1 a\\v secret\\v0 b}");
    assert_eq!(words(&xml), "ab");
}

#[test]
fn everything_in_the_textedit_sample_is_found() {
    let docx = made(None, Some(TEXTEDIT));
    let xml = body(&docx);
    let title = run_with(&xml, "Planting a balcony");
    assert!(title.contains(BOLD), "{title}");
    assert!(title.contains(&size(48)), "{title}");
    assert!(title.contains(&colour("181A1E")), "{title}");
    assert!(run_with(&xml, "early").contains(BOLD));
    assert!(run_with(&xml, "at noon").contains(ITALIC));
    assert!(run_with(&xml, "full guide").contains(UNDERLINE));
    assert!(run_with(&xml, ">two").contains(STRIKE));
    assert!(!run_with(&xml, "three pots &amp; soil.").contains(STRIKE));
    assert!(
        part(&docx, "word/_rels/document.xml.rels")
            .contains("Target=\"https://example.com/guide?a=1&amp;b=2\"")
    );
    for (item, deep) in [("Herbs", 0), ("Basil", 1), ("Mint", 1), ("Flowers", 0)] {
        let paragraph = paragraph_with(&xml, item);
        assert!(paragraph.contains(BULLET_LIST), "{paragraph}");
        assert!(paragraph.contains(&level(deep)), "{paragraph}");
    }
    for item in [">Dig<", ">Plant<"] {
        assert!(paragraph_with(&xml, item).contains(&numbered(2)), "{xml}");
    }
    let table = around(&xml, "Shade", "<w:tbl>", "</w:tbl>");
    assert_eq!(count(table, "<w:tr>"), 3);
    assert_eq!(count(table, "<w:tc>"), 6);
    assert_eq!(words(table), "PlantSunBasilFullMintShade");
    assert!(run_with(table, "Sun").contains(BOLD));
    assert!(run_with(table, "Full").contains(&colour("C20B23")));
    assert!(paragraph_with(&xml, "See the").contains("<w:br/>"), "{xml}");
    assert_eq!(
        words(&xml),
        "Planting a balconyWater early, never at noon. See the full guide.\
         Bring two three pots &amp; soil.HerbsBasilMintFlowersDigPlant\
         PlantSunBasilFullMintShade"
    );
}

#[test]
#[ignore = "writes files for a person to open"]
fn the_samples_are_written_for_a_person_to_open() {
    let folder = std::env::temp_dir().join("copanda-word");
    std::fs::create_dir_all(&folder).unwrap();
    for (name, docx) in [
        ("chrome.docx", made(Some(CHROME), None)),
        ("google-docs.docx", made(Some(GOOGLE_DOCS), None)),
        ("word.docx", made(Some(MICROSOFT_WORD), None)),
        ("textedit.docx", made(None, Some(TEXTEDIT))),
    ] {
        std::fs::write(folder.join(name), docx).unwrap();
    }
}

#[test]
fn a_hard_space_in_rtf_stays_between_its_words() {
    assert_eq!(
        words(&of_rtf("{\\rtf1 10\\~kg e\\_mail}")),
        "10\u{a0}kg e\u{2011}mail"
    );
}

#[test]
fn a_hard_space_standing_in_for_unicode_in_rtf_is_skipped() {
    assert_eq!(words(&of_rtf("{\\rtf1 a\\u8226\\~b}")), "a\u{2022}b");
}

#[test]
fn rows_of_a_nested_rtf_table_stay_apart() {
    let xml = of_rtf(
        "{\\rtf1\\intbl\\itap2 a\\nestcell b\\nestcell\\nestrow c\\nestcell\\nestrow\\itap1\\cell\\row}",
    );
    assert!(count(&xml, "<w:br/>") >= 1, "{xml}");
}

#[test]
fn a_document_that_grows_past_the_most_allowed_is_not_written() {
    let page = page_of(
        Some(&"<table><tr><td>a<td>b".repeat(50)),
        None,
        Reading::Whole,
    )
    .unwrap();
    assert_eq!(docx::written(&page, 1_000), None);
    assert!(docx::written(&page, MOST_WRITTEN).is_some());
}
