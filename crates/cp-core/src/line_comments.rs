use regex::Regex;
use std::sync::LazyLock;

const READ_TO_TELL: usize = 64 * 1024;

const LONGEST_REGEX: usize = 1024;

static DIVIDES: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)^\s*(?:async\s+)?(?:def|class|if|elif|else|for|while|with|try|except|finally)\b",
        r"(?:[^\n]*\S)?:\s*(?:#[^\n]*)?$",
        r"|^\s*(?:let|in|rec|end|fi|done|esac)\s*$",
        r"|^\s*inherit\b",
        r"|^\s*(?:my|our|has)\s+[$@%(]",
        r"|^\s*sub\s+\w+\s*[({]",
    ))
    .ok()
});

static COMMENTS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)^\s*#\s*include\b",
        r"|<\?php\b",
        r"|\bfunction\b[^\n(]*\([^)\n]*\w[^)\n]*\)\s*(?::[^\n{]*)?\{\s*(?://[^\n]*)?$",
        r"|[=(,]\s*(?:async\s*)?\([^()\n]*\)\s*=>",
        r"|^\s*let\s+mut\b",
        r"|^\s*(?:(?:pub(?:\([^)\n]*\))?|public|private|protected|internal|override|static|async",
        r"|unsafe|open|const|suspend|extern|export|default)\s+)*",
        r"(?:fn|func|fun)\s+(?:\([^)\n]*\)\s*)?\w+\s*[(<]",
        r"|^\s*(?:public|private|protected|internal)\s+(?:static|final|abstract|sealed|partial",
        r"|class|interface|enum|struct|record|void|int|long|bool|boolean|string|String|readonly",
        r"|async|override|const)\b",
        r"|^\s*(?:[a-z]+\s+)*(?:class|interface|enum|struct|trait|impl|namespace)\b[^\n]*\{\s*$",
        r"|^\s*(?:export\s+)?(?:const|var)\s(?:[^\n/]|/[^\n/])*;\s*(?://[^\n]*)?$",
        r#"|^\s*(?:import|export)\b[^\n]*\bfrom\s+['"]"#,
    ))
    .ok()
});

static RUST: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)^\s*(?:pub(?:\([^)\n]*\))?\s+)?",
        r"(?:(?:(?:async|unsafe|const|default)\s+)*fn\s+\w+\s*[(<]",
        r"|(?:unsafe\s+)?impl\b[^\n]*\{",
        r"|(?:struct|enum|trait|type)\s+\w+<'",
        r"|(?:const|static)\s+\w+\s*:\s*&'",
        r"|let\s+mut\b)",
    ))
    .ok()
});

fn shows(code: &str, sign: &LazyLock<Option<Regex>>) -> bool {
    let start = &code[..code.floor_char_boundary(READ_TO_TELL)];
    sign.as_ref().is_some_and(|sign| sign.is_match(start))
}

pub(crate) fn known_in(code: &str) -> bool {
    code.contains("//") && shows(code, &COMMENTS) && !shows(code, &DIVIDES)
}

enum Nest {
    Template,
    Braces(usize),
}

pub(crate) fn as_blocks(code: &str) -> Option<String> {
    if !known_in(code) {
        return None;
    }
    let rust = shows(code, &RUST);
    let mut out = String::with_capacity(code.len());
    let mut nests: Vec<Nest> = Vec::new();
    let mut line_start = 0;
    let mut at = 0;
    while at < code.len() {
        let rest = &code[at..];
        let before = &code[line_start..at];
        let in_template = matches!(nests.last(), Some(Nest::Template));
        if !in_template && rest.starts_with("//") && starts_a_comment(before) {
            let comment = rest.lines().next().unwrap_or(rest);
            if !nests.is_empty() || comment.ends_with('\\') || comment.contains("?>") {
                return None;
            }
            out.push_str(&as_block(comment));
            at += comment.len();
            continue;
        }
        let taken = if in_template {
            in_a_template(rest, &mut nests)?
        } else {
            nest(rest, &mut nests);
            in_code(rest, before, rust)?
        };
        let passed = &rest[..taken];
        if let Some(last) = passed.rfind('\n') {
            line_start = at + last + 1;
        }
        out.push_str(passed);
        at += taken;
    }
    nests.is_empty().then_some(out)
}

fn starts_a_comment(before: &str) -> bool {
    let code = before.trim_end();
    code.len() < before.len() || code.is_empty() || code.ends_with([';', '{', '}', ',', ')'])
}

fn nest(rest: &str, nests: &mut Vec<Nest>) {
    match (rest.as_bytes().first(), nests.last_mut()) {
        (Some(b'`'), _) => nests.push(Nest::Template),
        (Some(b'{'), Some(Nest::Braces(open))) => *open += 1,
        (Some(b'}'), Some(Nest::Braces(0))) => {
            nests.pop();
        }
        (Some(b'}'), Some(Nest::Braces(open))) => *open -= 1,
        _ => {}
    }
}

fn in_a_template(rest: &str, nests: &mut Vec<Nest>) -> Option<usize> {
    // Go ends the string at a backtick after a bar, and JavaScript goes on
    if rest.starts_with("\\`") {
        return None;
    }
    if rest.starts_with('\\') {
        return Some(escape(rest));
    }
    if rest.starts_with('`') {
        nests.pop();
        return Some(1);
    }
    if rest.starts_with("${") {
        nests.push(Nest::Braces(0));
        return Some(2);
    }
    let first = rest.chars().next()?.len_utf8();
    let next = rest[first..].find(['\\', '`', '$']);
    Some(next.map_or(rest.len(), |next| first + next))
}

fn in_code(rest: &str, before: &str, rust: bool) -> Option<usize> {
    if rest.starts_with("//") {
        return Some(2);
    }
    if rest.starts_with("</") || rest.starts_with("<<<") {
        return None;
    }
    if let Some(inside) = rest.strip_prefix("/*") {
        let end = inside.find("*/")?;
        return (!inside[..end].contains("/*")).then_some(end + 4);
    }
    match rest.chars().next()? {
        '\\' => Some(escape(rest)),
        '\'' if rust && !holds_one_char(rest) => Some(1),
        '"' if before.ends_with(['r', 'R', '@', '#', '$']) => None,
        quote @ ('"' | '\'') => {
            let end = end_of_quote(rest, quote)?;
            let computes = ["${", "{$", "\\("]
                .iter()
                .any(|mark| rest[..end].contains(mark));
            (!computes).then_some(end)
        }
        '/' if expects_a_value(before, &rest[1..]) => end_of_regex(rest),
        other => Some(other.len_utf8()),
    }
}

fn escape(rest: &str) -> usize {
    rest.chars().take(2).map(char::len_utf8).sum()
}

fn holds_one_char(quoted: &str) -> bool {
    let inside = &quoted[1..];
    inside.starts_with('\\') || inside.chars().nth(1) == Some('\'')
}

fn end_of_quote(rest: &str, quote: char) -> Option<usize> {
    let three = &rest[..rest.len() - rest.trim_start_matches(quote).len()];
    if three.len() == 3 {
        return rest[3..].find(three).map(|end| end + 6);
    }
    let mut escaped = false;
    for (at, c) in rest.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '\n' => return None,
            _ if c == quote => return Some(at + 1),
            _ => {}
        }
    }
    None
}

fn expects_a_value(before: &str, after: &str) -> bool {
    let code = before.trim_end();
    if code.is_empty() {
        return !after.starts_with(char::is_whitespace);
    }
    code.ends_with(|c| "(,=:[!&|?{};>+".contains(c)) || code.ends_with("return")
}

fn end_of_regex(rest: &str) -> Option<usize> {
    let mut escaped = false;
    let mut in_class = false;
    for (at, c) in rest.char_indices().skip(1).take(LONGEST_REGEX) {
        match c {
            '\n' => return None,
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '[' => in_class = true,
            ']' => in_class = false,
            '/' if !in_class => return Some(at + 1),
            _ => {}
        }
    }
    None
}

fn as_block(comment: &str) -> String {
    let bars = comment.len() - comment.trim_start_matches('/').len();
    let (open, said) = match (bars, comment.strip_prefix("//!")) {
        (_, Some(said)) => ("/*!", said),
        (3, _) => ("/**", &comment[3..]),
        _ => ("/*", &comment[bars..]),
    };
    let said = said.trim().replace("*/", "* /").replace("/*", "/ *");
    if said.is_empty() {
        return "/* */".to_owned();
    }
    format!("{open} {said} */")
}

#[cfg(test)]
#[path = "line_comments_test.rs"]
mod tests;
