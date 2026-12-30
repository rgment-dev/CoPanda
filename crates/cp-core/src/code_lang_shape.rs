#[derive(Default)]
struct Missing {
    docstring: bool,
    comment: bool,
    template: bool,
}

/// The code without what its strings and comments say, which may be in any language.
pub(crate) fn shape_of(text: &str) -> Vec<u8> {
    let text = text.as_bytes();
    let mut shape = Vec::with_capacity(text.len());
    let mut missing = Missing::default();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let before = if at == 0 { b'\n' } else { text[at - 1] };
        at += match skipped(rest, before, &mut missing) {
            Some((stands, length)) => {
                shape.extend_from_slice(stands);
                length
            }
            None => {
                if !rest.starts_with(b"\r\n") {
                    shape.push(rest[0]);
                }
                1
            }
        };
    }
    shape
}

fn skipped<'a>(rest: &'a [u8], before: u8, missing: &mut Missing) -> Option<(&'a [u8], usize)> {
    match rest[0] {
        b'<' => embedded(rest),
        b'"' if rest.starts_with(b"\"\"\"") => {
            let length = closed(rest, 3, b"\"\"\"", &mut missing.docstring)?;
            Some((b"\"\"\"\"\"\"", length))
        }
        b'"' => Some((b"\"\"", quoted(rest)?)),
        b'\'' if !before.is_ascii_alphanumeric() && !is_lifetime(rest, before) => {
            Some((b"''", quoted(rest)?))
        }
        b'`' if !rest.starts_with(b"```") => {
            let length = closed(rest, 1, b"`", &mut missing.template)?;
            let said = &rest[..length];
            if find(said, b"${").is_some() {
                Some((b"`${}`", length))
            } else if said.contains(&b'\n') {
                Some((b"``", length))
            } else {
                Some((said, length))
            }
        }
        b'/' if rest.starts_with(b"/*") => {
            let length = closed(rest, 2, b"*/", &mut missing.comment)?;
            Some((b"/**/", length))
        }
        b'/' if rest.starts_with(b"//") && before != b':' => Some((b"//", line(rest))),
        b'#' if rest.starts_with(b"# ") && matches!(before, b' ' | b'\t') => {
            Some((b"#", line(rest)))
        }
        _ => None,
    }
}

fn embedded(rest: &[u8]) -> Option<(&[u8], usize)> {
    let close: &[u8] = if rest.starts_with(b"<script") {
        b"</script>"
    } else if rest.starts_with(b"<style") {
        b"</style>"
    } else {
        return None;
    };
    let tag = find(rest, b">").map_or(rest.len(), |end| end + 1);
    let end = find(rest, close).unwrap_or(rest.len());
    Some((&rest[..tag], end.max(tag)))
}

fn closed(rest: &[u8], opening: usize, close: &[u8], missing: &mut bool) -> Option<usize> {
    if *missing {
        return None;
    }
    let end = find(&rest[opening..], close);
    *missing = end.is_none();
    end.map(|end| opening + end + close.len())
}

fn quoted(rest: &[u8]) -> Option<usize> {
    let mut at = 1;
    while at < rest.len() {
        match rest[at] {
            b'\n' => return None,
            b'\\' => at += 1,
            byte if byte == rest[0] => return Some(at + 1),
            _ => {}
        }
        at += 1;
    }
    None
}

fn is_lifetime(rest: &[u8], before: u8) -> bool {
    let word = rest[1..]
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_')
        .count();
    let after = rest.get(word + 1);
    word > 0 && after != Some(&b'\'') && (matches!(before, b'<' | b'&') || after == Some(&b'>'))
}

fn line(rest: &[u8]) -> usize {
    rest.iter()
        .position(|byte| *byte == b'\n')
        .unwrap_or(rest.len())
}

fn find(text: &[u8], wanted: &[u8]) -> Option<usize> {
    text.windows(wanted.len()).position(|part| part == wanted)
}

#[cfg(test)]
#[path = "code_lang_shape_test.rs"]
mod tests;
