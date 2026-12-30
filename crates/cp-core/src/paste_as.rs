use crate::json_text::{self, Keyed};
use crate::kind::Kind;
use crate::line_comments;
use std::borrow::Cow;

pub use crate::markdown::markdown_of_html;
pub use crate::preview::{
    PREVIEW_CHARS, cost_per_mb, cut_short, folded, preview, preview_cost_per_mb, preview_ms,
    previews_ms, render_ms, weight,
};
use crate::preview::{grown, is_json_form, written};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content<'a> {
    pub kind: Option<Kind>,
    pub text: Option<Cow<'a, str>>,
    pub html: Option<Cow<'a, str>>,
    pub rich: bool,
    pub rtf: Option<&'a [u8]>,
    pub image: Option<&'a [u8]>,
    pub paths: Vec<String>,
    pub title: Option<Cow<'a, str>>,
    pub ocr: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Form {
    PlainText,
    Markdown,
    JsonPretty,
    JsonMinified,
    JsonKeys,
    JsonTable,
    ColorHex,
    ColorRgb,
    ColorHsl,
    ColorName,
    LinkMarkdown,
    LinkDomain,
    LinkTitled,
    CodeOneLine,
    CodeBlock,
    CodeDedented,
    TokenHeader,
    TokenClaims,
    TokenCurl,
    ImageJpeg,
    ImageOcr,
    Path,
    FileName,
    TextQuote,
    TextUpper,
    TextLower,
    AsFile,
}

impl Form {
    pub const ALL: [Form; 27] = [
        Form::PlainText,
        Form::Markdown,
        Form::JsonPretty,
        Form::JsonMinified,
        Form::JsonKeys,
        Form::JsonTable,
        Form::ColorHex,
        Form::ColorRgb,
        Form::ColorHsl,
        Form::ColorName,
        Form::LinkMarkdown,
        Form::LinkDomain,
        Form::LinkTitled,
        Form::CodeOneLine,
        Form::CodeBlock,
        Form::CodeDedented,
        Form::TokenHeader,
        Form::TokenClaims,
        Form::TokenCurl,
        Form::ImageJpeg,
        Form::ImageOcr,
        Form::Path,
        Form::FileName,
        Form::TextQuote,
        Form::TextUpper,
        Form::TextLower,
        Form::AsFile,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Form::PlainText => "plain-text",
            Form::Markdown => "markdown",
            Form::JsonPretty => "json-pretty",
            Form::JsonMinified => "json-minified",
            Form::JsonKeys => "json-keys",
            Form::JsonTable => "json-table",
            Form::ColorHex => "color-hex",
            Form::ColorRgb => "color-rgb",
            Form::ColorHsl => "color-hsl",
            Form::ColorName => "color-name",
            Form::LinkMarkdown => "link-markdown",
            Form::LinkDomain => "link-domain",
            Form::LinkTitled => "link-titled",
            Form::CodeOneLine => "code-one-line",
            Form::CodeBlock => "code-block",
            Form::CodeDedented => "code-dedented",
            Form::TokenHeader => "token-header",
            Form::TokenClaims => "token-claims",
            Form::TokenCurl => "token-curl",
            Form::ImageJpeg => "image-jpeg",
            Form::ImageOcr => "image-ocr",
            Form::Path => "path",
            Form::FileName => "file-name",
            Form::TextQuote => "text-quote",
            Form::TextUpper => "text-upper",
            Form::TextLower => "text-lower",
            Form::AsFile => "as-file",
        }
    }

    pub fn from_name(name: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|form| form.as_str() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rendered {
    Text(String),
    Jpeg(Vec<u8>),
}

impl Rendered {
    pub fn into_item(self) -> crate::item::Item {
        use crate::item::{Format, Item, Payload, SYNTHETIC_JPEG};
        match self {
            Rendered::Text(text) => Item::plain(&text),
            Rendered::Jpeg(bytes) => Item {
                kind: Some(Kind::Image),
                formats: vec![Format {
                    id: SYNTHETIC_JPEG.into(),
                    payload: Payload::stored(bytes),
                }],
            },
        }
    }
}

pub const JPEG_QUALITY: u8 = 85;

pub fn forms_for(content: &Content) -> Vec<Form> {
    offered(content, Some(&Parsed::of(content)))
}

pub fn likely_forms(content: &Content) -> Vec<Form> {
    offered(content, None)
}

pub fn forms_and_previews(content: &Content) -> Vec<(Form, Option<Rendered>)> {
    let parsed = Parsed::of(content);
    offered(content, Some(&parsed))
        .into_iter()
        .map(|form| (form, parsed.preview(form, content)))
        .collect()
}

struct Parsed<'a> {
    json: Option<&'a str>,
    keyed: Option<Keyed<'a>>,
    claims: Option<String>,
}

impl<'a> Parsed<'a> {
    fn of(content: &'a Content) -> Self {
        let text = content.text.as_deref().map(str::trim).unwrap_or_default();
        let json = (content.kind == Some(Kind::Json))
            .then(|| json_text::checked(text))
            .flatten();
        Self {
            json,
            keyed: json.and_then(Keyed::of),
            claims: (content.kind == Some(Kind::Token))
                .then(|| crate::token::payload_of(text))
                .flatten(),
        }
    }

    fn preview(&self, form: Form, content: &Content) -> Option<Rendered> {
        match (form, self.json, &self.claims) {
            (Form::JsonPretty, Some(json), _) => written(|out| json_text::pretty(json, out)),
            (Form::JsonMinified, Some(json), _) => written(|out| json_text::minified(json, out)),
            (Form::JsonKeys, Some(_), _) => self
                .keyed
                .as_ref()
                .map(|keyed| Rendered::Text(keyed.keys())),
            (Form::JsonTable, Some(_), _) => {
                let keyed = self.keyed.as_ref()?;
                grown(|room| Some(keyed.table_within(room)))
            }
            (Form::TokenClaims, _, Some(claims)) => written(|out| json_text::pretty(claims, out)),
            (Form::TokenClaims, _, None) => None,
            (other, None, _) if is_json_form(other) => None,
            (other, _, _) => preview(other, content),
        }
    }
}

fn offered(content: &Content, read: Option<&Parsed>) -> Vec<Form> {
    let mut forms = Vec::new();
    if content.rich && content.text.is_some() {
        forms.push(Form::PlainText);
    }
    if content.html.is_some() {
        forms.push(Form::Markdown);
    }
    let text = content.text.as_deref().map(str::trim).unwrap_or_default();
    match content.kind {
        Some(Kind::Json) => match read {
            None => forms.extend([
                Form::JsonPretty,
                Form::JsonMinified,
                Form::JsonKeys,
                Form::JsonTable,
            ]),
            Some(parsed) => {
                if parsed.json.is_some() {
                    forms.extend([Form::JsonPretty, Form::JsonMinified]);
                }
                if parsed.keyed.is_some() {
                    forms.extend([Form::JsonKeys, Form::JsonTable]);
                }
            }
        },
        Some(Kind::Color) => {
            if let Some(color) = parse_color(text) {
                forms.extend([Form::ColorHex, Form::ColorRgb, Form::ColorHsl]);
                if named_color(color).is_some() {
                    forms.push(Form::ColorName);
                }
            }
        }
        Some(Kind::Link) => {
            forms.push(Form::LinkMarkdown);
            if domain_of(text).is_some() {
                forms.push(Form::LinkDomain);
            }
            if title_of(content).is_some() {
                forms.push(Form::LinkTitled);
            }
        }
        Some(Kind::Code) => {
            forms.extend([Form::CodeOneLine, Form::CodeBlock, Form::CodeDedented]);
        }
        Some(Kind::Token) => {
            forms.extend([Form::TokenHeader, Form::TokenCurl]);
            let claimed = match read {
                Some(parsed) => parsed.claims.is_some(),
                None => crate::token::heads_claims(text),
            };
            if claimed {
                forms.push(Form::TokenClaims);
            }
        }
        _ => {}
    }
    if content.image.is_some() {
        forms.push(Form::ImageJpeg);
        if content.ocr.is_some_and(|ocr| !ocr.trim().is_empty()) {
            forms.push(Form::ImageOcr);
        }
    }
    if !content.paths.is_empty() {
        forms.push(Form::Path);
        if names_of(&content.paths).is_some() {
            forms.push(Form::FileName);
        }
    }
    if matches!(content.kind, Some(Kind::Text) | None) && !text.is_empty() {
        if text.lines().count() > 1 {
            forms.push(Form::CodeOneLine);
        }
        forms.extend([Form::TextQuote, Form::TextUpper, Form::TextLower]);
    }
    forms
}

pub fn plainest(content: &Content) -> Option<Form> {
    let read = content.ocr.is_some_and(|ocr| !ocr.trim().is_empty());
    if content.image.is_some() && read {
        return Some(Form::ImageOcr);
    }
    if !content.paths.is_empty() {
        return Some(Form::Path);
    }
    if content.text.as_deref().is_some_and(|text| !text.is_empty()) {
        return Some(Form::PlainText);
    }
    read.then_some(Form::ImageOcr)
}

pub fn render(form: Form, content: &Content) -> Option<Rendered> {
    let text = content.text.as_deref().map(str::trim).unwrap_or_default();
    let rendered = match form {
        Form::PlainText => content.text.as_deref()?.to_owned(),
        Form::Markdown => markdown_of_html(content.html.as_deref()?),
        Form::JsonPretty => pretty_json(text)?,
        Form::JsonMinified => json_text::text_from(json_text::checked(text)?, json_text::minified)?,
        Form::JsonKeys => Keyed::of(json_text::checked(text)?)?.keys(),
        Form::JsonTable => Keyed::of(json_text::checked(text)?)?.table(),
        Form::ColorHex => hex_of(parse_color(text)?),
        Form::ColorRgb => rgb_of(parse_color(text)?),
        Form::ColorHsl => hsl_of(parse_color(text)?),
        Form::ColorName => named_color(parse_color(text)?)?.to_owned(),
        Form::LinkMarkdown => markdown_link(title_of(content).unwrap_or(text), text),
        Form::LinkDomain => lowercase_domain(text)?,
        Form::LinkTitled => format!("{} — {text}", title_of(content)?),
        Form::CodeOneLine if content.kind == Some(Kind::Code) => {
            one_line(line_comments::as_blocks(text).as_deref().unwrap_or(text))
        }
        Form::CodeOneLine => one_line(text),
        Form::CodeBlock => fenced(text),
        Form::CodeDedented => dedent(content.text.as_deref()?),
        Form::TokenHeader => format!("Authorization: Bearer {text}"),
        Form::TokenClaims => {
            json_text::text_from(&crate::token::payload_of(text)?, json_text::pretty)?
        }
        Form::TokenCurl => format!(
            "curl -H 'Authorization: Bearer {}' \"$URL\"",
            text.replace('\'', "'\\''")
        ),
        Form::ImageJpeg => return jpeg_of(content.image?).map(Rendered::Jpeg),
        Form::ImageOcr => content.ocr?.trim().to_owned(),
        Form::Path => content.paths.join("\n"),
        Form::FileName => names_of(&content.paths)?,
        Form::TextQuote => quoted(content.text.as_deref()?),
        Form::TextUpper => content.text.as_deref()?.to_uppercase(),
        Form::TextLower => content.text.as_deref()?.to_lowercase(),
        Form::AsFile => return None,
    };
    Some(Rendered::Text(rendered))
}

fn names_of(paths: &[String]) -> Option<String> {
    let names: Vec<&str> = paths
        .iter()
        .map(|path| {
            path.rsplit(['/', '\\'])
                .next()
                .unwrap_or(path.as_str())
                .trim()
        })
        .filter(|name| !name.is_empty())
        .collect();
    (!names.is_empty()).then(|| names.join("\n"))
}

pub(crate) fn quoted(text: &str) -> String {
    text.lines()
        .map(|line| {
            if line.trim().is_empty() {
                ">".to_owned()
            } else {
                format!("> {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn title_of<'a>(content: &'a Content<'_>) -> Option<&'a str> {
    content
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
}

fn markdown_link(label: &str, url: &str) -> String {
    markdown_link_as(label, url, angled(url))
}

pub(crate) fn angled(url: &str) -> bool {
    url.contains([' ', '(', ')', '<', '>'])
}

pub(crate) fn markdown_link_as(label: &str, url: &str, angled: bool) -> String {
    let label = label.replace(['[', ']'], " ");
    if angled {
        format!("[{}](<{}>)", label.trim(), url.replace(['<', '>'], ""))
    } else {
        format!("[{}]({url})", label.trim())
    }
}

fn fenced(text: &str) -> String {
    fenced_by(text, &fence_for(text))
}

pub(crate) fn fence_for(text: &str) -> String {
    let longest = text
        .as_bytes()
        .split(|c| *c != b'`')
        .map(<[u8]>::len)
        .max()
        .unwrap_or(0);
    "`".repeat(longest.max(2) + 1)
}

pub(crate) fn fenced_by(text: &str, fence: &str) -> String {
    format!("{fence}\n{text}\n{fence}")
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f64,
}

pub fn parse_color(text: &str) -> Option<Rgba> {
    if let Some(hex) = text.strip_prefix('#') {
        let digits: Vec<u8> = hex
            .chars()
            .map(|c| c.to_digit(16).map(|d| d as u8))
            .collect::<Option<_>>()?;
        let (r, g, b, a) = match digits.as_slice() {
            [r, g, b] => (r * 17, g * 17, b * 17, 255),
            [r, r2, g, g2, b, b2] => (r * 16 + r2, g * 16 + g2, b * 16 + b2, 255),
            [r, r2, g, g2, b, b2, a, a2] => (r * 16 + r2, g * 16 + g2, b * 16 + b2, a * 16 + a2),
            _ => return None,
        };
        return Some(Rgba {
            r,
            g,
            b,
            a: f64::from(a) / 255.0,
        });
    }
    let lower = text.to_ascii_lowercase();
    let (kind, inner) = lower
        .split_once('(')
        .and_then(|(kind, rest)| Some((kind, rest.strip_suffix(')')?)))?;
    let parts: Vec<(f64, bool)> = inner
        .split(',')
        .map(|part| {
            let part = part.trim();
            let percent = part.ends_with('%');
            part.trim_end_matches('%')
                .parse::<f64>()
                .ok()
                .map(|value| (value, percent))
        })
        .collect::<Option<_>>()?;
    let alpha = |value: Option<&(f64, bool)>| match value {
        Some((value, true)) => (value / 100.0).clamp(0.0, 1.0),
        Some((value, false)) => value.clamp(0.0, 1.0),
        None => 1.0,
    };
    let byte = |(value, percent): (f64, bool)| {
        channel(if percent {
            value * 255.0 / 100.0
        } else {
            value
        })
    };
    match (kind, parts.as_slice()) {
        ("rgb", [r, g, b]) | ("rgba", [r, g, b, _]) => Some(Rgba {
            r: byte(*r),
            g: byte(*g),
            b: byte(*b),
            a: alpha(parts.get(3)),
        }),
        ("hsl", [(h, _), (s, _), (l, _)]) | ("hsla", [(h, _), (s, _), (l, _), _]) => {
            let (r, g, b) = rgb_of_hsl(*h, s / 100.0, l / 100.0);
            Some(Rgba {
                r,
                g,
                b,
                a: alpha(parts.get(3)),
            })
        }
        _ => None,
    }
}

fn channel(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

fn rgb_of_hsl(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 360.0;
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = |mut t: f64| {
        t = t.rem_euclid(1.0);
        let value = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        channel(value * 255.0)
    };
    (hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0))
}

pub const NAME_WITHIN: u32 = 30;

pub fn named_color(color: Rgba) -> Option<&'static str> {
    if color.a < 1.0 {
        return None;
    }
    let (name, apart) = NAMED
        .iter()
        .map(|(name, rgb)| (*name, redmean_squared([color.r, color.g, color.b], *rgb)))
        .min_by_key(|(_, apart)| *apart)?;
    (apart <= 512 * NAME_WITHIN * NAME_WITHIN).then_some(name)
}

fn redmean_squared(a: [u8; 3], b: [u8; 3]) -> u32 {
    let reds = u32::from(a[0]) + u32::from(b[0]);
    let delta = |i: usize| {
        let d = i32::from(a[i]) - i32::from(b[i]);
        (d * d) as u32
    };
    (1024 + reds) * delta(0) + 2048 * delta(1) + (1024 + 510 - reds) * delta(2)
}

pub(crate) const NAMED: [(&str, [u8; 3]); 139] = [
    ("aliceblue", [0xF0, 0xF8, 0xFF]),
    ("antiquewhite", [0xFA, 0xEB, 0xD7]),
    ("aquamarine", [0x7F, 0xFF, 0xD4]),
    ("azure", [0xF0, 0xFF, 0xFF]),
    ("beige", [0xF5, 0xF5, 0xDC]),
    ("bisque", [0xFF, 0xE4, 0xC4]),
    ("black", [0x00, 0x00, 0x00]),
    ("blanchedalmond", [0xFF, 0xEB, 0xCD]),
    ("blue", [0x00, 0x00, 0xFF]),
    ("blueviolet", [0x8A, 0x2B, 0xE2]),
    ("brown", [0xA5, 0x2A, 0x2A]),
    ("burlywood", [0xDE, 0xB8, 0x87]),
    ("cadetblue", [0x5F, 0x9E, 0xA0]),
    ("chartreuse", [0x7F, 0xFF, 0x00]),
    ("chocolate", [0xD2, 0x69, 0x1E]),
    ("coral", [0xFF, 0x7F, 0x50]),
    ("cornflowerblue", [0x64, 0x95, 0xED]),
    ("cornsilk", [0xFF, 0xF8, 0xDC]),
    ("crimson", [0xDC, 0x14, 0x3C]),
    ("cyan", [0x00, 0xFF, 0xFF]),
    ("darkblue", [0x00, 0x00, 0x8B]),
    ("darkcyan", [0x00, 0x8B, 0x8B]),
    ("darkgoldenrod", [0xB8, 0x86, 0x0B]),
    ("darkgray", [0xA9, 0xA9, 0xA9]),
    ("darkgreen", [0x00, 0x64, 0x00]),
    ("darkkhaki", [0xBD, 0xB7, 0x6B]),
    ("darkmagenta", [0x8B, 0x00, 0x8B]),
    ("darkolivegreen", [0x55, 0x6B, 0x2F]),
    ("darkorange", [0xFF, 0x8C, 0x00]),
    ("darkorchid", [0x99, 0x32, 0xCC]),
    ("darkred", [0x8B, 0x00, 0x00]),
    ("darksalmon", [0xE9, 0x96, 0x7A]),
    ("darkseagreen", [0x8F, 0xBC, 0x8F]),
    ("darkslateblue", [0x48, 0x3D, 0x8B]),
    ("darkslategray", [0x2F, 0x4F, 0x4F]),
    ("darkturquoise", [0x00, 0xCE, 0xD1]),
    ("darkviolet", [0x94, 0x00, 0xD3]),
    ("deeppink", [0xFF, 0x14, 0x93]),
    ("deepskyblue", [0x00, 0xBF, 0xFF]),
    ("dimgray", [0x69, 0x69, 0x69]),
    ("dodgerblue", [0x1E, 0x90, 0xFF]),
    ("firebrick", [0xB2, 0x22, 0x22]),
    ("floralwhite", [0xFF, 0xFA, 0xF0]),
    ("forestgreen", [0x22, 0x8B, 0x22]),
    ("gainsboro", [0xDC, 0xDC, 0xDC]),
    ("ghostwhite", [0xF8, 0xF8, 0xFF]),
    ("gold", [0xFF, 0xD7, 0x00]),
    ("goldenrod", [0xDA, 0xA5, 0x20]),
    ("gray", [0x80, 0x80, 0x80]),
    ("green", [0x00, 0x80, 0x00]),
    ("greenyellow", [0xAD, 0xFF, 0x2F]),
    ("honeydew", [0xF0, 0xFF, 0xF0]),
    ("hotpink", [0xFF, 0x69, 0xB4]),
    ("indianred", [0xCD, 0x5C, 0x5C]),
    ("indigo", [0x4B, 0x00, 0x82]),
    ("ivory", [0xFF, 0xFF, 0xF0]),
    ("khaki", [0xF0, 0xE6, 0x8C]),
    ("lavender", [0xE6, 0xE6, 0xFA]),
    ("lavenderblush", [0xFF, 0xF0, 0xF5]),
    ("lawngreen", [0x7C, 0xFC, 0x00]),
    ("lemonchiffon", [0xFF, 0xFA, 0xCD]),
    ("lightblue", [0xAD, 0xD8, 0xE6]),
    ("lightcoral", [0xF0, 0x80, 0x80]),
    ("lightcyan", [0xE0, 0xFF, 0xFF]),
    ("lightgoldenrodyellow", [0xFA, 0xFA, 0xD2]),
    ("lightgray", [0xD3, 0xD3, 0xD3]),
    ("lightgreen", [0x90, 0xEE, 0x90]),
    ("lightpink", [0xFF, 0xB6, 0xC1]),
    ("lightsalmon", [0xFF, 0xA0, 0x7A]),
    ("lightseagreen", [0x20, 0xB2, 0xAA]),
    ("lightskyblue", [0x87, 0xCE, 0xFA]),
    ("lightslategray", [0x77, 0x88, 0x99]),
    ("lightsteelblue", [0xB0, 0xC4, 0xDE]),
    ("lightyellow", [0xFF, 0xFF, 0xE0]),
    ("lime", [0x00, 0xFF, 0x00]),
    ("limegreen", [0x32, 0xCD, 0x32]),
    ("linen", [0xFA, 0xF0, 0xE6]),
    ("magenta", [0xFF, 0x00, 0xFF]),
    ("maroon", [0x80, 0x00, 0x00]),
    ("mediumaquamarine", [0x66, 0xCD, 0xAA]),
    ("mediumblue", [0x00, 0x00, 0xCD]),
    ("mediumorchid", [0xBA, 0x55, 0xD3]),
    ("mediumpurple", [0x93, 0x70, 0xDB]),
    ("mediumseagreen", [0x3C, 0xB3, 0x71]),
    ("mediumslateblue", [0x7B, 0x68, 0xEE]),
    ("mediumspringgreen", [0x00, 0xFA, 0x9A]),
    ("mediumturquoise", [0x48, 0xD1, 0xCC]),
    ("mediumvioletred", [0xC7, 0x15, 0x85]),
    ("midnightblue", [0x19, 0x19, 0x70]),
    ("mintcream", [0xF5, 0xFF, 0xFA]),
    ("mistyrose", [0xFF, 0xE4, 0xE1]),
    ("moccasin", [0xFF, 0xE4, 0xB5]),
    ("navajowhite", [0xFF, 0xDE, 0xAD]),
    ("navy", [0x00, 0x00, 0x80]),
    ("oldlace", [0xFD, 0xF5, 0xE6]),
    ("olive", [0x80, 0x80, 0x00]),
    ("olivedrab", [0x6B, 0x8E, 0x23]),
    ("orange", [0xFF, 0xA5, 0x00]),
    ("orangered", [0xFF, 0x45, 0x00]),
    ("orchid", [0xDA, 0x70, 0xD6]),
    ("palegoldenrod", [0xEE, 0xE8, 0xAA]),
    ("palegreen", [0x98, 0xFB, 0x98]),
    ("paleturquoise", [0xAF, 0xEE, 0xEE]),
    ("palevioletred", [0xDB, 0x70, 0x93]),
    ("papayawhip", [0xFF, 0xEF, 0xD5]),
    ("peachpuff", [0xFF, 0xDA, 0xB9]),
    ("peru", [0xCD, 0x85, 0x3F]),
    ("pink", [0xFF, 0xC0, 0xCB]),
    ("plum", [0xDD, 0xA0, 0xDD]),
    ("powderblue", [0xB0, 0xE0, 0xE6]),
    ("purple", [0x80, 0x00, 0x80]),
    ("rebeccapurple", [0x66, 0x33, 0x99]),
    ("red", [0xFF, 0x00, 0x00]),
    ("rosybrown", [0xBC, 0x8F, 0x8F]),
    ("royalblue", [0x41, 0x69, 0xE1]),
    ("saddlebrown", [0x8B, 0x45, 0x13]),
    ("salmon", [0xFA, 0x80, 0x72]),
    ("sandybrown", [0xF4, 0xA4, 0x60]),
    ("seagreen", [0x2E, 0x8B, 0x57]),
    ("seashell", [0xFF, 0xF5, 0xEE]),
    ("sienna", [0xA0, 0x52, 0x2D]),
    ("silver", [0xC0, 0xC0, 0xC0]),
    ("skyblue", [0x87, 0xCE, 0xEB]),
    ("slateblue", [0x6A, 0x5A, 0xCD]),
    ("slategray", [0x70, 0x80, 0x90]),
    ("snow", [0xFF, 0xFA, 0xFA]),
    ("springgreen", [0x00, 0xFF, 0x7F]),
    ("steelblue", [0x46, 0x82, 0xB4]),
    ("tan", [0xD2, 0xB4, 0x8C]),
    ("teal", [0x00, 0x80, 0x80]),
    ("thistle", [0xD8, 0xBF, 0xD8]),
    ("tomato", [0xFF, 0x63, 0x47]),
    ("turquoise", [0x40, 0xE0, 0xD0]),
    ("violet", [0xEE, 0x82, 0xEE]),
    ("wheat", [0xF5, 0xDE, 0xB3]),
    ("white", [0xFF, 0xFF, 0xFF]),
    ("whitesmoke", [0xF5, 0xF5, 0xF5]),
    ("yellow", [0xFF, 0xFF, 0x00]),
    ("yellowgreen", [0x9A, 0xCD, 0x32]),
];

fn hex_of(color: Rgba) -> String {
    if color.a < 1.0 {
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            color.r,
            color.g,
            color.b,
            channel(color.a * 255.0)
        )
    } else {
        format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b)
    }
}

fn rgb_of(color: Rgba) -> String {
    if color.a < 1.0 {
        format!(
            "rgba({}, {}, {}, {})",
            color.r,
            color.g,
            color.b,
            trim_float(color.a)
        )
    } else {
        format!("rgb({}, {}, {})", color.r, color.g, color.b)
    }
}

fn hsl_of(color: Rgba) -> String {
    let (r, g, b) = (
        f64::from(color.r) / 255.0,
        f64::from(color.g) / 255.0,
        f64::from(color.b) / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let delta = max - min;
    let (h, s) = if delta == 0.0 {
        (0.0, 0.0)
    } else {
        let s = delta / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == r {
            60.0 * (((g - b) / delta).rem_euclid(6.0))
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        (h, s)
    };
    let (h, s, l) = (
        h.round() as i64,
        (s * 100.0).round() as i64,
        (l * 100.0).round() as i64,
    );
    if color.a < 1.0 {
        format!("hsla({h}, {s}%, {l}%, {})", trim_float(color.a))
    } else {
        format!("hsl({h}, {s}%, {l}%)")
    }
}

fn trim_float(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub fn domain_of(url: &str) -> Option<&str> {
    let rest = match url.trim().split_once(':') {
        Some((scheme, rest))
            if scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)) =>
        {
            rest.trim_start_matches('/')
        }
        _ => url.trim(),
    };
    if rest.is_empty() {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    let host = match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => name,
        _ => host,
    };
    let host = host.strip_prefix("www.").unwrap_or(host);
    (!host.is_empty() && host.contains('.')).then_some(host)
}

fn lowercase_domain(url: &str) -> Option<String> {
    domain_of(url).map(str::to_ascii_lowercase)
}

pub fn pretty_json(text: &str) -> Option<String> {
    json_text::text_from(json_text::checked(text)?, json_text::pretty)
}

pub(crate) fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn dedent(text: &str) -> String {
    dedent_by(text, common_indent(text))
}

pub(crate) fn common_indent(text: &str) -> &str {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| &line[..line.len() - line.trim_start().len()])
        .reduce(|shared, next| {
            let kept = shared
                .chars()
                .zip(next.chars())
                .take_while(|(a, b)| a == b)
                .map(|(a, _)| a.len_utf8())
                .sum();
            &shared[..kept]
        })
        .unwrap_or("")
}

pub(crate) fn dedent_by(text: &str, common: &str) -> String {
    let mut out = text
        .lines()
        .map(|line| {
            line.strip_prefix(common)
                .unwrap_or_else(|| line.trim_start())
        })
        .collect::<Vec<_>>()
        .join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn jpeg_of(png: &[u8]) -> Option<Vec<u8>> {
    let decoded = image::load_from_memory(png).ok()?.to_rgba8();
    let (width, height) = decoded.dimensions();
    let mut flat = image::RgbImage::new(width, height);
    for (x, y, pixel) in decoded.enumerate_pixels() {
        let alpha = u32::from(pixel[3]);
        let over_white = |c: u8| ((u32::from(c) * alpha + 255 * (255 - alpha)) / 255) as u8;
        flat.put_pixel(
            x,
            y,
            image::Rgb([
                over_white(pixel[0]),
                over_white(pixel[1]),
                over_white(pixel[2]),
            ]),
        );
    }
    let mut out = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
    flat.write_with_encoder(encoder).ok()?;
    Some(out)
}

#[cfg(test)]
#[path = "paste_as_test.rs"]
mod tests;
