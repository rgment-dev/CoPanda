use crate::kind::Kind;
use crate::paste_as::{
    Content, Form, PREVIEW_CHARS, Rendered, folded, preview, preview_ms, render,
};
use proptest::prelude::*;

fn content(kind: Kind, text: &str) -> Content<'_> {
    Content {
        kind: Some(kind),
        text: Some(text.into()),
        ..Default::default()
    }
}

fn joined(text: &str) -> String {
    match render(Form::CodeOneLine, &content(Kind::Code, text)) {
        Some(Rendered::Text(text)) => text,
        other => panic!("wasn't text: {other:?}"),
    }
}

fn joined_as_text(code: &str) -> String {
    match render(Form::CodeOneLine, &content(Kind::Text, code)) {
        Some(Rendered::Text(text)) => text,
        other => panic!("wasn't text: {other:?}"),
    }
}

fn in_javascript(line: &str) -> String {
    let whole = joined(&format!("function f(a) {{\n{line}\n}}"));
    whole
        .strip_prefix("function f(a) { ")
        .and_then(|rest| rest.strip_suffix(" }"))
        .expect("the function around it")
        .to_owned()
}

fn left_alone(line: &str) {
    assert_eq!(in_javascript(line), line);
}

#[test]
fn a_line_comment_no_longer_swallows_the_code_after_it() {
    let code =
        "function f(a) { // suma uno\n  const b = a + 1; // fin\n  // nada\n  return b // b\n}";
    assert_eq!(
        joined(code),
        "function f(a) { /* suma uno */ const b = a + 1; /* fin */ /* nada */ return b /* b */ }"
    );
    assert_eq!(joined(&code.replace('\n', "\r\n")), joined(code));
}

#[test]
fn text_that_is_not_code_is_joined_as_it_is() {
    let text = "uno; // dos\n// tres\ncuatro";
    for kind in [Kind::Text, Kind::Json] {
        assert_eq!(
            render(Form::CodeOneLine, &content(kind, text)),
            Some(Rendered::Text("uno; // dos // tres cuatro".into()))
        );
    }
}

#[test]
fn floor_division_in_python_is_not_a_comment() {
    for (code, one_line) in [
        (
            "def half(n):\n    a = n // 2\n    return a // n",
            "def half(n): a = n // 2 return a // n",
        ),
        (
            "class A:\n    x = (\n        total\n        // count\n    )",
            "class A: x = ( total // count )",
        ),
        (
            "import math\na = b // c\nd = a",
            "import math a = b // c d = a",
        ),
        (
            "total = a // b\nreturn total",
            "total = a // b return total",
        ),
    ] {
        assert_eq!(joined(code), one_line);
    }
}

#[test]
fn an_update_in_nix_is_not_a_comment() {
    let code = "{ pkgs }:\nlet\n  a = { x = 1; };\nin\n  a\n  // { y = 2; }\n  // import ./b.nix";
    assert_eq!(
        joined(code),
        "{ pkgs }: let a = { x = 1; }; in a // { y = 2; } // import ./b.nix"
    );
}

#[test]
fn a_language_that_only_looks_alike_keeps_its_bars() {
    for code in [
        "function f() {\nmount -t cifs //nas/share /mnt\n}",
        "function f(x) where {T}\na = 1 // 3\nend",
        "function f(x)\nreturn x // 3\nend",
        "f = function(a) return {a} end\nb = a // 2",
        "x = {\"class\": {\n\"a\": b // 2 }}",
        "my $a = shift;\nreturn $a // 3;",
    ] {
        assert_eq!(joined(code), joined_as_text(code));
    }
}

#[test]
fn an_address_is_not_a_comment() {
    for line in [
        "fetch(\"https://a.test/x\");",
        "https://a.test/b//c",
        "a = url(//cdn.test/x.png);",
        "/* https://a.test */ b();",
        "<a href='//a.test'>https://b.test</a>",
    ] {
        left_alone(line);
    }
    assert_eq!(
        joined("curl https://a.test/x\nreturn 1"),
        "curl https://a.test/x return 1"
    );
    assert_eq!(
        in_javascript("get('https://a.test'); // see https://b.test"),
        "get('https://a.test'); /* see https://b.test */"
    );
}

#[test]
fn slashes_inside_a_string_are_not_a_comment() {
    for line in [
        r#"a = "x; // y";"#,
        r"a = 'x; // y';",
        "a = `x; // y`;",
        r#"a = "\"; // y";"#,
        r"a = 'it\'s; // y';",
        r#"a = '"; // y';"#,
        r#"a = "it's; // y";"#,
        r#"a = """it "is"; // y""";"#,
        "a = `${b ? `x; // y` : '}'}; // z`;",
        "a = `${{ b: 1 }}; // z`;",
    ] {
        left_alone(line);
    }
    assert_eq!(
        in_javascript("a = `x\n  // y\n  ${b}`; // z"),
        "a = `x // y ${b}`; /* z */",
        "a template spans lines"
    );
    assert_eq!(
        in_javascript(r#"a = "\\"; // y"#),
        r#"a = "\\"; /* y */"#,
        "the bar before the quote is itself escaped"
    );
}

#[test]
fn a_doubt_about_where_a_string_ends_leaves_the_whole_text() {
    for code in [
        "function f(a) {\nb(); // it's\n<p>Don't</p>\nc(); // y\n}",
        "fn a() { // x\n    let b = \"one\n      // two\n      three\";\n}",
        "fn a() { // x\n    b(\"c\", \"one\n // two\");\n}",
        "func a() { // x\nb := `C:\\`\nc := `d // e`\n}",
        "func a(b int) { // x\nb := `${ // c }`\nd()\n}\nvar e = `f // g`;",
        "func a(b int) {\nb := `${`\n// c\n}",
        "public void a() { // x\nb(@\"C:\\\", \"c // d\");\n}",
        "fn a() { // x\nb(r\"C:\\\", \"c // d\");\n}",
        "fn a() { // x\nb(r##\"c\"# // d\"##);\n}",
        "fun a() { // x\nb(\"${c(\"d // e\")}\")\n}",
        "func a() { // x\nb(\"\\(c(\"d // e\"))\")\n}",
        "const a = (b) => { // x\n  return <p>\n    a // b\n  </p>;\n}",
        "<?php // x\n$a = <<<EOT\n  // b\nEOT;",
        "fn a() { // x\n/* b /* c */ // d */\n}",
        "#include <a.h>\n// b \\\nc();\nd();",
        "function f(a) { // x\n/* b",
        "function f(a) { // x\nb = `c",
    ] {
        assert_eq!(joined(code), joined_as_text(code), "{code}");
    }
}

#[test]
fn a_path_that_starts_like_a_lifetime_is_a_string() {
    left_alone("serve('static/x', 'a // b');");
    left_alone("a &&'b // c';");
}

#[test]
fn a_lifetime_is_not_an_open_quote() {
    assert_eq!(
        joined(
            "fn f<'a, 'b>(x: &'a str) { // don't\n    let c = '\"'; // it's\n    g('\\'', x) // x\n}"
        ),
        "fn f<'a, 'b>(x: &'a str) { /* don't */ let c = '\"'; /* it's */ g('\\'', x) /* x */ }"
    );
}

#[test]
fn slashes_inside_a_regular_expression_are_not_a_comment() {
    for line in [
        r"a = /a\/\/b/;",
        r"/a\/\/b/.test(a);",
        r"a.replace(/^[^//]+$/, '');",
        r#"a.split(/["'] //);"#,
        r"return /[/*] /g;",
    ] {
        left_alone(line);
    }
    assert_eq!(
        in_javascript("a = b / c; // d / e"),
        "a = b / c; /* d / e */"
    );
    assert_eq!(
        in_javascript("a = b\n  / c // d"),
        "a = b / c /* d */",
        "a division can start a line"
    );
    assert_eq!(
        in_javascript(r"a = /a\/\/b/; // c"),
        r"a = /a\/\/b/; /* c */"
    );
}

#[test]
fn slashes_inside_a_block_comment_are_left_alone() {
    left_alone("/* a; // b */ c();");
    assert_eq!(
        in_javascript("/* it's\n // b\n */ c(); // d"),
        "/* it's // b */ c(); /* d */"
    );
}

#[test]
fn a_comment_cannot_close_or_nest_before_its_end() {
    assert_eq!(
        in_javascript("a(); // x */ y\nb();"),
        "a(); /* x * / y */ b();"
    );
    assert_eq!(
        in_javascript("// src/*/a and src/**\nb();"),
        "/* src/ * /a and src/ ** */ b();"
    );
    assert_eq!(
        in_javascript("/// doc\n//! doc\n//\n//// x ////\n//*y\nb();"),
        "/** doc */ /*! doc */ /* */ /* x //// */ /* *y */ b();",
        "a comment that documents still does"
    );
}

#[test]
fn nothing_changes_while_the_language_is_not_known() {
    for code in [
        "// uno\nfoo()\n// dos",
        "a = 1; // uno\nb({ // dos\n  c, // tres\n})",
        "mid = (\n    low + high\n    // 2\n)\nreturn mid",
        "return low + high\n    // 2",
        ".a\n// .b",
        "echo ${a//b/c}",
        "echo {//}",
        "bump :: (Num a) => Array Int a -> Array Int a\nbump a = a // [(0, 1)]",
    ] {
        assert_eq!(joined(code), joined_as_text(code));
    }
}

#[test]
fn bars_with_no_space_before_them_may_be_something_else() {
    left_alone("a//b");
    left_alone("a = [//b];");
}

#[test]
fn the_languages_with_line_comments_are_known_by_what_they_declare() {
    for code in [
        "#include <a.h>\nint a()",
        "<?php\nf()",
        "pub(crate) fn a<T>(b: T)",
        "func (r *T) name(a int)",
        "    override fun a()",
        "    public static void a()",
        "private class A",
        "export default class A extends B {",
        "impl<T> A for B<T> {",
        "class A : public B {",
        "$a = function (int $b): ?int {",
        "export const a = (b) => b",
        "import { a } from 'b'",
        "const a = 1;",
        "let mut a = 1",
        "app.get('/', (a) => b)",
    ] {
        assert!(
            joined(&format!("{code}\nf(x) // y\nz")).ends_with("f(x) /* y */ z"),
            "{code}"
        );
    }
}

#[test]
fn a_long_preview_reads_like_what_is_pasted() {
    let alike = |text: &str| {
        let content = content(Kind::Code, text);
        let Some(Rendered::Text(shown)) = preview(Form::CodeOneLine, &content) else {
            panic!("no preview");
        };
        assert_eq!(
            folded(&shown, PREVIEW_CHARS),
            folded(&joined(text), PREVIEW_CHARS)
        );
    };
    let long = "x ".repeat(4_000);
    for code in [
        format!("<p>Don't</p> f(); // uno {long}\nfunction f(a) {{\n}}"),
        format!("don't(); f(); // uno {long}\nfunction f(a) {{\n}}"),
        format!("function f(a) {{ b(); // uno {long}\n}}"),
        format!("function f(a) {{ b(); // uno\n{long}\nit's }}"),
        format!("function f(a) {{ b(); // uno\n{long}\n}}"),
        format!("f(); // uno\n{long}\nfunction f(a) {{\n}}"),
        format!("f(); // uno {long}"),
    ] {
        alike(&code);
    }
    let counted = |code: &str| preview_ms(Form::CodeOneLine, &content(Kind::Code, code));
    assert!(
        counted("function f(a) { // x\n}") > 0.0,
        "it is read whole, so its cost is counted"
    );
    assert!(counted("a = b // c") <= 0.0);
    for pad in 4_000..4_110 {
        let blank = " ".repeat(pad);
        alike(&format!(
            "{blank}function f(a) {{ // it's\n  c(\"// d\"); // e\n}} // f"
        ));
    }
}

#[test]
fn a_long_text_full_of_open_marks_takes_one_pass() {
    for hostile in [
        "`${", "(/[", "(/a", "'", "\"", "(/", "/*", "a // ", "\"\"\"", "{ // x\n",
    ] {
        let started = std::time::Instant::now();
        let text = format!("function f(a) {{\n{}", hostile.repeat(200_000));
        assert!(!joined(&text).is_empty());
        assert!(
            started.elapsed().as_secs() < 5,
            "{hostile}: {:?}",
            started.elapsed()
        );
    }
}

#[test]
fn a_php_comment_that_closes_the_code_is_left_alone() {
    let code = "<?php if ($a): // si ?>\n  <br>\n<?php endif; return 1;";
    assert_eq!(joined(code), joined_as_text(code));
}

proptest! {
    #[test]
    fn code_without_two_bars_together_is_only_joined(
        pieces in prop::collection::vec("[`'\"{}$\\\\*/\\[(;ñ a\n]|&'a |r#\"|\"\"\"", 0..60)
    ) {
        let code = format!("function f(a) {{ {} }}", pieces.concat()).replace("//", "/");
        let plain = render(Form::CodeOneLine, &content(Kind::Text, &code));
        prop_assert_eq!(render(Form::CodeOneLine, &content(Kind::Code, &code)), plain);
    }

    #[test]
    fn no_mix_of_marks_and_comments_breaks_the_reader(
        pieces in prop::collection::vec("[`'\"{}$\\\\*/\\[(;ñ a\n]|//|/\\*|\\*/|r#\"", 0..60)
    ) {
        let code = format!("function f<'a>(a) {{ {} }}", pieces.concat());
        let joined = joined(&code);
        prop_assert!(joined.starts_with("function f<'a>(a)"), "{}", joined);
    }
}
