use crate::kind::Kind;
use crate::paste_as::Content;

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

pub fn found(content: &Content) -> Option<Found> {
    if !content.paths.is_empty() {
        return None;
    }
    match content.kind {
        Some(Kind::Image) => content.image.and_then(picture_of),
        Some(Kind::Json) => written(content).map(|_| Found::Written("json")),
        Some(Kind::Code) => {
            let text = written(content)?;
            Some(language_of(text).map_or(Found::Unsure, Found::Written))
        }
        Some(Kind::Text) | None => {
            written(content)?;
            let formatted = is_formatted(content.html.as_deref(), content.rtf);
            Some(if formatted {
                Found::Formatted
            } else {
                Found::Unsure
            })
        }
        _ => None,
    }
}

pub fn made(content: &Content, undetected: Undetected) -> Option<File> {
    let found = found(content)?;
    let bytes = match found {
        Found::Picture(_) => content.image?.to_vec(),
        Found::Formatted => docx_of(content.html.as_deref(), content.rtf)?,
        Found::Unsure if undetected == Undetected::Docx => docx_of_text(written(content)?),
        Found::Written(_) | Found::Unsure => written(content)?.as_bytes().to_vec(),
    };
    Some(File {
        kind: content.kind,
        bytes,
        extension: found.extension(undetected),
    })
}

fn written<'a>(content: &'a Content) -> Option<&'a str> {
    content
        .text
        .as_deref()
        .filter(|text| !text.trim().is_empty())
}

fn picture_of(bytes: &[u8]) -> Option<Found> {
    extension_of(bytes)
        .or_else(|| is_tiff(bytes).then_some("tiff"))
        .map(Found::Picture)
}

fn is_tiff(bytes: &[u8]) -> bool {
    bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*")
}

pub fn extension_of(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some("png");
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

fn language_of(_text: &str) -> Option<&'static str> {
    None
}

fn is_formatted(_html: Option<&str>, _rtf: Option<&[u8]>) -> bool {
    false
}

fn docx_of(_html: Option<&str>, _rtf: Option<&[u8]>) -> Option<Vec<u8>> {
    None
}

fn docx_of_text(_text: &str) -> Vec<u8> {
    Vec::new()
}

#[cfg(test)]
#[path = "as_file_test.rs"]
mod tests;
