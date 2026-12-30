#[path = "word_docx.rs"]
mod docx;
#[path = "word_html.rs"]
mod html;
#[path = "word_page.rs"]
mod page;
#[path = "word_rtf.rs"]
mod rtf;

use page::Page;

pub const LARGEST_COPY: usize = 64 * 1024 * 1024;

pub const PEEKED: usize = 1024 * 1024;

const MOST_WRITTEN: usize = 256 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Whole,
    UntilFormatted,
}

pub fn docx_of(html: Option<&str>, rtf: Option<&[u8]>) -> Option<Vec<u8>> {
    docx::written(&page_of(html, rtf, Reading::Whole)?, MOST_WRITTEN)
}

pub fn is_formatted(html: Option<&str>, rtf: Option<&[u8]>) -> bool {
    page_of(html, rtf, Reading::UntilFormatted).is_some_and(|page| page.formatted)
}

pub fn docx_of_text(text: &str) -> Vec<u8> {
    let text = text.replace("\r\n", "\n");
    docx::written_as_lines(text.split(['\n', '\r'])).unwrap_or_default()
}

fn page_of(html: Option<&str>, rtf: Option<&[u8]>, reading: Reading) -> Option<Page> {
    html.filter(|html| html.len() <= LARGEST_COPY)
        .map(|html| html::read(html, reading))
        .filter(|page| !page.blocks.is_empty())
        .or_else(|| {
            rtf.filter(|rtf| rtf.len() <= LARGEST_COPY)
                .map(|rtf| rtf::read(rtf, reading))
                .filter(|page| !page.blocks.is_empty())
        })
}

#[cfg(test)]
#[path = "word_test.rs"]
mod tests;

#[cfg(test)]
#[path = "word_html_test.rs"]
mod html_tests;

#[cfg(test)]
#[path = "word_properties_test.rs"]
mod properties;
