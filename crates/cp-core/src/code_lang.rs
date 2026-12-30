use crate::code_lang_marks::{MARKS, OTHER};
use crate::code_lang_shape::shape_of;
use regex::bytes::{Regex, RegexBuilder};
use std::sync::LazyLock;

const READ_TO_TELL: usize = 4 * 1024;

const ENOUGH: i32 = 4;

const AHEAD: i32 = 3;

/// The plain form of each family goes first: it wins a tie with the ones that extend it.
const FAMILIES: &[&[&str]] = &[
    &["c", "cpp", "m"],
    &["js", "ts", "jsx", "tsx"],
    &["css", "scss"],
    &["html", "vue"],
];

const INTERPRETERS: &[(&str, &str)] = &[
    ("python", "py"),
    ("node", "js"),
    ("ruby", "rb"),
    ("perl", "pl"),
    ("php", "php"),
    ("lua", "lua"),
    ("Rscript", "r"),
    ("pwsh", "ps1"),
    ("bash", "sh"),
    ("zsh", "sh"),
    ("dash", "sh"),
    ("ksh", "sh"),
    ("sh", "sh"),
];

struct Told {
    languages: Vec<&'static str>,
    weight: i32,
    mark: Regex,
}

static TOLD: LazyLock<Vec<Told>> = LazyLock::new(|| {
    MARKS
        .iter()
        .filter_map(|(languages, weight, mark)| {
            Some(Told {
                languages: languages.split(' ').collect(),
                weight: *weight,
                mark: ready(mark)?,
            })
        })
        .collect()
});

fn ready(mark: &str) -> Option<Regex> {
    RegexBuilder::new(mark)
        .unicode(false)
        .multi_line(true)
        .build()
        .ok()
}

/// Builds the marks ahead, so the first card asked about does not wait for them.
pub fn prepare() {
    LazyLock::force(&TOLD);
}

/// The extension of the language a piece of code is in, without its dot; `None` when in doubt.
pub fn extension_of(text: &str) -> Option<&'static str> {
    let text = text.trim_start_matches('\u{feff}');
    let opening = opening_of(text);
    if opening.len() == text.len() && is_json(text) {
        return Some("json");
    }
    let begun = opening.trim_start();
    if begun.starts_with("#!") && !begun.starts_with("#![") {
        return interpreter(begun.lines().next()?);
    }
    certain(begun).or_else(|| likely(opening))
}

fn opening_of(text: &str) -> &str {
    if text.len() <= READ_TO_TELL {
        return text;
    }
    let opening = &text[..text.floor_char_boundary(READ_TO_TELL)];
    opening.rfind('\n').map_or(opening, |line| &opening[..line])
}

fn is_json(text: &str) -> bool {
    text.trim_start().starts_with(['{', '['])
        && serde_json::from_str::<serde_json::Value>(text).is_ok()
}

fn certain(text: &str) -> Option<&'static str> {
    if text.starts_with("<?php") {
        return Some("php");
    }
    if text.starts_with("<?xml") {
        return Some("xml");
    }
    let begins = |start: &str| text.lines().any(|line| line.starts_with(start));
    if begins("```") {
        return Some("md");
    }
    if begins("diff --git ") || begins("@@ -") {
        return Some("diff");
    }
    let component = ["export default", "defineProps(", "<script setup"];
    if begins("<script") && component.iter().any(|part| text.contains(part)) {
        return Some("vue");
    }
    None
}

fn interpreter(shebang: &str) -> Option<&'static str> {
    let named = shebang
        .trim_start_matches("#!")
        .split_whitespace()
        .filter_map(|part| part.rsplit('/').next())
        .find(|part| *part != "env" && !part.starts_with('-'))?;
    let named = named.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    INTERPRETERS
        .iter()
        .find_map(|(name, extension)| (*name == named).then_some(*extension))
}

fn likely(text: &str) -> Option<&'static str> {
    let shape = shape_of(text);
    let mut scores: Vec<(&'static str, i32)> = Vec::new();
    for told in TOLD.iter().filter(|told| told.mark.is_match(&shape)) {
        for language in &told.languages {
            match scores.iter_mut().find(|(one, _)| one == language) {
                Some((_, score)) => *score += told.weight,
                None => scores.push((language, told.weight)),
            }
        }
    }
    scores.sort_by_key(|(language, score)| (-score, place(language), *language));
    let (first, score) = *scores.first()?;
    let second = scores
        .iter()
        .find(|(language, _)| !akin(first, language))
        .map_or(0, |(_, score)| *score);
    (first != OTHER && score >= ENOUGH && score - second >= AHEAD).then_some(first)
}

fn place(language: &str) -> usize {
    FAMILIES
        .iter()
        .find_map(|family| family.iter().position(|one| *one == language))
        .unwrap_or(0)
}

fn akin(one: &str, other: &str) -> bool {
    one == other
        || FAMILIES
            .iter()
            .any(|family| family.contains(&one) && family.contains(&other))
}

#[cfg(test)]
#[path = "code_lang_test.rs"]
mod tests;
