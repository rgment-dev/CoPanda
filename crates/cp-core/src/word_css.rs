use super::super::page::{Raised, Rgb};
use crate::paint::rgba_of;
use crate::paste_as::NAMED;
use std::collections::HashMap;

const LONGEST_SHEET: usize = 256 * 1024;

const MOST_CLASSES: usize = 4;

const MOST_RULES_OF_A_NAME: usize = 8;

const LARGEST_HALF_POINTS: f32 = 3_276.0;

const DEFAULT_HALF_POINTS: u16 = 24;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum White {
    #[default]
    Collapsed,
    Lines,
    Kept,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Size {
    HalfPoints(f32),
    Times(f32),
}

impl Size {
    pub fn against(self, parent: Option<u16>) -> Option<u16> {
        let half_points = match self {
            Size::HalfPoints(size) => size,
            Size::Times(times) => f32::from(parent.unwrap_or(DEFAULT_HALF_POINTS)) * times,
        };
        (half_points >= 2.0).then(|| half_points.round().min(LARGEST_HALF_POINTS) as u16)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Patch {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub undecorated: bool,
    pub underline: bool,
    pub strike: bool,
    pub raised: Option<Raised>,
    pub color: Option<Option<Rgb>>,
    pub size: Option<Size>,
    pub white: Option<White>,
    pub hidden: bool,
    pub spaced: Option<bool>,
    pub unmarked: Option<bool>,
    pub listed: Option<(u32, u8)>,
    pub is_marker: bool,
}

impl Patch {
    pub fn of(style: &str) -> Self {
        let mut patch = Self::default();
        for (property, value) in style.split(';').filter_map(|rule| rule.split_once(':')) {
            let value = value.to_ascii_lowercase();
            let value = value.trim().trim_end_matches("!important").trim_end();
            patch.declare(property.trim().to_ascii_lowercase().as_str(), value);
        }
        patch
    }

    fn declare(&mut self, property: &str, value: &str) {
        match property {
            "font-weight" => self.bold = is_bold(value).or(self.bold),
            "font-style" => match value {
                "italic" => self.italic = Some(true),
                "normal" => self.italic = Some(false),
                slanted if slanted.starts_with("oblique") => self.italic = Some(true),
                _ => {}
            },
            "font" => {
                self.size = value
                    .split_ascii_whitespace()
                    .find_map(|part| size_of(part.split('/').next()?))
                    .or(self.size);
                for part in value.split_ascii_whitespace() {
                    self.bold = is_bold(part).filter(|bold| *bold).or(self.bold);
                    self.italic = (part == "italic").then_some(true).or(self.italic);
                }
            }
            "font-size" => self.size = size_of(value).or(self.size),
            "text-decoration" | "text-decoration-line" => {
                self.undecorated |= value.starts_with("none");
                self.underline = value.contains("underline");
                self.strike = value.contains("line-through");
            }
            "vertical-align" => {
                self.raised = match value {
                    "super" => Some(Raised::Above),
                    "sub" => Some(Raised::Below),
                    "baseline" => Some(Raised::No),
                    _ => self.raised,
                }
            }
            "color" => self.color = color_of(value).or(self.color),
            "white-space" | "white-space-collapse" => {
                self.white = match value {
                    "normal" | "nowrap" | "collapse" => Some(White::Collapsed),
                    "pre-line" | "preserve-breaks" => Some(White::Lines),
                    kept if ["pre", "break-spaces"]
                        .iter()
                        .any(|one| kept.starts_with(one)) =>
                    {
                        Some(White::Kept)
                    }
                    _ => self.white,
                }
            }
            "display" => self.hidden = value == "none",
            "mso-hide" => self.hidden |= value == "all",
            "margin" => {
                let sides: Vec<&str> = value.split_ascii_whitespace().take(4).collect();
                self.spaced = sides
                    .get(2)
                    .or(sides.first())
                    .map(|side| is_some_room(side));
            }
            "margin-bottom" => self.spaced = Some(is_some_room(value)),
            "list-style" | "list-style-type" => {
                self.unmarked = Some(value.split_ascii_whitespace().any(|part| part == "none"));
            }
            "mso-list" => self.listed_by_word(value),
            _ => {}
        }
    }

    fn listed_by_word(&mut self, value: &str) {
        self.is_marker |= value == "ignore";
        let part = |name: &str| {
            value
                .split_ascii_whitespace()
                .find_map(|part| part.strip_prefix(name)?.parse::<u32>().ok())
        };
        if let Some(level) = part("level") {
            let level = level.clamp(1, 9) as u8 - 1;
            self.listed = Some((part("lfo").unwrap_or_default(), level));
        }
    }
}

fn is_bold(value: &str) -> Option<bool> {
    match value {
        "bold" | "bolder" => Some(true),
        "normal" | "lighter" => Some(false),
        weight => weight.parse::<u16>().ok().map(|weight| weight >= 600),
    }
}

fn is_some_room(side: &str) -> bool {
    let number = side.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
    number.parse::<f32>().is_ok_and(|room| room > 0.0)
}

fn size_of(value: &str) -> Option<Size> {
    let unit = value.find(|c: char| c.is_ascii_alphabetic() || c == '%')?;
    let (number, unit) = value.split_at(unit);
    let number = number.parse::<f32>().ok().filter(|one| one.is_finite())?;
    match unit {
        "px" => Some(Size::HalfPoints(number * 1.5)),
        "pt" => Some(Size::HalfPoints(number * 2.0)),
        "rem" => Some(Size::HalfPoints(number * f32::from(DEFAULT_HALF_POINTS))),
        "em" => Some(Size::Times(number)),
        "%" => Some(Size::Times(number / 100.0)),
        _ => None,
    }
}

pub fn color_of(value: &str) -> Option<Option<Rgb>> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("windowtext") || value.eq_ignore_ascii_case("auto") {
        return Some(None);
    }
    let name = value.to_ascii_lowercase().replace("grey", "gray");
    let name = match name.as_str() {
        "aqua" => "cyan",
        "fuchsia" => "magenta",
        other => other,
    };
    if let Some((_, color)) = NAMED.iter().find(|(known, _)| *known == name) {
        return Some(Some(*color));
    }
    let color = rgba_of(value)?;
    Some((color.alpha > 0).then_some([color.red, color.green, color.blue]))
}

#[derive(Default)]
pub struct Sheet {
    rules: HashMap<String, Vec<Patch>>,
}

impl Sheet {
    pub fn learn(&mut self, css: &str) {
        let css = &css[..css.floor_char_boundary(LONGEST_SHEET)];
        let css = without_comments(css);
        for rule in css.split('}') {
            let Some((selectors, declared)) = rule.split_once('{') else {
                continue;
            };
            let patch = Patch::of(declared);
            if patch == Patch::default() {
                continue;
            }
            for selector in selectors.split(',').map(str::trim) {
                if !is_plain(selector) {
                    continue;
                }
                let rules = self.rules.entry(selector.to_ascii_lowercase()).or_default();
                if rules.len() < MOST_RULES_OF_A_NAME {
                    rules.push(patch);
                }
            }
        }
    }

    pub fn patches_for(&self, name: &str, class: &str) -> impl Iterator<Item = Patch> + use<> {
        let mut found = Vec::new();
        if !self.rules.is_empty() {
            let mut look_up = |selector: &str| {
                found.extend(self.rules.get(selector).into_iter().flatten().copied());
            };
            look_up(name);
            for class in class.split_ascii_whitespace().take(MOST_CLASSES) {
                let class = class.to_ascii_lowercase();
                look_up(&format!(".{class}"));
                look_up(&format!("{name}.{class}"));
            }
        }
        found.into_iter()
    }
}

fn is_plain(selector: &str) -> bool {
    !selector.is_empty()
        && selector
            .chars()
            .all(|c| c.is_alphanumeric() || "-_.".contains(c))
        && selector.matches('.').count() <= 1
}

fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        rest = rest[at + 2..]
            .find("*/")
            .map_or("", |end| &rest[at + 2 + end + 2..]);
    }
    out.push_str(rest);
    out.replace("<!--", "").replace("-->", "")
}
