use crate::code_lang;
use crate::kind::Kind;
use crate::paste_as::Content;
use crate::tiff_png::{drawn_bytes, is_tiff, png_of, turns};
use crate::word::{docx_of, docx_of_text, is_formatted};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Undetected {
    #[default]
    Txt,
    Md,
    Docx,
}

impl Undetected {
    fn extension(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Md => "md",
            Self::Docx => WORD,
        }
    }
}

const WORD: &str = "docx";
const PNG: &str = "png";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    Picture(&'static str),
    Written(&'static str),
    Formatted,
    Unsure,
}

impl Found {
    pub fn extension(self, undetected: Undetected) -> &'static str {
        match self {
            Self::Picture(extension) | Self::Written(extension) => extension,
            Self::Formatted => WORD,
            Self::Unsure => undetected.extension(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub kind: Option<Kind>,
    pub bytes: Vec<u8>,
    pub extension: &'static str,
}

pub fn offered(content: &Content) -> bool {
    content.paths.is_empty()
        && match content.kind {
            Some(Kind::Image) => content
                .image
                .is_some_and(|bytes| picture_of(bytes).is_some()),
            Some(Kind::Json | Kind::Code | Kind::Text) | None => written(content).is_some(),
            _ => false,
        }
}

pub fn found(content: &Content) -> Option<Found> {
    if !offered(content) {
        return None;
    }
    match content.kind {
        Some(Kind::Image) => content.image.and_then(picture_of),
        Some(Kind::Json) => Some(Found::Written("json")),
        Some(Kind::Text) | None if is_formatted(content.html.as_deref(), content.rtf) => {
            Some(Found::Formatted)
        }
        _ => Some(code_lang::extension_of(written(content)?).map_or(Found::Unsure, Found::Written)),
    }
}

pub fn made(content: &Content, undetected: Undetected) -> Option<File> {
    let found = found(content)?;
    let bytes = match found {
        Found::Picture(extension) => drawn(content.image?, extension)?,
        Found::Formatted => docx_of(content.html.as_deref(), content.rtf)?,
        Found::Unsure if undetected == Undetected::Docx => {
            Some(docx_of_text(written(content)?)).filter(|bytes| !bytes.is_empty())?
        }
        Found::Written(_) | Found::Unsure => written(content)?.as_bytes().to_vec(),
    };
    Some(File {
        kind: kind_of(found, content.kind),
        bytes,
        extension: found.extension(undetected),
    })
}

fn kind_of(found: Found, kind: Option<Kind>) -> Option<Kind> {
    match (found, kind) {
        (Found::Written("json"), _) => Some(Kind::Json),
        (Found::Written("md" | "csv"), _) => kind,
        (Found::Written(_), Some(Kind::Text) | None) => Some(Kind::Code),
        _ => kind,
    }
}

const MB: f64 = 1024.0 * 1024.0;
const PEEKED_MB: f64 = 1.0;
const PEEK_MS_PER_MB: f64 = 19.0;
const LANGUAGE_MS: f64 = 2.0;
const WORD_MS_PER_MB: f64 = 45.0;
const COPY_MS_PER_MB: f64 = 1.0;
const DRAWN_MS_PER_MB: f64 = 3.0;

fn styled_mb(content: &Content) -> f64 {
    let html = content.html.as_deref().map_or(0, str::len);
    html.max(content.rtf.map_or(0, <[u8]>::len)) as f64 / MB
}

pub fn finding_ms(content: &Content) -> f64 {
    match content.kind {
        Some(Kind::Code) => LANGUAGE_MS,
        Some(Kind::Text) | None => LANGUAGE_MS + PEEK_MS_PER_MB * styled_mb(content).min(PEEKED_MB),
        _ => 0.0,
    }
}

pub fn making_ms(content: &Content) -> f64 {
    let copied = content
        .text
        .as_deref()
        .map_or(0, str::len)
        .max(content.image.map_or(0, <[u8]>::len)) as f64
        / MB;
    let styled = match content.kind {
        Some(Kind::Text) | None => styled_mb(content),
        _ => 0.0,
    };
    let drawn = match content.kind {
        Some(Kind::Image) => content.image.map_or(0, drawn_bytes) as f64 / MB,
        _ => 0.0,
    };
    COPY_MS_PER_MB * copied + WORD_MS_PER_MB * styled + DRAWN_MS_PER_MB * drawn
}

fn written<'a>(content: &'a Content) -> Option<&'a str> {
    content
        .text
        .as_deref()
        .filter(|text| !text.trim().is_empty())
}

fn picture_of(bytes: &[u8]) -> Option<Found> {
    extension_of(bytes)
        .or_else(|| is_tiff(bytes).then(|| if turns(bytes) { PNG } else { "tiff" }))
        .map(Found::Picture)
}

fn drawn(bytes: &[u8], extension: &str) -> Option<Vec<u8>> {
    if extension == PNG && is_tiff(bytes) {
        png_of(bytes)
    } else {
        Some(bytes.to_vec())
    }
}

pub fn extension_of(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some(PNG);
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpg");
    }
    if bytes.starts_with(b"GIF8") {
        return Some("gif");
    }
    if bytes.starts_with(b"BM") {
        return Some("bmp");
    }
    if bytes.starts_with(b"RIFF") && bytes.len() > 12 && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

#[cfg(test)]
#[path = "as_file_test.rs"]
mod tests;
