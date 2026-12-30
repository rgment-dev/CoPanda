use super::*;
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/code-lang");

struct Piece {
    file: String,
    title: String,
    wanted: Vec<String>,
    text: String,
}

impl Piece {
    fn may_be_none(&self) -> bool {
        self.wanted.iter().any(|one| one == "-")
    }

    fn takes(&self, extension: &str) -> bool {
        self.wanted.iter().any(|one| one == extension)
    }
}

fn sample_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(SAMPLE)
        .expect("the sample folder")
        .map(|entry| entry.expect("an entry of the sample").path())
        .filter(|path| path.extension().is_some_and(|end| end == "txt"))
        .collect();
    files.sort();
    files
}

fn pieces_of(path: &std::path::Path) -> Vec<Piece> {
    let file = path
        .file_name()
        .expect("a file name")
        .to_string_lossy()
        .into_owned();
    let content = std::fs::read_to_string(path).expect("a readable sample");
    let mut pieces: Vec<(Piece, Vec<&str>)> = Vec::new();
    for line in content.lines() {
        if let Some(header) = line.strip_prefix("%%% ") {
            let (wanted, title) = header.split_once('|').expect("accepted | title");
            let piece = Piece {
                file: file.clone(),
                title: title.trim().to_string(),
                wanted: wanted
                    .split(',')
                    .map(|one| one.trim().to_string())
                    .collect(),
                text: String::new(),
            };
            pieces.push((piece, Vec::new()));
        } else if let Some((_, lines)) = pieces.last_mut() {
            lines.push(line);
        }
    }
    pieces
        .into_iter()
        .map(|(mut piece, lines)| {
            piece.text = lines.join("\n");
            piece
        })
        .collect()
}

fn sample() -> Vec<Piece> {
    sample_files()
        .iter()
        .flat_map(|path| pieces_of(path))
        .collect()
}

#[test]
fn the_sample_is_told_apart_with_few_mistakes() {
    let pieces = sample();
    let mut languages = BTreeSet::new();
    let (mut sure, mut hits) = (0, 0);
    let mut mistakes = Vec::new();
    for piece in &pieces {
        let sure_here = usize::from(!piece.may_be_none());
        sure += sure_here;
        match extension_of(&piece.text) {
            Some(got) if piece.takes(got) => {
                hits += sure_here;
                languages.insert(got);
            }
            Some(got) => mistakes.push(format!(
                "{} | {} | wanted {} | got {got}",
                piece.file,
                piece.title,
                piece.wanted.join(",")
            )),
            None => {}
        }
    }
    let report = format!(
        "{} pieces, {hits} hits of {sure}, {} wrong, {} languages\n{}",
        pieces.len(),
        mistakes.len(),
        languages.len(),
        mistakes.join("\n")
    );
    assert!(pieces.len() >= 1000, "too few pieces: {report}");
    assert!(languages.len() >= 20, "too few languages: {report}");
    assert!(
        mistakes.len() * 100 <= pieces.len(),
        "too many wrong: {report}"
    );
    assert!(hits * 100 >= sure * 94, "too few hits: {report}");
}

#[test]
fn what_is_not_code_gets_no_extension() {
    let pieces = pieces_of(&PathBuf::from(SAMPLE).join("not-code.txt"));
    assert!(!pieces.is_empty());
    let told: Vec<String> = pieces
        .iter()
        .filter_map(|piece| {
            extension_of(&piece.text).map(|got| format!("{} | got {got}", piece.title))
        })
        .collect();
    assert!(told.is_empty(), "{}", told.join("\n"));
}

#[test]
fn every_mark_compiles_and_names_an_extension() {
    let broken: Vec<&str> = MARKS
        .iter()
        .filter(|(_, _, mark)| ready(mark).is_none())
        .map(|(_, _, mark)| *mark)
        .collect();
    assert!(broken.is_empty(), "{}", broken.join("\n"));
    assert_eq!(TOLD.len(), MARKS.len());
    for language in MARKS
        .iter()
        .flat_map(|(languages, ..)| languages.split(' '))
    {
        assert!(
            language == OTHER
                || (!language.is_empty()
                    && language
                        .bytes()
                        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())),
            "{language:?}"
        );
    }
}

#[test]
fn certain_openings_are_told_at_once() {
    let cases = [
        ("#!/usr/bin/python3\n", "py"),
        ("#!/usr/bin/env node\n", "js"),
        ("#!/bin/bash\n", "sh"),
        ("#!/usr/bin/perl -w\n", "pl"),
        ("#!/usr/bin/env -S python3 -u\n", "py"),
        ("<?php\n", "php"),
        ("<?xml version=\"1.0\"?>\n", "xml"),
        ("# Title\n\n```\nsome words\n```\n", "md"),
        (
            "diff --git a/notes b/notes\n--- a/notes\n+++ b/notes\n@@ -1 +1 @@\n-old\n+new\n",
            "diff",
        ),
        ("{\"name\": \"box\", \"size\": 3}", "json"),
        ("[1, 2, 3]", "json"),
    ];
    for (text, extension) in cases {
        assert_eq!(extension_of(text), Some(extension), "{text:?}");
    }
}

#[test]
fn a_doubtful_opening_gets_no_extension() {
    let cases = [
        "#!/usr/bin/env frobnicate\n",
        "#!/usr/bin/awk -f\nBEGIN { total = 0 }\n{ printf(\"%s\\n\", $1); }\n",
        "{\"name\": \"box\", \"size\":",
        "[1, 2,",
        "",
        "   \n\t\n  ",
        "hello",
        "https://example.test/a/page?q=1",
    ];
    for text in cases {
        assert_eq!(extension_of(text), None, "{text:?}");
    }
}

#[test]
fn an_everyday_word_names_no_language() {
    let cases = [
        "id,active\n1,TRUE\n2,FALSE",
        "Answer: YES\nor NO, by Friday",
        "The share is Read-Only for guests.\nAsk Ana for access.",
        "I agree with the following:\nwe meet on Monday.",
        "data science is fun\nand it pays well",
        "given the rain, we stay\nsee you there",
        "include the invoice\nand send it today",
        "then select from the list\nwhat is left",
        "package delivery\npackage today",
    ];
    for text in cases {
        assert_eq!(extension_of(text), None, "{text:?}");
    }
}

#[test]
fn a_language_it_does_not_know_gets_no_extension() {
    let cases = [
        "Dim total As Integer\nFor Each item In items\n    total += item\nNext\nConsole.WriteLine(total)\n",
        "import strutils\n\nproc greet(name: string): string =\n  result = \"hi \" & name\n\necho greet(\"Ana\")\n",
        "my Int $n = 5;\nfor 1..$n -> $i {\n    say $i;\n}\n",
        "const std = @import(\"std\");\n\npub fn main() !void {\n    try std.io.getStdOut().writeAll(\"hi\");\n}\n",
        "import std.stdio;\n\nvoid main() {\n    foreach (i; 0 .. 5) {\n        writeln(i);\n    }\n}\n",
        "BEGIN { FS = \",\" }\nNR > 1 { total += $3 }\nEND { print total / NR }\n",
        "using Printf\n\nfor i in 1:10\n    @printf(\"%d\\n\", i)\nend\n",
    ];
    for text in cases {
        assert_eq!(extension_of(text), None, "{text:?}");
    }
}

#[test]
fn a_mark_of_doubt_does_not_silence_a_known_language() {
    let cases = [
        (
            "$('.row').each(function() {\n  $(this).hide();\n});\n",
            "js",
        ),
        (
            "<div class=\"pages\">\n  <button type=\"button\">\n    Next\n  </button>\n</div>\n",
            "html",
        ),
        (
            "my $line = <STDIN>;\nif ($line =~ /(\\w+)/) {\n    print $1;\n}\n",
            "pl",
        ),
        (
            "if a == 1 then\n  first()\nelseif a == 2 then -- the other one\n  second()\nend\n",
            "lua",
        ),
        (
            "SELECT Name As Total\nFROM orders\nWHERE paid = 1\nORDER BY Name;\n",
            "sql",
        ),
        (
            "function dist(x1: number, y1: number) {\n  return Math.hypot(x1, y1);\n}\n",
            "ts",
        ),
        (
            "func produce(out chan<- int) {\n\tfor i := 0; i < 3; i++ {\n\t\tout <- i\n\t}\n\tclose(out)\n}\n",
            "go",
        ),
        (
            "package shape\n\nfunc unit() Vector {\n\tv := Vector{X: 1, Y: 2}\n\treturn v\n}\n",
            "go",
        ),
        (
            "#include <unistd.h>\n\nint send(int fd, const char *buf, size_t len)\n{\n    if (write(fd, buf, len) < 0)\n    {\n        return -1;\n    }\n    return 0;\n}\n",
            "c",
        ),
        (
            "<!DOCTYPE html>\n<html>\n<body>\n<p>«Hola»</p>\n</body>\n</html>\n",
            "html",
        ),
        (
            "name: box\ndescription: multi line text\nsteps:\n  - run: build\n  - run: test\n",
            "yaml",
        ),
        (
            "for file in *.log; do\n  gzip \"$file\"\ndone;\necho \"$HOME\"\n",
            "sh",
        ),
        (
            "#include <iostream>\n#include <string>\n\nint main() {\n  std::string line;\n  while (std::getline(std::cin, line)) {\n    std::cout << line << '\\n';\n  }\n}\n",
            "cpp",
        ),
        (
            "def clean(names)\n  names.map!(&:strip)\n  names.sort!\n  names.each do |name|\n    puts name.gsub(/\\s+/, ' ')\n  end\nend\n",
            "rb",
        ),
        (
            "def save(path, text):\n    with open(path, \"w\") as f:\n        f.write(text)\n    return path\n",
            "py",
        ),
        (
            "impl Runner {\n    pub fn run(mut self) {\n        let mut left = self.steps.len();\n        println!(\"{left}\");\n    }\n}\n",
            "rs",
        ),
        (
            "@Composable\nfun Row(name: String, onPick: (Int) -> Unit) {\n    val scope = rememberCoroutineScope()\n    scope.launch { flow.collect { value -> onPick(value) } }\n}\n",
            "kt",
        ),
        (
            "import java.util.List;\n\npublic class Sorter {\n    public void sort(List<Integer> items) {\n        items.sort((a, b) -> a - b);\n    }\n}\n",
            "java",
        ),
        (
            "#import <Foundation/Foundation.h>\n\nNSArray *names = @[@\"Ana\", @\"Luis\"];\nNSLog(@\"%@\", names);\n",
            "m",
        ),
        (
            "use strict;\nuse warnings;\n\nmy $system = $^O;\nprint \"$system\\n\" if $system eq 'linux';\n",
            "pl",
        ),
    ];
    for (text, extension) in cases {
        assert_eq!(extension_of(text), Some(extension), "{text:?}");
    }
}

#[test]
fn a_mail_or_a_log_gets_no_extension() {
    let cases = [
        "Path: news!uunet!mcsun!sun4nl\nFrom: ana@example.test\nSubject: the meeting",
        "|> I think so too. |>\n|> See you there. |>\nYes, I will be there.",
        "Thanks <grin>\nAna\n<shrug>",
        "Jan 3 10:11:12 host sshd[1831]: check pass; user unknown (uid=0 euid=0)",
        "worker 1: unknown state\nworker 2: unknown state",
    ];
    for text in cases {
        assert_eq!(extension_of(text), None, "{text:?}");
    }
}

#[test]
fn a_script_tag_inside_a_string_is_still_javascript() {
    let module = "const page = '<script src=\"/app.js\"></script>';\n\nexport default function render() {\n  return page;\n}\n";
    assert_eq!(extension_of(module), Some("js"));
}

#[test]
fn a_rust_lifetime_is_not_a_string() {
    let head = "fn head<'a, 'b>(text: &'a str, end: &'b str) -> &'a str {\n    text.trim_end_matches(end)\n}\n";
    assert_eq!(extension_of(head), Some("rs"));
}

#[test]
fn a_json_longer_than_the_opening_gets_no_extension() {
    let rows: Vec<String> = (0..400)
        .map(|row| format!("  {{\n    \"id\": {row},\n    \"name\": \"row {row}\"\n  }}"))
        .collect();
    let json = format!("[\n{}\n]", rows.join(",\n"));
    assert!(json.len() > READ_TO_TELL);
    assert_eq!(extension_of(&json), None);
}

#[test]
fn a_bom_and_crlf_ends_change_nothing() {
    for piece in sample() {
        let plain = extension_of(&piece.text);
        let marked = format!("\u{feff}{}", piece.text);
        assert_eq!(
            extension_of(&marked),
            plain,
            "bom: {} | {}",
            piece.file,
            piece.title
        );
        let windows = piece.text.replace('\n', "\r\n");
        assert_eq!(
            extension_of(&windows),
            plain,
            "crlf: {} | {}",
            piece.file,
            piece.title
        );
        assert_eq!(
            extension_of(&format!("\u{feff}{windows}")),
            plain,
            "bom and crlf: {} | {}",
            piece.file,
            piece.title
        );
    }
}

#[test]
fn only_the_opening_counts() {
    let head = "fn split_pair(line: &str) -> Option<(&str, &str)> {\n    let (k, v) = line.split_once('=')?;\n    Some((k.trim(), v.trim()))\n}\n";
    let expected = extension_of(head.trim_end());
    assert_eq!(expected, Some("rs"));
    prepare();
    for wide in ["é", "€", "🙂"] {
        for pad in 0..wide.len() {
            let mut text = format!("{head}{}", "x".repeat(pad));
            text.push_str(&wide.repeat(5 * 1024 * 1024 / wide.len()));
            text.push_str(&"\ndef other(self):\n    import os\n".repeat(100));
            let started = Instant::now();
            let got = extension_of(&text);
            let took = started.elapsed();
            assert_eq!(got, expected, "{wide} after {pad}");
            assert!(
                took < Duration::from_secs(2),
                "{wide} after {pad}: {took:?}"
            );

            let one_line = format!("{}{}", "x".repeat(pad), wide.repeat(3000));
            assert_eq!(extension_of(&one_line), None, "{wide} after {pad}");
        }
    }
}

#[test]
fn the_same_text_gets_the_same_answer() {
    for piece in sample() {
        assert_eq!(
            extension_of(&piece.text),
            extension_of(&piece.text),
            "{} | {}",
            piece.file,
            piece.title
        );
    }
}

fn known_extensions() -> BTreeSet<&'static str> {
    MARKS
        .iter()
        .flat_map(|(languages, ..)| languages.split(' '))
        .filter(|language| *language != OTHER)
        .chain(INTERPRETERS.iter().map(|(_, extension)| *extension))
        .chain(["json", "md", "diff", "vue", "php", "xml"])
        .collect()
}

fn tokens() -> impl Strategy<Value = String> {
    let alphabet = vec![
        "\"",
        "'",
        "`",
        "${",
        "}",
        "{",
        "/*",
        "*/",
        "//",
        "# ",
        "#!",
        "\"\"\"",
        "```",
        "<script",
        "<style",
        ">",
        "</script>",
        "</style>",
        "\\",
        "\n",
        "\r\n",
        "\r",
        " ",
        "ñ",
        "🙂",
        "fn ",
        "=> ",
        "def ",
        ":",
        ";",
        "(",
        ")",
        "[",
        "]",
        "=",
        "x",
    ];
    prop::collection::vec(prop::sample::select(alphabet), 0..800).prop_map(|parts| parts.concat())
}

fn assert_known(text: &str) -> Result<(), TestCaseError> {
    if let Some(got) = extension_of(text) {
        prop_assert!(known_extensions().contains(got), "{got}");
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    #[test]
    fn any_string_is_answered(text in any::<String>()) {
        assert_known(&text)?;
    }

    #[test]
    fn a_long_printable_text_is_answered(text in "\\PC{0,4000}") {
        assert_known(&text)?;
    }

    #[test]
    fn a_heap_of_tokens_is_answered(text in tokens()) {
        assert_known(&text)?;
        if let Some(got) = likely(&text) {
            prop_assert!(known_extensions().contains(got), "{got}");
        }
    }
}
