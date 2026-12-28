use serde_json::Value;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

pub(crate) fn checked(text: &str) -> Option<&str> {
    serde_json::from_str::<Value>(text).is_ok().then_some(text)
}

fn tokens(json: &str) -> impl Iterator<Item = (usize, &str)> {
    let bytes = json.as_bytes();
    let mut at = 0;
    std::iter::from_fn(move || {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        let from = at;
        match bytes.get(from)? {
            b'"' => {
                at += 1;
                while bytes.get(at).is_some_and(|b| *b != b'"') {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
            }
            b'{' | b'}' | b'[' | b']' | b',' | b':' => at += 1,
            _ => {
                while bytes
                    .get(at)
                    .is_some_and(|b| !b.is_ascii_whitespace() && !b",:]}".contains(b))
                {
                    at += 1;
                }
            }
        }
        Some((from, &json[from..at]))
    })
}

pub(crate) fn minified(json: &str, out: &mut impl Write) -> io::Result<()> {
    tokens(json).try_for_each(|(_, token)| out.write_all(token.as_bytes()))
}

pub(crate) fn pretty(json: &str, out: &mut impl Write) -> io::Result<()> {
    let mut depth = 0;
    let mut tokens = tokens(json).map(|(_, token)| token).peekable();
    while let Some(token) = tokens.next() {
        match token {
            "{" | "[" => {
                out.write_all(token.as_bytes())?;
                if let Some(closing) = tokens.next_if(|next| matches!(*next, "}" | "]")) {
                    out.write_all(closing.as_bytes())?;
                } else {
                    depth += 1;
                    new_line(depth, out)?;
                }
            }
            "}" | "]" => {
                depth -= 1;
                new_line(depth, out)?;
                out.write_all(token.as_bytes())?;
            }
            "," => {
                out.write_all(b",")?;
                new_line(depth, out)?;
            }
            ":" => out.write_all(b": ")?,
            _ => out.write_all(token.as_bytes())?,
        }
    }
    Ok(())
}

fn new_line(depth: usize, out: &mut impl Write) -> io::Result<()> {
    out.write_all(b"\n")?;
    (0..depth).try_for_each(|_| out.write_all(b"  "))
}

pub(crate) fn text_from(
    json: &str,
    write: impl Fn(&str, &mut Vec<u8>) -> io::Result<()>,
) -> Option<String> {
    let mut out = Vec::new();
    write(json, &mut out).ok()?;
    String::from_utf8(out).ok()
}

type Members<'a> = Vec<(Cow<'a, str>, &'a str)>;

fn inside_of(json: &str, open: char, close: char) -> Option<&str> {
    json.trim().strip_prefix(open)?.strip_suffix(close)
}

fn children(inside: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut depth = 0;
    let mut from = 0;
    for (at, token) in tokens(inside) {
        match token {
            "{" | "[" => depth += 1,
            "}" | "]" => depth -= 1,
            "," if depth == 0 => {
                found.push(inside[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    let last = inside[from..].trim();
    if !last.is_empty() {
        found.push(last);
    }
    found
}

fn members(json: &str) -> Option<Members<'_>> {
    children(inside_of(json, '{', '}')?)
        .into_iter()
        .map(|member| {
            let (_, key) = tokens(member).next()?;
            let value = member[key.len()..].trim_start().strip_prefix(':')?;
            Some((said_by(key), value.trim_start()))
        })
        .collect()
}

fn said_by(string: &str) -> Cow<'_, str> {
    if string.contains('\\')
        && let Ok(said) = serde_json::from_str(string)
    {
        return Cow::Owned(said);
    }
    Cow::Borrowed(string.trim_matches('"'))
}

pub(crate) enum Keyed<'a> {
    Object(Members<'a>),
    List(Vec<Members<'a>>),
}

impl<'a> Keyed<'a> {
    pub(crate) fn of(json: &'a str) -> Option<Self> {
        let keyed = match members(json) {
            Some(members) => Self::Object(members),
            None => Self::List(
                children(inside_of(json, '[', ']')?)
                    .into_iter()
                    .map(members)
                    .collect::<Option<_>>()?,
            ),
        };
        keyed
            .rows()
            .iter()
            .any(|row| !row.is_empty())
            .then_some(keyed)
    }

    fn rows(&self) -> &[Members<'a>] {
        match self {
            Self::Object(members) => std::slice::from_ref(members),
            Self::List(rows) => rows,
        }
    }

    pub(crate) fn keys(&self) -> String {
        let mut seen = HashSet::new();
        let keys: Vec<&str> = self
            .rows()
            .iter()
            .flatten()
            .map(|(key, _)| key.as_ref())
            .filter(|key| seen.insert(*key))
            .collect();
        keys.join("\n")
    }

    pub(crate) fn table(&self) -> String {
        self.table_within(usize::MAX).0
    }

    pub(crate) fn table_within(&self, room: usize) -> (String, bool) {
        let mut lines: Vec<String> = Vec::new();
        let mut used = 0;
        let mut add = |line: String| {
            used += line.len() + usize::from(!lines.is_empty());
            lines.push(line);
            used <= room
        };
        let whole = match self {
            Self::Object(members) => members
                .iter()
                .all(|(key, value)| add(format!("{}\t{}", on_one_line(key), cell(value)))),
            Self::List(rows) => {
                let mut header = Vec::new();
                let mut columns = HashMap::new();
                for (column, _) in rows.iter().flat_map(numbered) {
                    columns.entry(column).or_insert_with(|| {
                        header.push(on_one_line(column.0));
                        header.len() - 1
                    });
                }
                add(header.join("\t"))
                    && rows.iter().all(|row| {
                        let mut cells = vec![String::new(); header.len()];
                        for (column, value) in numbered(row) {
                            cells[columns[&column]] = cell(value);
                        }
                        add(cells.join("\t"))
                    })
            }
        };
        (lines.join("\n"), whole)
    }
}

fn numbered<'a>(row: &'a Members<'_>) -> impl Iterator<Item = ((&'a str, usize), &'a str)> {
    let mut times = HashMap::new();
    row.iter().map(move |(key, value)| {
        let time = times.entry(key.as_ref()).or_insert(0);
        *time += 1;
        ((key.as_ref(), *time), *value)
    })
}

fn on_one_line(text: &str) -> String {
    text.replace(['\t', '\n'], " ")
}

fn cell(value: &str) -> String {
    match value.as_bytes().first() {
        Some(b'"') => on_one_line(&said_by(value)),
        Some(b'{' | b'[') => text_from(value, minified).unwrap_or_default(),
        Some(b'n') => String::new(),
        _ => value.to_owned(),
    }
}

#[cfg(test)]
#[path = "json_text_test.rs"]
mod tests;
