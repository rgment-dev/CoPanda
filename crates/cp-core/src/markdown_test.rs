use super::*;
use proptest::prelude::*;

#[test]
fn html_from_a_word_processor_becomes_readable_markdown() {
    let html = "<html><head><style>p{color:red}</style><title>x</title></head><body>\
            <h2>Informe</h2>\
            <p>Un p&aacute;rrafo con <b>negrita</b>, <i>cursiva</i> y un \
            <a href=\"https://ejemplo.test\">enlace</a>.</p>\
            <ul><li>uno</li><li>dos <strong>fuerte</strong></li></ul>\
            <ol><li>primero</li><li>segundo</li></ol>\
            <p>Fin &amp; c&#243;digo <code>x &lt; y</code></p>\
            </body></html>";
    assert_eq!(
        markdown_of_html(html),
        "## Informe\n\n\
             Un párrafo con **negrita**, *cursiva* y un [enlace](https://ejemplo.test).\n\n\
             - uno\n- dos **fuerte**\n\n\
             1. primero\n2. segundo\n\n\
             Fin & código `x < y`"
    );
}

#[test]
fn the_windows_clipboard_header_is_left_out_and_only_the_fragment_counts() {
    let html = "Version:0.9\r\nStartHTML:0000000105\r\nEndHTML:0000000250\r\n\
            <html><body><!--StartFragment--><p>solo <b>esto</b></p><!--EndFragment--></body></html>";
    assert_eq!(markdown_of_html(html), "solo **esto**");
}

#[test]
fn preformatted_blocks_keep_their_whitespace_and_nested_lists_indent() {
    let html = "<pre>fn main() {\n    hola\n}</pre><ul><li>a<ul><li>b</li></ul></li></ul>";
    assert_eq!(
        markdown_of_html(html),
        "```\nfn main() {\n    hola\n}\n```\n\n- a\n  - b"
    );
}

#[test]
fn quotes_images_rules_and_line_breaks() {
    let html = "<blockquote>dicho</blockquote><img alt=\"foto\" src=\"a.png\"><hr>uno<br>dos";
    assert_eq!(
        markdown_of_html(html),
        "> dicho\n\n![foto](a.png)\n\n---\n\nuno\ndos"
    );
}

#[test]
fn whitespace_between_tags_collapses_like_a_browser_would() {
    let html = "<p>\n   varias\n   palabras   <b> juntas </b>\n</p>\n<p>otro</p>";
    assert_eq!(markdown_of_html(html), "varias palabras **juntas**\n\notro");
}

#[test]
fn what_is_not_html_at_all_comes_out_as_text() {
    assert_eq!(markdown_of_html("2 < 3 y 4 > 1"), "2 < 3 y 4 > 1");
    assert_eq!(markdown_of_html(""), "");
    assert_eq!(markdown_of_html("<"), "<");
    assert_eq!(markdown_of_html("<p></p><div></div>"), "");
}

#[test]
fn entities_of_every_shape_are_decoded_and_the_rest_left_alone() {
    assert_eq!(
        decode_entities("&amp;&lt;&gt;&quot;&apos;&nbsp;"),
        "&<>\"'\u{a0}"
    );
    assert_eq!(decode_entities("&#65;&#x42;&#X43;"), "ABC");
    assert_eq!(
        decode_entities("&desconocida; & suelto &;"),
        "&desconocida; & suelto &;"
    );
    assert_eq!(
        decode_entities("&#99999999;"),
        "&#99999999;",
        "outside Unicode"
    );
    assert_eq!(decode_entities("&aacute;&Ntilde;&euro;&hellip;"), "áÑ€…");
    assert_eq!(decode_entities("&yacute;&uuml;"), "ýü");
    assert_eq!(
        decode_entities("&spades;"),
        "&spades;",
        "unknown named entities are left alone"
    );
}

#[test]
fn a_script_or_style_is_skipped_until_its_own_closing_tag() {
    assert_eq!(markdown_of_html("<script>a</b>b</script>c"), "c");
    assert_eq!(markdown_of_html("<style>x</script>y</style>z"), "z");
    assert_eq!(
        markdown_of_html("<head><title>t</title></head>cuerpo"),
        "cuerpo"
    );
}

#[test]
fn headings_tables_and_lists_keep_their_distance_from_what_follows() {
    assert_eq!(markdown_of_html("<h1>t</h1>x"), "# t\n\nx");
    assert_eq!(
        markdown_of_html("<table><tr><td>a</td><th>b</th></tr></table>"),
        "| a | b |\n| --- | --- |"
    );
    assert_eq!(markdown_of_html("a<ul><li>b</li></ul>"), "a\n\n- b");
    assert_eq!(markdown_of_html("<pre><code>x</code></pre>"), "```\nx\n```");
    assert_eq!(markdown_of_html("<b>a </b>b"), "**a** b");
    assert_eq!(markdown_of_html("<b></b>vacío"), "vacío");
    assert_eq!(markdown_of_html("<p> x</p>"), "x");
    assert_eq!(markdown_of_html("<blockquote> q</blockquote>"), "> q");
    assert_eq!(
        markdown_of_html("<br>x"),
        "x",
        "a line break at the very start leaves no gap"
    );
    assert_eq!(markdown_of_html("<ul><li> a</li></ul>"), "- a");
    assert_eq!(markdown_of_html("<ol><li> a</li></ol>"), "1. a");
    assert_eq!(markdown_of_html("uno<br><br>dos"), "uno\ndos");
    assert_eq!(markdown_of_html("<img src=\"a.png\"> x"), "![](a.png) x");
    assert_eq!(markdown_of_html("<pre>a\n</pre> b"), "```\na\n```\n\nb");
}

#[test]
fn a_multibyte_character_right_after_a_tag_does_not_panic() {
    assert_eq!(markdown_of_html("<p>ñandú</p>"), "ñandú");
    assert_eq!(markdown_of_html("<b>—</b>€"), "**—**€");
    assert_eq!(markdown_of_html("ñ<ñ"), "ñ<ñ");
}

#[test]
fn an_angle_bracket_that_never_closes_is_text_and_costs_one_pass() {
    let hostile = "<a".repeat(200_000);
    let started = std::time::Instant::now();
    let out = markdown_of_html(&hostile);
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    assert_eq!(out.len(), hostile.len());
}

#[test]
fn comments_and_quoted_attributes_may_contain_a_closing_bracket() {
    assert_eq!(markdown_of_html("<!-- a > b -->x"), "x");
    assert_eq!(
        markdown_of_html("<a href=\"x\" title=\"a>b\">t</a>"),
        "[t](x)"
    );
    assert_eq!(markdown_of_html("<!-- sin cierre"), "<!-- sin cierre");
}

#[test]
fn a_stray_close_inside_a_preformatted_link_does_not_panic() {
    assert_eq!(
        markdown_of_html("<pre>a    <a href=\"x\"></b></a></pre>"),
        "```\na    [](x)\n```",
        "inside a preformatted block spaces are not trimmed, a stray closing tag is ignored, and an empty anchor does not break"
    );
    assert_eq!(
        markdown_of_html("<pre><b>x </b>y</pre>"),
        "```\nx y\n```",
        "inside a code fence the asterisks would be literal"
    );
    assert_eq!(markdown_of_html("<a href=\"x\"> </a>"), "[](x)");
}

#[test]
fn a_sheets_range_becomes_a_markdown_table() {
    let html = "<meta charset='utf-8'><google-sheets-html-origin><style>td{}</style>\
            <table><colgroup><col/></colgroup><tbody>\
            <tr><td>a</td><td>b|c</td></tr><tr><td>1</td><td><br>2</td></tr>\
            </tbody></table></google-sheets-html-origin>";
    assert_eq!(
        markdown_of_html(html),
        "| a | b\\|c |\n| --- | --- |\n| 1 | 2 |"
    );
    assert_eq!(
        markdown_of_html("x<table><tr><td>a</td></tr></table>y"),
        "x\n\n| a |\n| --- |\n\ny"
    );
    assert_eq!(markdown_of_html("<table><tr></tr></table>"), "");
}

#[test]
fn google_wraps_everything_in_a_bold_tag_that_is_not_bold() {
    let docs = "<b style=\"font-weight:normal;\" id=\"docs-internal-guid-1\">\
            <span style=\"font-size:11pt;font-weight:400;\">dasas</span></b>";
    assert_eq!(markdown_of_html(docs), "dasas");
    assert_eq!(
        markdown_of_html(
            "<b style=\"font-weight:normal\"><span style=\"font-weight:700\">n</span> \
                <span style=\"font-style:italic\">c</span> \
                <span style=\"font-weight:bold;font-style:italic\">nc</span></b>"
        ),
        "**n** *c* ***nc***"
    );
    assert_eq!(markdown_of_html("<b>de verdad</b>"), "**de verdad**");
    assert_eq!(
        markdown_of_html("<strong style=\"color:red\">x</strong>"),
        "**x**"
    );
}

#[test]
fn a_quote_closed_after_a_cell_does_not_panic_and_quotes_nest() {
    assert_eq!(
        markdown_of_html("a<td><blockquote>x</td></blockquote>"),
        "a\n\n> x",
        "a cell outside a row does not swallow the text"
    );
    assert_eq!(
        markdown_of_html("<table><tr><td>ab<blockquote>x</td></blockquote></tr></table>"),
        "| ab<br>x |\n| --- |",
        "the cell cuts off the output before the start of the quote, and the quote does not collapse"
    );
    assert_eq!(
        markdown_of_html("<blockquote><blockquote>x</blockquote>y</blockquote>"),
        "> > x\n>\n> y"
    );
}

#[test]
fn the_browser_writes_styles_with_a_space_after_the_colon() {
    assert_eq!(
        markdown_of_html(
            "<span style=\"font-weight: 700;\">n</span> <span style=\"font-style: italic;\">c</span>"
        ),
        "**n** *c*"
    );
    assert_eq!(
        markdown_of_html("<i style=\"font-style: normal\">x</i>"),
        "x"
    );
    assert_eq!(
        markdown_of_html("<span style=\"font-style: oblique\">x</span>"),
        "*x*"
    );
}

#[test]
fn an_attribute_is_only_the_one_that_starts_after_whitespace() {
    assert_eq!(
        markdown_of_html("<img data-src=\"lazy.jpg\" src=\"real.jpg\">"),
        "![](real.jpg)"
    );
    assert_eq!(
        markdown_of_html("<a data-href=\"x\" href=\"y\">l</a>"),
        "[l](y)"
    );
    assert_eq!(
        markdown_of_html("<a title=\"href=no\" href=\"y\">l</a>"),
        "[l](y)"
    );
    assert_eq!(markdown_of_html("<a HREF=\"y\">l</a>"), "[l](y)");
}

#[test]
fn adjacent_runs_of_the_same_style_merge_into_one() {
    assert_eq!(markdown_of_html("<b>a</b><b>b</b>"), "**ab**");
    assert_eq!(markdown_of_html("<b>a </b><b>b</b>"), "**a** **b**");
    assert_eq!(markdown_of_html("<code>a</code><code>b</code>"), "`ab`");
    assert_eq!(
        markdown_of_html("<b>a</b> <b>b</b>"),
        "**a** **b**",
        "with text in between they do not merge"
    );
    assert_eq!(markdown_of_html("<b>a</b><i>b</i>"), "**a***b*");
}

#[test]
fn a_start_saved_before_a_truncation_never_lands_inside_a_character() {
    for hostile in [
        "<a>ab <td></a>é</td>",
        "<table><tr><td>ab<a href=\"x\"></td>aé</a></tr></table>",
        "<td>ab <blockquote></td></blockquote>",
        "<a>ab <blockquote></a></blockquote>",
        "<b>ab </b><a>é</a><td>ñ</td>",
        "<blockquote>ab <b>x </b>ñ</blockquote>",
    ] {
        let out = markdown_of_html(hostile);
        assert!(!out.is_empty() || hostile.is_empty(), "{hostile}");
    }
}

#[test]
fn a_quote_keeps_every_paragraph_inside_it() {
    assert_eq!(
        markdown_of_html("<blockquote><p>a</p><p>b</p></blockquote>c"),
        "> a\n>\n> b\n\nc"
    );
    assert_eq!(markdown_of_html("<blockquote></blockquote>x"), "x");
}

#[test]
fn a_link_with_no_target_is_just_its_text() {
    assert_eq!(markdown_of_html("<a>sin destino</a>"), "sin destino");
    assert_eq!(
        markdown_of_html("<a href='x.html'>comillas simples</a>"),
        "[comillas simples](x.html)"
    );
    assert_eq!(
        markdown_of_html("<a href=x.html target=_blank>sin comillas</a>"),
        "[sin comillas](x.html)"
    );
}

#[test]
fn subscripts_and_superscripts_stay_as_tags() {
    assert_eq!(
        markdown_of_html("<p>H<sub>2</sub>O y x<sup>2 </sup>+ 1</p>"),
        "H<sub>2</sub>O y x<sup>2</sup> + 1"
    );
    assert_eq!(
        markdown_of_html("<sup>a</sup><sup>b</sup><sub></sub>"),
        "<sup>ab</sup>"
    );
    assert_eq!(
        markdown_of_html("<b>x<sub><i>n</i></sub></b>"),
        "**x<sub>*n*</sub>**"
    );
}

#[test]
fn struck_text_is_marked_whatever_tag_strikes_it() {
    for tag in ["s", "del", "strike", "S"] {
        assert_eq!(
            markdown_of_html(&format!("uno <{tag}>dos </{tag}>tres")),
            "uno ~~dos~~ tres"
        );
    }
    assert_eq!(markdown_of_html("<b><s>a</s></b>"), "**~~a~~**");
}

#[test]
fn no_mark_gets_inside_code() {
    assert_eq!(
        markdown_of_html("<code>a<sub>1</sub> <s>b</s> 2*3*4 _x_ &lt;b&gt;</code>"),
        "`a1 b 2*3*4 _x_ <b>`"
    );
    assert_eq!(
        markdown_of_html("<pre># a\n<s>b</s>*c* <sup>_d_</sup> \\*</pre>"),
        "```\n# a\nb*c* _d_ \\*\n```"
    );
}

#[test]
fn signs_that_would_mark_the_text_are_escaped() {
    for (html, markdown) in [
        ("2*3*4", r"2\*3\*4"),
        ("*a* **b**", r"\*a\* \*\*b\*\*"),
        ("_a_ __b__", r"\_a\_ \_\_b\_\_"),
        ("# a", r"\# a"),
        ("### a", r"\### a"),
        ("a<br># b", "a\n\\# b"),
        ("&gt; a", r"\> a"),
        ("* a", r"\* a"),
        ("~~a~~", r"\~\~a\~\~"),
        ("`a`", r"\`a\`"),
        ("&lt;b&gt;a&lt;/b&gt;", r"\<b>a\</b>"),
        ("[a](b)", r"\[a](b)"),
        ("&amp;alpha; &amp;lt;", r"\&alpha; \&lt;"),
        (r"\*a", r"\\\*a"),
        ("<b>2*3</b>", r"**2\*3**"),
        ("2*<span>3</span>*4", r"2\*3\*4"),
        ("<li># a</li>", r"- \# a"),
    ] {
        assert_eq!(markdown_of_html(html), markdown, "{html}");
    }
}

#[test]
fn ordinary_text_gets_no_bars() {
    for text in [
        "snake_case y otro_nombre_largo",
        "5 * 3 = 15",
        "C# y F# son #1",
        "a & b; c&d",
        "#etiqueta",
        "Nombre: ________",
        "~5 min",
        "a < b > c",
        "[x] y (z)",
        r"C:\Users\Mario",
        "1. uno",
        "- uno",
        "¿50% + 3? ¡a|b!",
        "https://a.test/_b_/*c*?d=~~e~~",
        "(www.a.test/_b_)",
    ] {
        assert_eq!(markdown_of_html(&text.replace('<', "&lt;")), text);
    }
    assert_eq!(
        markdown_of_html("<h2># a</h2><a href=\"https://a.test/_b_*c*\">d</a>"),
        "## # a\n\n[d](https://a.test/_b_*c*)"
    );
}

#[test]
fn a_cell_opens_no_heading() {
    assert_eq!(
        markdown_of_html("<table><tr><th>#</th><th># 1</th></tr></table>"),
        "| # | # 1 |\n| --- | --- |"
    );
}

#[test]
fn greek_letters_arrows_and_signs_of_mathematics_are_decoded() {
    assert_eq!(
        decode_entities("&alpha;&Omega;&sigmaf; &rarr;&hArr; &le;&ne;&infin;&there4;&sum;&radic;"),
        "αΩς →⇔ ≤≠∞∴∑√"
    );
    assert_eq!(decode_entities("&frac12;&frac34;&sup2;"), "½¾²");
    assert_eq!(markdown_of_html("<p>&alpha; &rarr; &le;</p>"), "α → ≤");
}

#[test]
fn no_entity_is_listed_twice() {
    let mut names: Vec<&str> = NAMED_ENTITIES.iter().map(|(name, _)| *name).collect();
    let listed = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), listed);
}

#[test]
fn a_hard_space_stays_hard() {
    assert_eq!(
        markdown_of_html("<p>10&nbsp;kg y\u{a0}\u{a0}más</p>"),
        "10\u{a0}kg y\u{a0}\u{a0}más"
    );
    assert_eq!(
        markdown_of_html("<b>&nbsp;a&nbsp;</b>b"),
        "\u{a0}**a**\u{a0}b",
        "a mark that touches a space marks nothing"
    );
    assert_eq!(
        markdown_of_html("<p>a</p><p>&nbsp;</p><p>b</p>"),
        "a\n\nb",
        "a paragraph with only a hard space is an empty one"
    );
    assert_eq!(markdown_of_html("a<br>&nbsp;<br>b"), "a\nb");
    assert_eq!(
        markdown_of_html("<table><tr><td>&nbsp;</td><td>1</td></tr></table>"),
        "|  | 1 |\n| --- | --- |"
    );
    assert_eq!(
        markdown_of_html("<code>a&nbsp;b</code><pre>c&nbsp;d</pre>"),
        "`a b`\n\n```\nc d\n```",
        "code with a hard space does not compile"
    );
}

#[test]
fn the_paragraphs_of_a_cell_stay_apart() {
    assert_eq!(
        markdown_of_html(
            "<table><tr><td><p>uno</p><p>dos</p></td><td>a<br>b</td></tr>\
             <tr><td><ul><li>x</li><li>y</li></ul></td><td>c</td></tr></table>"
        ),
        "| uno<br>dos | a<br>b |\n| --- | --- |\n| - x<br>- y | c |"
    );
    assert_eq!(
        markdown_of_html("<table><tr><td><p>a</p><pre>b\nc</pre><p>d</p></td></tr></table>"),
        "| a<br>``` b c ```<br>d |\n| --- |",
        "inside a fence the tag would be literal"
    );
}

#[test]
fn a_mark_closed_in_a_cell_says_nothing_about_the_next_one() {
    for (tag, mark) in [("s", "~~"), ("b", "**"), ("i", "*")] {
        assert_eq!(
            markdown_of_html(&format!(
                "<table><tr><td><{tag}>10</{tag}></td><td>10 USD<{tag}> 5</{tag}></td></tr></table>"
            )),
            format!("| {mark}10{mark} | 10 USD {mark}5{mark} |\n| --- | --- |")
        );
        assert_eq!(
            markdown_of_html(&format!(
                "<table><tr><td><{tag}>a</{tag}></td><td>ab€<{tag}>c</{tag}></td></tr></table>"
            )),
            format!("| {mark}a{mark} | ab€{mark}c{mark} |\n| --- | --- |")
        );
    }
    assert_eq!(
        markdown_of_html(
            "<table><tr><td><sub>a</sub></td><td>abc de<sub>f</sub></td></tr></table>"
        ),
        "| <sub>a</sub> | abc de<sub>f</sub> |\n| --- | --- |"
    );
}

#[test]
fn a_mark_around_a_link_stays_around_it() {
    for (html, markdown) in [
        (
            "<s><a href=\"https://a.test\">t</a></s>",
            "~~[t](https://a.test)~~",
        ),
        ("<sup><a href=\"#c\">[1]</a></sup>", "<sup>[[1]](#c)</sup>"),
        ("<b><i><a href=x>t</a></i></b>", "***[t](x)***"),
        ("<b>a <a href=x>t</a> b</b>", "**a [t](x) b**"),
        ("<a href=x><b>t</b></a><b>u</b>", "[**t**](x)**u**"),
        ("<b>u</b><a href=x><b>t</b></a>", "**u**[**t**](x)"),
        ("<a href=x>a <s>b</a> c</s>", "[a ~~b~~](x) ~~c~~"),
        ("<s>a <a href=x>b</s> c</a> d", "~~a [b c](x)~~ d"),
        ("<s><a href=x></s>b</a>", "[b](x)"),
        (
            "<s>a <a href=x>b</s> <b>c</a> d</b>",
            "~~a [b **c**](x)~~ **d**",
        ),
        ("<a href=x>10&nbsp;kg</a>", "[10\u{a0}kg](x)"),
        ("<s><a href=x><img src=y> b</a></s>", "~~[![](y) b](x)~~"),
        ("<s><a href=x><p>a</p><p>b</p></a></s>", "~~[a b](x)~~"),
        ("<code>a <a href=x>b</a> c</code>", "`a` [`b`](x) `c`"),
    ] {
        assert_eq!(markdown_of_html(html), markdown, "{html}");
    }
}

#[test]
fn a_mark_never_crosses_from_one_block_to_another() {
    for (html, markdown) in [
        ("<s><p>a</p><p>b</p></s>", "~~a~~\n\n~~b~~"),
        ("<b><i><p>a</p></i><p>b</p></b>c", "***a***\n\n**b**\n\nc"),
        ("<p><i>a</p><p>b</i> c</p>", "*a*\n\n*b* c"),
        ("<b><ul><li>a</li><li>b</li></ul></b>", "- **a**\n- **b**"),
        ("<b><h2>a</h2>b</b>", "## **a**\n\n**b**"),
        ("<s><blockquote>a</blockquote>b</s>", "> ~~a~~\n\n~~b~~"),
        ("<b>a<pre>b</pre>c</b>", "**a**\n\n```\nb\n```\n\n**c**"),
        (
            "<table><tr><td><b><p>a</p><p>b</p></td><td>c</b></td></tr></table>",
            "| **a**<br>**b** | **c** |\n| --- | --- |",
        ),
        ("<b>a", "**a**"),
    ] {
        assert_eq!(markdown_of_html(html), markdown, "{html}");
    }
}

#[test]
fn a_mark_inside_the_same_mark_is_written_once() {
    assert_eq!(markdown_of_html("<b>a<strong>b</strong>c</b>"), "**abc**");
    assert_eq!(
        markdown_of_html("<b>a <span style=\"font-weight:700;font-style:italic\">b</span></b>"),
        "**a *b***"
    );
    assert_eq!(
        markdown_of_html("e<sup>x<sup>2</sup></sup>"),
        "e<sup>x<sup>2</sup></sup>"
    );
}

#[test]
fn a_table_without_its_closing_tags_keeps_every_cell() {
    let table = "| a | b |\n| --- | --- |\n| c | d |";
    assert_eq!(
        markdown_of_html("<table><tr><td>a<td>b<tr><td>c<td>d</table>"),
        table
    );
    assert_eq!(
        markdown_of_html("<table><tr><td>a<td>b<tr><td>c</td><td>d</td>"),
        table
    );
    assert_eq!(
        markdown_of_html(
            "<table><tr><td>a</td><td>b<table><tr><td>c</td></tr></table>d</td></tr></table>"
        ),
        "| a | b |\n| --- | --- |\n\n| c |\n| --- |\n\nd"
    );
}

#[test]
fn tags_that_never_close_take_one_pass() {
    for hostile in [
        "<b>a ",
        "<s><i>a",
        "<code>a ",
        "<span>a ",
        "<b><p>a",
        "<sup>a",
        "<a href=x>a ",
        "<td>a",
        "<b>a<br>",
        "<blockquote>a",
    ] {
        let started = std::time::Instant::now();
        assert!(!markdown_of_html(&hostile.repeat(100_000)).is_empty());
        assert!(
            started.elapsed().as_secs() < 5,
            "{hostile}: {:?}",
            started.elapsed()
        );
    }
}

const TAGS: &str = "</?(b|i|s|sub|sup|code|span|pre|td|th|tr|table|p|div|li|ul|ol|h1|blockquote|a)>\
                    |<a href=x>|<br>|<hr>|<img src=y>";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn no_mix_of_tags_loses_a_word(
        pieces in prop::collection::vec((TAGS, "[ €ñ]?"), 0..40)
    ) {
        let html: String = pieces
            .iter()
            .enumerate()
            .map(|(i, (tag, sign))| format!("{tag}{sign}w{i}x{sign}"))
            .collect();
        let markdown = markdown_of_html(&html);
        for i in 0..pieces.len() {
            prop_assert_eq!(markdown.matches(&format!("w{i}x")).count(), 1, "{} {}", html, markdown);
        }
    }

    #[test]
    fn no_mix_of_tags_and_signs_breaks_the_writer(
        pieces in prop::collection::vec(
            prop_oneof![TAGS, "[*_#~`<>\\\\\\[ €ñx\n]|\\]\\(|&nbsp;|&lt;"],
            0..60,
        )
    ) {
        let html = pieces.concat() + "</code></pre>fin";
        prop_assert!(markdown_of_html(&html).contains("fin"));
    }
}

#[test]
fn a_table_that_only_lays_out_another_leaves_no_empty_one() {
    let inner = "<table><tr><td>Hola</td></tr></table>";
    let twice = format!("<table><tr><td>{inner}</td></tr></table>");
    let thrice = format!("<table><tr><td> </td><td>{twice}</td></tr></table>");
    for html in [inner, &twice, &thrice] {
        assert_eq!(markdown_of_html(html), "| Hola |\n| --- |", "{html}");
    }
}

#[test]
fn words_beside_a_table_inside_another_are_kept() {
    let html = "<table><tr><td>uno<table><tr><td>dos</td></tr></table></td></tr></table>";
    assert_eq!(
        markdown_of_html(html),
        "| uno |\n| --- |\n\n| dos |\n| --- |"
    );
}
