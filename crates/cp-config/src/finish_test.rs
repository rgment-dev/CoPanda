use super::*;
use crate::look::{Accent, Colors, Tokens, Tone};
use crate::palette::palette;

fn worn_in(tone: Tone, light: bool, own: Tokens) -> Palette {
    accented(tone, Accent::Indigo, light, own)
}

fn accented(tone: Tone, accent: Accent, light: bool, own: Tokens) -> Palette {
    let colors = Colors {
        light: own,
        dark: own,
    };
    palette(tone, accent, &colors, light, false)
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
        let chosen = [coats.selected.over(panel), coats.selected_solid];
        no_worse(&worn.on_lit, &[worn.selected], &said.on_lit, &chosen);
        if coats.selected.alpha < 1.0 {
            no_worse(&worn.on_card, &was_card, &said.on_card, &chosen);
        }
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
        assert_eq!(coats.selected.argb(), 0xFF00_0000 | worn.selected);
    }
}

#[test]
fn both_themes_let_the_material_through_and_still_read_at_either_end_of_it() {
    for worn in everyone(Tokens::default()) {
        let (_, coats) = coated(&worn, Finish::Glass);
        let asked = if worn.light_ground {
            PANEL_LIGHT
        } else {
            PANEL_STEEP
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
        let highlight = own.selected;
        let (_, own) = coated(&own, Finish::Glass);
        let (_, plain) = coated(&plain, Finish::Glass);
        assert_eq!(own.selected, Coat::solid(highlight));
        assert_eq!(
            Coats {
                selected: plain.selected,
                selected_solid: plain.selected_solid,
                ..own
            },
            plain
        );
    }
}

#[test]
fn the_chosen_card_is_a_veil_of_the_accent_and_reads_with_every_accent() {
    for tone in [Tone::Violet, Tone::Slate] {
        for accent in Accent::ALL {
            for light in [false, true] {
                let worn = accented(tone, accent, light, Tokens::default());
                let (_, coats) = coated(&worn, Finish::Glass);
                let asked = if light { 0.7564 } else { 0.20 };
                assert!(
                    (coats.selected.alpha - asked).abs() < 0.001,
                    "{accent:?} {light}: {:?}",
                    coats.selected
                );
                reads_over_the_material(&worn);
            }
        }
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
fn only_a_solid_finish_that_was_kept_is_not_glass_and_the_rest_is_left_alone() {
    for (said, finish) in [
        ("", Finish::Glass),
        ("finish = \"glass\"", Finish::Glass),
        ("finish = \"solid\"", Finish::Solid),
        ("finish = \"velvet\"", Finish::Glass),
        ("finish = 3", Finish::Glass),
        ("finish = [\"solid\"]", Finish::Glass),
    ] {
        let text = format!("{said}\ntheme = \"dark\"\n");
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
            let chosen = coats.selected.over(panel);
            for (inks, ground) in [
                (said.on_panel, panel),
                (said.on_card, card),
                (said.on_lit, chosen),
            ] {
                for ink in [inks.body, inks.muted] {
                    let reads = contrast(ink, ground);
                    assert!(reads >= READABLE, "{ink:06X} over {ground:06X}: {reads:.2}");
                }
            }
        }
    }
}

#[test]
fn a_dark_theme_is_seen_in_its_own_color_over_the_gray_of_the_material() {
    const SEEN_ON_WINDOWS: u32 = 0x363C41;
    let color = |rgb: u32| {
        let [red, green, blue] = [rgb >> 16 & 0xFF, rgb >> 8 & 0xFF, rgb & 0xFF];
        let (most, least) = (red.max(green).max(blue), red.min(green).min(blue));
        (red, green, blue, f64::from(most - least) / f64::from(most))
    };
    for (tone, violet) in [(Tone::Violet, true), (Tone::Slate, false)] {
        let (_, coats) = coated(&worn_in(tone, false, Tokens::default()), Finish::Glass);
        let panel = coats.panel.over(SEEN_ON_WINDOWS);
        for seen in [panel, coats.card.over(panel), coats.sheen.over(panel)] {
            let (red, green, blue, strength) = color(seen);
            assert!(strength >= 0.5, "{tone:?} {seen:06X}: {strength:.2}");
            assert!(blue > red && blue > green, "{tone:?} {seen:06X}");
            assert_eq!(red > green, violet, "{tone:?} {seen:06X}");
        }
    }
}

#[test]
fn a_dark_theme_stays_blue_over_a_warm_page() {
    const ORANGE_THROUGH_THE_MATERIAL: u32 = 0x975C19;
    for tone in [Tone::Violet, Tone::Slate] {
        let worn = worn_in(tone, false, Tokens::default());
        let (_, coats) = coated(&worn, Finish::Glass);
        let [_, red, _, blue] = coats.panel.over(ORANGE_THROUGH_THE_MATERIAL).to_be_bytes();
        assert!(blue >= red + 10, "{tone:?} {red} {blue}");
    }
}

#[test]
fn a_dark_background_of_ones_own_is_seen_as_it_was_chosen() {
    let own = Tokens {
        background: Some(0x2B1F24),
        ..Tokens::default()
    };
    let worn = worn_in(Tone::Slate, false, own);
    let (_, coats) = coated(&worn, Finish::Glass);
    let [dim, bright] = material(worn.panel);
    let seen = coats.panel.over(mix(dim, bright, 0.5));
    for shift in [16, 8, 0] {
        let off = (seen >> shift & 0xFF).abs_diff(worn.panel >> shift & 0xFF);
        assert!(off <= 1, "{seen:06X} for {:06X}", worn.panel);
    }
}

#[test]
fn a_border_of_ones_own_keeps_its_color_in_glass() {
    let own = Tokens {
        border: Some(0xFF8800),
        ..Tokens::default()
    };
    for worn in everyone(own) {
        let (said, _) = coated(&worn, Finish::Glass);
        assert_eq!(said.card_edge, worn.card_edge);
        assert_eq!(said.panel_border, worn.panel_border);
        assert_eq!(said.field_border, worn.field_border);
    }
}
