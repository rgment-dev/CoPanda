use super::tests::*;
use super::*;

fn relations_of(docx: &[u8]) -> String {
    part(docx, "word/_rels/document.xml.rels")
}

fn numbering_of(docx: &[u8]) -> String {
    part(docx, "word/numbering.xml")
}

fn starts_at(numbering: &str, id: u32) -> String {
    let opens = format!("<w:num w:numId=\"{id}\">");
    around(numbering, &opens, "<w:num ", "</w:num>")
        .split("<w:startOverride w:val=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap()
        .to_owned()
}

fn cell_with<'a>(xml: &'a str, text: &str) -> &'a str {
    around(xml, text, "<w:tc>", "</w:tc>")
}

fn rows(xml: &str) -> Vec<&str> {
    xml.split("<w:tr>")
        .skip(1)
        .filter_map(|rest| rest.split("</w:tr>").next())
        .collect()
}

fn only_the_word(html: &str, word: &str, mark: &str) {
    let xml = of_html(html);
    assert!(run_with(&xml, word).contains(mark), "{xml}");
    assert_eq!(count(&xml, mark), 1, "{xml}");
}

#[test]
fn bold_text_is_written_bold() {
    only_the_word("<p>a <b>word</b> z</p>", "word", BOLD);
    only_the_word("<p>a <strong>word</strong> z</p>", "word", BOLD);
    only_the_word(
        "<p>a <span style=\"font-weight: 700\">word</span> z</p>",
        "word",
        BOLD,
    );
}

#[test]
fn italic_text_is_written_italic() {
    only_the_word("<p>a <i>word</i> z</p>", "word", ITALIC);
    only_the_word("<p>a <em>word</em> z</p>", "word", ITALIC);
}

#[test]
fn underlined_text_is_written_underlined() {
    only_the_word("<p>a <u>word</u> z</p>", "word", UNDERLINE);
    only_the_word(
        "<p>a <span style=\"text-decoration: underline\">word</span> z</p>",
        "word",
        UNDERLINE,
    );
}

#[test]
fn struck_text_is_written_struck() {
    only_the_word("<p>a <s>word</s> z</p>", "word", STRIKE);
    only_the_word("<p>a <del>word</del> z</p>", "word", STRIKE);
}

#[test]
fn each_heading_uses_the_heading_style_of_its_level() {
    for n in 1..=6 {
        let docx = made(Some(&format!("<h{n}>Title</h{n}><p>body</p>")), None);
        let xml = body(&docx);
        assert!(paragraph_with(&xml, "Title").contains(&heading(n)), "{xml}");
        assert!(!paragraph_with(&xml, "body").contains("pStyle"), "{xml}");
        assert!(part(&docx, "word/styles.xml").contains(&format!("w:styleId=\"Heading{n}\"")));
    }
}

#[test]
fn bulleted_items_share_the_bullet_list() {
    let xml = of_html("<ul><li>one</li><li>two</li></ul><p>after</p>");
    for item in ["one", "two"] {
        let paragraph = paragraph_with(&xml, item);
        assert!(paragraph.contains(BULLET_LIST), "{paragraph}");
        assert!(paragraph.contains(&level(0)), "{paragraph}");
    }
    assert!(!paragraph_with(&xml, "after").contains("numPr"), "{xml}");
}

#[test]
fn ordered_items_share_one_numbered_list() {
    let docx = made(Some("<ol><li>one</li><li>two</li></ol>"), None);
    let xml = body(&docx);
    for item in ["one", "two"] {
        assert!(paragraph_with(&xml, item).contains(&numbered(2)), "{xml}");
    }
    let numbering = numbering_of(&docx);
    assert!(numbering.contains("<w:num w:numId=\"2\"><w:abstractNumId w:val=\"1\"/>"));
    assert!(!numbering.contains("w:numId=\"3\""));
    assert!(numbering.contains("<w:numFmt w:val=\"decimal\"/>"));
}

#[test]
fn nested_lists_go_one_level_deeper_each() {
    let xml = of_html("<ul><li>a<ul><li>b<ul><li>c</li></ul></li></ul></li><li>d</li></ul>");
    for (item, deep) in [(">a<", 0), (">b<", 1), (">c<", 2), (">d<", 0)] {
        assert!(paragraph_with(&xml, item).contains(&level(deep)), "{xml}");
    }
}

#[test]
fn two_ordered_lists_each_start_again() {
    let docx = made(
        Some("<ol><li>one</li></ol><p>between</p><ol><li>again</li></ol>"),
        None,
    );
    let xml = body(&docx);
    assert!(paragraph_with(&xml, "one").contains(&numbered(2)), "{xml}");
    assert!(
        paragraph_with(&xml, "again").contains(&numbered(3)),
        "{xml}"
    );
    let numbering = numbering_of(&docx);
    assert_eq!(starts_at(&numbering, 2), "1");
    assert_eq!(starts_at(&numbering, 3), "1");
}

#[test]
fn a_list_that_starts_elsewhere_keeps_its_first_number() {
    let docx = made(Some("<ol start=\"7\"><li>seven</li></ol>"), None);
    assert_eq!(starts_at(&numbering_of(&docx), 2), "7");
}

#[test]
fn a_cell_across_two_columns_spans_the_grid() {
    let xml =
        of_html("<table><tr><td colspan=2>wide</td></tr><tr><td>a</td><td>b</td></tr></table>");
    assert_eq!(count(&xml, "<w:gridCol "), 2);
    assert!(cell_with(&xml, "wide").contains("<w:gridSpan w:val=\"2\"/>"));
    assert!(!cell_with(&xml, ">a<").contains("gridSpan"));
    assert!(!xml.contains("gridAfter"));
}

#[test]
fn a_cell_down_two_rows_is_merged_vertically() {
    let xml =
        of_html("<table><tr><td rowspan=2>tall</td><td>a</td></tr><tr><td>b</td></tr></table>");
    assert!(cell_with(&xml, "tall").contains("<w:vMerge w:val=\"restart\"/>"));
    let second = rows(&xml)[1];
    assert_eq!(count(second, "<w:tc>"), 2);
    assert!(second.find("<w:vMerge/>").unwrap() < second.find(">b<").unwrap());
    assert!(!cell_with(&xml, ">b<").contains("vMerge"));
}

#[test]
fn a_short_row_leaves_the_rest_of_the_grid_empty() {
    let xml = of_html("<table><tr><td>a</td><td>b</td><td>c</td></tr><tr><td>d</td></tr></table>");
    assert!(
        rows(&xml)[1].contains("<w:gridAfter w:val=\"2\"/>"),
        "{xml}"
    );
    assert!(!rows(&xml)[0].contains("gridAfter"));
}

#[test]
fn a_row_left_empty_under_merged_cells_keeps_the_rows_after_it_in_their_columns() {
    let xml = of_html(
        "<table><tr><td rowspan=2>a</td><td rowspan=2>b</td></tr><tr></tr>\
         <tr><td>c</td><td>d</td></tr></table>",
    );
    assert_eq!(count(&xml, "<w:gridCol "), 2, "{xml}");
}

#[test]
fn a_table_inside_a_cell_stays_inside_it() {
    let xml = of_html(
        "<table><tr><td><table><tr><td>in1</td><td>in2</td></tr></table></td>\
         <td>out</td></tr></table><p>after</p>",
    );
    assert_eq!(count(&xml, "<w:tbl>"), 2);
    assert!(xml.contains("</w:tbl><w:p/></w:tc>"), "{xml}");
    assert_eq!(words(&xml), "in1in2outafter");
}

#[test]
fn a_table_wider_than_word_allows_loses_no_text() {
    let cells: String = (0..90).map(|n| format!("<td>c{n}.</td>")).collect();
    let xml = of_html(&format!("<table><tr>{cells}</tr></table>"));
    assert_eq!(count(&xml, "<w:gridCol "), 63);
    assert_eq!(count(&xml, "<w:tc>"), 63);
    for n in 0..90 {
        assert_eq!(count(&xml, &format!(">c{n}.<")), 1, "c{n}");
    }
}

#[test]
fn a_link_becomes_an_external_relationship() {
    let docx = made(
        Some("<p>see <a href=\"https://example.com/a?b=1&amp;c=2\">there</a> now</p>"),
        None,
    );
    let xml = body(&docx);
    let link = around(&xml, "there", "<w:hyperlink ", "</w:hyperlink>");
    assert!(link.contains("r:id=\"link0\""), "{link}");
    assert!(link.contains("<w:rStyle w:val=\"Hyperlink\"/>"), "{link}");
    assert!(!link.contains("now"));
    let relations = relations_of(&docx);
    assert!(
        relations.contains(
            "Id=\"link0\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/\
             relationships/hyperlink\" Target=\"https://example.com/a?b=1&amp;c=2\" \
             TargetMode=\"External\""
        ),
        "{relations}"
    );
}

#[test]
fn mail_and_phone_links_are_kept() {
    let docx = made(
        Some("<a href=\"mailto:ana@example.com\">mail</a> <a href=\"tel:+56123\">call</a>"),
        None,
    );
    let relations = relations_of(&docx);
    assert!(relations.contains("Target=\"mailto:ana@example.com\""));
    assert!(relations.contains("Target=\"tel:+56123\""));
}

#[test]
fn an_unsafe_link_stays_as_plain_text() {
    for target in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "java&#9;script:alert(1)",
        "file:///etc/passwd",
        "data:text/html,hi",
        "\\\\server\\share",
        "//server/share",
        "page.html",
        "/root/page",
        "#anchor",
        "ms-word:ofe|u|https://example.com/x.docx",
    ] {
        let docx = made(
            Some(&format!("<p><a href=\"{target}\">words</a></p>")),
            None,
        );
        assert_eq!(words(&body(&docx)), "words", "{target}");
        assert!(!body(&docx).contains("<w:hyperlink"), "{target}");
        assert!(!relations_of(&docx).contains("External"), "{target}");
    }
}

#[test]
fn a_line_break_is_a_break_inside_the_paragraph() {
    let xml = of_html("<p>one<br>two</p>");
    assert_eq!(count(&xml, "<w:p>"), 1);
    assert!(xml.contains(">one</w:t><w:br/><w:t"), "{xml}");
}

#[test]
fn a_colour_is_written_as_hex() {
    let xml = of_html(
        "<p><span style=\"color: rgb(200, 0, 10)\">red</span> and \
        <font color=\"#006400\">green</font></p>",
    );
    assert!(run_with(&xml, "red").contains(&colour("C8000A")), "{xml}");
    assert!(run_with(&xml, "green").contains(&colour("006400")), "{xml}");
}

#[test]
fn a_size_in_pixels_becomes_half_points() {
    let xml = of_html("<p><span style=\"font-size: 16px\">word</span></p>");
    assert!(run_with(&xml, "word").contains(&size(24)), "{xml}");
}

#[test]
fn a_size_in_points_becomes_half_points() {
    let xml = of_html("<p><span style=\"font-size: 14pt\">word</span></p>");
    assert!(run_with(&xml, "word").contains(&size(28)), "{xml}");
}

#[test]
fn light_text_from_a_dark_page_loses_its_colour() {
    let xml = of_html(
        "<div style=\"background:#0d1117;color:#e6edf3\"><p>pale <span style=\"color:white\">\
         white</span></p></div>",
    );
    assert!(!xml.contains("<w:color"), "{xml}");
}

#[test]
fn subscripts_and_superscripts_are_raised_or_lowered() {
    let xml = of_html("<p>H<sub>low</sub>O x<sup>high</sup></p>");
    assert!(run_with(&xml, "low").contains("<w:vertAlign w:val=\"subscript\"/>"));
    assert!(run_with(&xml, "high").contains("<w:vertAlign w:val=\"superscript\"/>"));
}

#[test]
fn preformatted_text_keeps_its_spaces_and_line_breaks() {
    let xml = of_html("<pre>\nif  a {\n    b\n}</pre>");
    assert_eq!(count(&xml, "<w:br/>"), 2, "{xml}");
    assert!(xml.contains(">if  a {</w:t>"), "{xml}");
    assert!(xml.contains(">    b</w:t>"), "{xml}");
    assert!(xml.contains("Courier New"));
}

#[test]
fn whitespace_in_a_plain_paragraph_collapses() {
    let xml = of_html("<p>\n  one \n\t  two   <b> three </b>  four\n</p>");
    assert_eq!(words(&xml), "one two three four");
}

#[test]
fn scripts_and_styles_never_reach_the_document() {
    let xml = of_html(
        "<html><head><title>unseen1</title><style>p { x: unseen2 }</style></head><body>\
         <script>var a = '<p>unseen3</p>';</script><p>seen</p><SCRIPT>unseen4</SCRIPT>\
         <style>unseen5</style></body></html>",
    );
    assert_eq!(words(&xml), "seen");
}

#[test]
fn an_image_leaves_only_its_description() {
    let docx = made(
        Some("<p>see <img src=\"https://example.com/cat.png\" alt=\"a cat\"></p>"),
        None,
    );
    assert_eq!(words(&body(&docx)), "see a cat");
    let relations = relations_of(&docx);
    assert!(!relations.contains("image"), "{relations}");
    assert!(!relations.contains("cat.png"), "{relations}");
    assert!(!body(&docx).contains("cat.png"));
}

#[test]
fn entities_are_read_and_written_escaped() {
    let xml = of_html("<p>&amp; &lt; &gt; &eacute; &#65; &#x42; &quot;</p>");
    assert_eq!(words(&xml), "&amp; &lt; &gt; é A B &quot;");
}

#[test]
fn characters_xml_cannot_hold_are_left_out() {
    let xml = of_html("<p>a&#0;&#8;&#11;&#xFFFF;&#xFFFE;\u{1}\u{ffff}b</p><pre>c\u{0}\u{c}d</pre>");
    assert_eq!(words(&xml), "abcd");
}

#[test]
fn a_reference_to_half_a_surrogate_pair_stays_as_written() {
    assert_eq!(words(&of_html("<p>a&#xD800;b</p>")), "a&amp;#xD800;b");
}

#[test]
fn the_windows_html_format_header_never_reaches_the_text() {
    let html = "Version:0.9\r\nStartHTML:0000000105\r\nEndHTML:0000000250\r\n\
        StartFragment:0000000141\r\nEndFragment:0000000214\r\nSourceURL:https://example.com/\r\n\
        <html><body>\r\n<!--StartFragment--><p>only <b>this</b></p><!--EndFragment-->\r\n\
        </body></html>";
    assert_eq!(words(&of_html(html)), "only this");
}

#[test]
fn only_the_fragment_is_written_when_the_copy_marks_one() {
    let xml = of_html(
        "<body><p>before</p><!--StartFragment--><p>inside</p><!--EndFragment--><p>later</p></body>",
    );
    assert_eq!(words(&xml), "inside");
}

#[test]
fn an_excel_table_opened_before_the_fragment_keeps_its_cells_and_styles() {
    let html = "<html><head><style><!--table {mso-displayed-decimal-separator:\"\\.\";}\
        td.xl65 {font-weight:700;}--></style></head><body link=blue>\
        <table border=0 width=160><!--StartFragment-->\
        <col width=80 span=2><tr height=20><td height=20 class=xl65>Total</td>\
        <td align=right>9</td></tr><!--EndFragment--></table></body></html>";
    let xml = of_html(html);
    assert_eq!(count(&xml, "<w:tbl>"), 1, "{xml}");
    assert_eq!(count(&xml, "<w:tc>"), 2, "{xml}");
    assert!(run_with(&xml, "Total").contains(BOLD), "{xml}");
    assert!(!run_with(&xml, ">9<").contains(BOLD), "{xml}");
    assert!(is_formatted(Some(html), None));
}

#[test]
fn the_wrapping_bold_of_google_docs_bolds_nothing() {
    let xml = of_html(
        "<b style=\"font-weight:normal\" id=\"docs-internal-guid-1\"><p><span>plain</span></p>\
         <p><span style=\"font-weight:700\">heavy</span></p></b>",
    );
    assert!(!run_with(&xml, "plain").contains(BOLD), "{xml}");
    assert!(run_with(&xml, "heavy").contains(BOLD), "{xml}");
}

#[test]
fn everything_in_the_chrome_sample_is_found() {
    let docx = made(Some(CHROME), None);
    let xml = body(&docx);
    let title = paragraph_with(&xml, "Planting a balcony");
    assert!(title.contains(&heading(2)), "{title}");
    assert!(title.contains(&size(36)), "{title}");
    assert!(title.contains(&colour("1F2328")), "{title}");
    assert!(run_with(&xml, ">Water ").contains(&size(24)));
    assert!(run_with(&xml, "early").contains(BOLD));
    assert!(run_with(&xml, "at noon").contains(ITALIC));
    assert!(run_with(&xml, "full guide").contains(UNDERLINE));
    assert!(run_with(&xml, ">two<").contains(STRIKE));
    assert!(xml.contains("<w:br/>"));
    assert!(xml.contains("three pots &amp; soil."));
    assert!(relations_of(&docx).contains("Target=\"https://example.com/guide?a=1&amp;b=2\""));
    for (item, deep) in [("Herbs", 0), ("Basil", 1), ("Mint", 1), ("Flowers", 0)] {
        let paragraph = paragraph_with(&xml, item);
        assert!(paragraph.contains(BULLET_LIST), "{paragraph}");
        assert!(paragraph.contains(&level(deep)), "{paragraph}");
    }
    for item in [">Dig<", ">Plant<"] {
        assert!(paragraph_with(&xml, item).contains(&numbered(2)), "{xml}");
    }
    let table = around(&xml, "Shade", "<w:tbl>", "</w:tbl>");
    assert_eq!(count(table, "<w:tc>"), 6);
    assert_eq!(words(table), "PlantSunBasilFullMintShade");
    assert!(run_with(table, "Sun").contains(BOLD));
    assert!(run_with(table, "Full").contains(&colour("CF222E")));
    assert!(!run_with(table, "Shade").contains(BOLD));
    assert_eq!(
        words(&xml),
        "Planting a balconyWater early, never at noon. See the full guide.\
         Bring two three pots &amp; soil.HerbsBasilMintFlowersDigPlant\
         PlantSunBasilFullMintShade"
    );
}

#[test]
fn everything_in_the_google_docs_sample_is_found() {
    let docx = made(Some(GOOGLE_DOCS), None);
    let xml = body(&docx);
    let title = paragraph_with(&xml, "Trip notes");
    assert!(title.contains(&heading(1)), "{title}");
    assert!(title.contains(&size(40)), "{title}");
    assert!(!run_with(&xml, "Leave on").contains(BOLD));
    assert!(run_with(&xml, "Friday").contains(BOLD));
    let seven = run_with(&xml, "before seven");
    assert!(seven.contains(ITALIC), "{seven}");
    assert!(seven.contains(&colour("FF0000")), "{seven}");
    assert!(run_with(&xml, "no later").contains(UNDERLINE));
    for (item, deep) in [("Passport", 0), ("A copy", 1)] {
        let paragraph = paragraph_with(&xml, item);
        assert!(paragraph.contains(BULLET_LIST), "{paragraph}");
        assert!(paragraph.contains(&level(deep)), "{paragraph}");
    }
    assert!(
        paragraph_with(&xml, "Train").contains(&numbered(2)),
        "{xml}"
    );
    assert!(run_with(&xml, "Tickets").contains("Hyperlink"));
    assert!(relations_of(&docx).contains("Target=\"https://example.com/tickets\""));
    let table = around(&xml, "Costs", "<w:tbl>", "</w:tbl>");
    assert!(cell_with(table, "Costs").contains("<w:gridSpan w:val=\"2\"/>"));
    assert!(run_with(table, "Costs").contains(BOLD));
    assert_eq!(words(table), "CostsTrain40");
    assert_eq!(
        words(&xml),
        "Trip notesLeave on Friday before seven, no laterPassportA copyTrainTicketsCostsTrain40"
    );
}

#[test]
fn everything_in_the_word_sample_is_found() {
    let docx = made(Some(MICROSOFT_WORD), None);
    let xml = body(&docx);
    let title = paragraph_with(&xml, "Minutes");
    assert!(title.contains(&heading(1)), "{title}");
    assert!(title.contains(&size(40)), "{title}");
    assert!(title.contains(&colour("0F4761")), "{title}");
    assert!(run_with(&xml, ">one<").contains(BOLD));
    assert!(run_with(&xml, ">two<").contains(ITALIC));
    assert!(run_with(&xml, "in writing").contains(UNDERLINE));
    assert!(run_with(&xml, "by phone").contains(STRIKE));
    assert!(run_with(&xml, "Urgent.").contains(&colour("FF0000")));
    for (item, deep) in [("Bring the plan", 0), ("In colour", 1)] {
        let paragraph = paragraph_with(&xml, item);
        assert!(paragraph.contains(BULLET_LIST), "{paragraph}");
        assert!(paragraph.contains(&level(deep)), "{paragraph}");
    }
    for item in [">Sign<", "Send to"] {
        assert!(paragraph_with(&xml, item).contains(&numbered(2)), "{xml}");
    }
    assert!(!words(&xml).contains('·'), "{xml}");
    assert!(!words(&xml).contains("1."), "{xml}");
    assert!(run_with(&xml, "Ana").contains("Hyperlink"));
    assert!(relations_of(&docx).contains("Target=\"mailto:ana@example.com\""));
    assert!(run_with(&xml, "Room").contains(BOLD));
    assert!(cell_with(&xml, "Room").contains("<w:vMerge w:val=\"restart\"/>"));
    let table = around(&xml, "Room", "<w:tbl>", "</w:tbl>");
    assert!(rows(table)[1].contains("<w:vMerge/>"), "{table}");
    assert_eq!(words(table), "RoomNorthSouth");
    assert_eq!(
        words(&xml),
        "MinutesWe agreed on one date and two places, in writing, by phone. Urgent.\
         Bring the planIn colourSignSend to AnaRoomNorthSouth"
    );
}

#[test]
fn a_cell_that_takes_in_the_columns_past_the_last_one_no_longer_spans_rows() {
    let html = format!(
        "<table><tr>{}<td rowspan=2>last</td><td>beyond</td></tr><tr>{}</tr></table>",
        "<td>x</td>".repeat(62),
        "<td>y</td>".repeat(63),
    );
    let docx = docx_of(Some(&html), None).unwrap();
    let document = part(&docx, "word/document.xml");
    assert!(document.contains("beyond"));
    assert!(!document.contains("<w:vMerge"));
}

#[test]
fn an_ordered_list_that_word_also_marks_as_its_own_keeps_its_numbers() {
    let xml = of_html(
        "<ol start=1 type=1><li class=MsoNormal style='mso-list:l1 level1 lfo2'>Sign</li></ol>",
    );
    assert!(paragraph_with(&xml, "Sign").contains(&numbered(2)), "{xml}");
}

#[test]
fn the_font_shorthand_gives_its_size_and_not_its_line_height() {
    for font in ["bold 16px / 24px Arial", "16px/24px Arial", "12pt Arial"] {
        let xml = of_html(&format!("<p style=\"font: {font}\">word</p>"));
        assert!(run_with(&xml, "word").contains(&size(24)), "{font}: {xml}");
    }
}

#[test]
fn a_block_inside_a_paragraph_keeps_the_formatting_around_it() {
    let html = "<p><b><div>Total</div></b></p><p>after</p>";
    let xml = of_html(html);
    assert!(run_with(&xml, "Total").contains(BOLD), "{xml}");
    assert!(!run_with(&xml, ">after<").contains(BOLD), "{xml}");
    assert!(is_formatted(Some(html), None));
}

#[test]
fn a_paragraph_left_open_ends_where_the_next_one_starts() {
    let xml = of_html("<p style=\"color:#006400\">one<p>two");
    assert_eq!(count(&xml, "<w:p>"), 2, "{xml}");
    assert!(!run_with(&xml, "two").contains("w:color"), "{xml}");
}

#[test]
fn links_past_the_most_allowed_stay_as_text() {
    let html = "<a href=http://a>x</a> ".repeat(50_001);
    let docx = docx_of(Some(&html), None).unwrap();
    assert_eq!(count(&relations_of(&docx), "External"), 50_000);
}

#[test]
fn a_run_of_bare_ampersands_is_read_in_no_time() {
    let html = "&".repeat(PEEKED);
    let before = std::time::Instant::now();
    assert!(!is_formatted(Some(&html), None));
    assert!(before.elapsed().as_secs() < 5);
}

#[test]
fn every_colour_name_of_css_is_known() {
    for (name, hex) in [
        ("darkred", "8B0000"),
        ("Crimson", "DC143C"),
        ("grey", "808080"),
        ("darkslategrey", "2F4F4F"),
        ("fuchsia", "FF00FF"),
        ("windowtext", ""),
    ] {
        let xml = of_html(&format!("<p style=\"color:{name}\">word</p>"));
        assert_eq!(
            run_with(&xml, "word").contains(&colour(hex)),
            !hex.is_empty(),
            "{name}: {xml}"
        );
    }
}

#[test]
fn a_paragraph_inside_an_item_leaves_the_list_open() {
    let xml = of_html("<p>Bring:<ul><li><p>water</p></li><li><p>bread</p></li></ul><p>after</p>");
    for item in ["water", "bread"] {
        assert!(paragraph_with(&xml, item).contains(BULLET_LIST), "{xml}");
    }
    assert!(!paragraph_with(&xml, ">after<").contains("numPr"), "{xml}");
}
