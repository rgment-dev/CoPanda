use super::*;
use crate::look::{Accent, Colors, Tokens, Tone};
use crate::palette::palette;

fn worn_in(tone: Tone, light: bool, own: Tokens) -> Palette {
    let colors = Colors {
        light: own,
        dark: own,
    };
    palette(tone, Accent::Indigo, &colors, light, false)
}

fn everyone(own: Tokens) -> impl Iterator<Item = Palette> {
    [Tone::Violet, Tone::Slate]
        .into_iter()
        .flat_map(move |tone| [false, true].map(|light| worn_in(tone, light, own)))
}

fn said_by(inks: &Inks) -> Vec<u32> {
    [inks.body, inks.muted, inks.accent, inks.danger]
        .into_iter()
        .chain(inks.hues)
        .collect()
}

fn no_worse(before: &Inks, was: &[u32], now: &Inks, grounds: &[u32]) {
    for (old, new) in said_by(before).into_iter().zip(said_by(now)) {
        let least = weakest(old, was).min(READABLE);
        for ground in grounds {
            let reads = contrast(new, *ground);
            assert!(
                reads >= least,
                "{new:06X} over {ground:06X}: {reads:.2} < {least:.2}"
            );
        }
    }
}

fn reads_over_the_material(worn: &Palette) {
    let (said, coats) = coated(worn, Finish::Glass);
    let was_card = [worn.card, worn.tile, worn.hover, worn.menu];
    for end in material(worn.panel) {
        let panel = coats.panel.over(end);
        let footer = coats.footer.over(panel);
        let cards = [coats.card, coats.hover, coats.field].map(|coat| coat.over(panel));
        no_worse(
            &worn.on_panel,
            &[worn.panel],
            &said.on_panel,
            &[panel, footer],
        );
        no_worse(&worn.on_card, &was_card, &said.on_card, &cards);
    }
}

#[test]
fn glass_is_worn_only_when_asked_for_and_nothing_stands_against_it() {
    assert_eq!(Finish::Glass.worn(true, false), Finish::Glass);
    assert_eq!(Finish::Glass.worn(false, false), Finish::Solid);
    assert_eq!(Finish::Glass.worn(true, true), Finish::Solid);
    assert_eq!(Finish::Solid.worn(true, false), Finish::Solid);
}

#[test]
fn a_solid_finish_keeps_every_color_and_lets_nothing_through() {
    for worn in everyone(Tokens::default()) {
        let (said, coats) = coated(&worn, Finish::Solid);
        assert_eq!(said, worn);
        assert_eq!(coats.panel.argb(), 0xFF00_0000 | worn.panel);
        assert_eq!(coats.footer.argb(), 0xFF00_0000 | worn.footer);
        assert_eq!(coats.card.argb(), 0xFF00_0000 | worn.card);
        assert_eq!(coats.field.argb(), 0xFF00_0000 | worn.card);
        assert_eq!(coats.hover.argb(), 0xFF00_0000 | worn.hover);
        assert_eq!(coats.menu.argb(), 0xFF00_0000 | worn.menu);
    }
}

#[test]
fn both_themes_let_the_material_through_and_still_read_at_either_end_of_it() {
    for worn in everyone(Tokens::default()) {
        let (_, coats) = coated(&worn, Finish::Glass);
        let asked = if worn.light_ground {
            PANEL_LIGHT
        } else {
            PANEL_DARK
        };
        assert!(coats.panel.alpha <= asked, "{:?}", coats.panel);
        reads_over_the_material(&worn);
    }
}

#[test]
fn a_highlight_of_ones_own_leaves_the_cards_as_they_were() {
    let own = Tokens {
        highlight: Some(0x7A3B12),
        ..Tokens::default()
    };
    for (own, plain) in everyone(own).zip(everyone(Tokens::default())) {
        assert_eq!(
            coated(&own, Finish::Glass).1,
            coated(&plain, Finish::Glass).1
        );
    }
}

#[test]
fn colors_of_ones_own_read_over_the_material_as_well_as_they_did_before() {
    let grounds = [0x000000, 0x6E6E6E, 0x7A3B12, 0x9AA5B1, 0xFFFFFF];
    for background in grounds.map(Some).into_iter().chain([None]) {
        for card in grounds.map(Some).into_iter().chain([None]) {
            for worn in everyone(Tokens {
                background,
                card,
                ..Tokens::default()
            }) {
                reads_over_the_material(&worn);
            }
        }
    }
}

#[test]
fn a_finish_nobody_knows_reads_as_solid_and_leaves_the_rest_alone() {
    for (said, finish) in [
        ("\"glass\"", Finish::Glass),
        ("\"solid\"", Finish::Solid),
        ("\"velvet\"", Finish::Solid),
        ("3", Finish::Solid),
        ("[\"glass\"]", Finish::Solid),
    ] {
        let text = format!("finish = {said}\ntheme = \"dark\"\n");
        let kept: crate::Config = toml::from_str(&text).expect("reads");
        assert_eq!(kept.finish, finish, "{said}");
        assert_eq!(kept.theme, crate::Theme::Dark, "{said}");
    }
}

#[test]
fn what_is_written_reads_even_when_the_material_does_not_tone_down_a_white_or_black_page() {
    for worn in everyone(Tokens::default()) {
        let (said, coats) = coated(&worn, Finish::Glass);
        for page in [0x000000, 0xFFFFFF] {
            let panel = coats.panel.over(page);
            let card = coats.card.over(panel);
            for (inks, ground) in [(said.on_panel, panel), (said.on_card, card)] {
                for ink in [inks.body, inks.muted] {
                    let reads = contrast(ink, ground);
                    assert!(reads >= READABLE, "{ink:06X} over {ground:06X}: {reads:.2}");
                }
            }
        }
    }
}
