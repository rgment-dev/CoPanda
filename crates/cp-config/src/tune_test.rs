use super::*;
use crate::look::{Tone, reads_light};
use crate::palette::ground;

const EXTREMES: [u32; 14] = [
    0x000000, 0xFFFFFF, 0x101010, 0x405060, 0x757575, 0x777777, 0xC00000, 0xFF0000, 0x00FF00,
    0x0000FF, 0xFFFF00, 0xFF8800, 0xA21CAF, 0xFFE3D0,
];

fn usual(light: bool) -> Ground {
    ground(Tone::Violet, light)
}

fn card(one: u32) -> Tokens {
    Tokens {
        card: Some(one),
        ..Tokens::default()
    }
}

fn card_in(one: u32, light: bool) -> u32 {
    tuned(card(one), light, &usual(light))
        .tokens
        .card
        .expect("a card")
}

#[test]
fn these_colours_become_these_in_the_mode_they_do_not_suit() {
    assert_eq!(card_in(0x405060, true), 0xDEE9F5);
    assert_eq!(card_in(0xFFE3D0, false), 0x352112);
    assert_eq!(card_in(0x000000, true), 0xE8E8E8);
    assert_eq!(card_in(0xFFFFFF, false), 0x262626);
}

#[test]
fn a_colour_that_suits_the_mode_is_left_alone() {
    for (one, light) in [
        (0xFFE3D0, true),
        (0xD8F0DC, true),
        (0xFFFFFF, true),
        (0x405060, false),
        (0x202020, false),
        (0x000000, false),
    ] {
        let said = tuned(card(one), light, &usual(light));
        assert_eq!((said.tokens.card, said.moved), (Some(one), false));
    }
    assert!(!tuned(Tokens::default(), true, &usual(true)).moved);
}

#[test]
fn every_ground_ends_on_the_side_of_its_mode_and_keeps_its_hue() {
    for light in [true, false] {
        for one in EXTREMES {
            let said = tuned(
                Tokens {
                    background: Some(one),
                    card: Some(one),
                    highlight: Some(one),
                    ..Tokens::default()
                },
                light,
                &usual(light),
            )
            .tokens;
            let was = lab(one);
            for ground in [said.background, said.card, said.highlight] {
                let ground = ground.expect("it was chosen");
                assert_eq!(reads_light(ground), light, "{one:06X} {ground:06X}");
                let is = lab(ground);
                let (had, has) = (was.a.hypot(was.b), is.a.hypot(is.b));
                if had > 0.02 && has > 0.02 {
                    let same = (was.a * is.a + was.b * is.b) / (had * has);
                    assert!(same > 0.94, "{one:06X} {ground:06X}: {same:.3}");
                } else {
                    assert!(had > 0.02 || has < 0.01, "{one:06X} {ground:06X}: {has:.3}");
                }
            }
        }
    }
}

#[test]
fn a_ground_that_moves_is_told_from_the_one_beside_it() {
    for light in [true, false] {
        for one in EXTREMES {
            for other in EXTREMES {
                let own = Tokens {
                    background: Some(one),
                    card: Some(other),
                    ..Tokens::default()
                };
                let said = tuned(own, light, &usual(light));
                let (panel, card) = (said.tokens.background, said.tokens.card);
                let ratio = contrast(panel.expect("a panel"), card.expect("a card"));
                assert!(
                    !said.moved || ratio >= TOLD,
                    "{one:06X} {other:06X} light={light}: {ratio:.3}"
                );
            }
        }
    }
}

#[test]
fn a_text_goes_along_only_when_a_ground_moves_and_leaves_it_behind() {
    let with = |text, card| Tokens {
        text: Some(text),
        card: Some(card),
        ..Tokens::default()
    };
    let text_in = |own, light| tuned(own, light, &usual(light)).tokens.text;
    assert_eq!(text_in(with(0xEEEEEE, 0x405060), true), Some(0x2E2E2E));
    assert_eq!(text_in(with(0x202020, 0x405060), true), Some(0x202020));
    assert_eq!(text_in(with(0xEEEEEE, 0xFFE3D0), true), Some(0xEEEEEE));
    assert_eq!(text_in(with(0x202020, 0xFFE3D0), false), Some(0xE4E4E4));
    assert_eq!(text_in(with(0xFFFFFF, 0xFFE3D0), false), Some(0xFFFFFF));
}

#[test]
fn the_accent_is_never_moved() {
    for light in [true, false] {
        let own = Tokens {
            accent: Some(0x123456),
            card: Some(if light { 0x101010 } else { 0xFFFFFF }),
            ..Tokens::default()
        };
        let said = tuned(own, light, &usual(light));
        assert!(said.moved);
        assert_eq!(said.tokens.accent, own.accent);
    }
}

#[test]
fn an_edge_too_strong_for_the_mode_is_softened_and_stays_in_sight() {
    let edge = |border, card, light| {
        let own = Tokens {
            border: Some(border),
            card,
            ..Tokens::default()
        };
        let said = tuned(own, light, &usual(light));
        assert!(!said.moved, "an edge moves no ground");
        said.tokens.border.expect("an edge")
    };
    assert_eq!(edge(0x000000, None, true), 0xC4C4C4);
    assert_eq!(edge(0xFFFFFF, None, false), 0x424242);
    assert_eq!(edge(0xC8B68C, None, true), 0xC8B68C);
    assert_eq!(edge(0x654321, None, false), 0x654321);
    for (light, cards) in [
        (true, [0xFFFFFF, 0xFFE3D0, 0xD8F0DC, 0xC8C8C8]),
        (false, [0x000000, 0x202020, 0x405060, 0x4A4A4A]),
    ] {
        for card in cards {
            for one in EXTREMES {
                let said = edge(one, Some(card), light);
                assert!(
                    said == one || contrast(said, card) >= EDGED,
                    "{one:06X} on {card:06X}: {said:06X}"
                );
            }
        }
    }
}

#[test]
fn a_background_alone_gives_its_hue_to_the_card_and_the_chosen_one() {
    for tone in Tone::ALL {
        for light in [true, false] {
            let usual = ground(tone, light);
            for one in EXTREMES {
                let own = Tokens {
                    background: Some(one),
                    ..Tokens::default()
                };
                let said = tuned(own, light, &usual).tokens;
                let [panel, card, lit] =
                    [said.background, said.card, said.highlight].map(|one| one.expect("a ground"));
                let what = format!("{tone:?} light={light} {one:06X}");
                assert!(
                    contrast(panel, card) >= contrast(usual.background, usual.card),
                    "{what}: {panel:06X} {card:06X}"
                );
                assert!(
                    contrast(card, lit) >= contrast(usual.card, usual.selected),
                    "{what}: {card:06X} {lit:06X}"
                );
                for ground in [card, lit] {
                    assert_eq!(reads_light(ground), light, "{what}: {ground:06X}");
                    let (was, is) = (lab(panel), lab(ground));
                    let (had, has) = (was.a.hypot(was.b), is.a.hypot(is.b));
                    let same = (was.a * is.a + was.b * is.b) / (had * has).max(1e-9);
                    assert!(had < 0.01 || same > 0.9, "{what}: {ground:06X} {same:.3}");
                }
            }
        }
    }
}

#[test]
fn what_is_left_empty_stays_empty_without_a_ground_of_ones_own() {
    for light in [true, false] {
        for own in [
            Tokens::default(),
            Tokens {
                accent: Some(0x0F766E),
                ..Tokens::default()
            },
        ] {
            assert_eq!(tuned(own, light, &usual(light)).tokens, own);
        }
    }
    let with_accent = Tokens {
        accent: Some(0x0F766E),
        background: Some(0xFFE3D0),
        ..Tokens::default()
    };
    let said = tuned(with_accent, true, &usual(true)).tokens;
    assert!(said.card.is_some());
    assert_eq!(said.highlight, None, "the accent chosen tints it");
}

#[test]
fn a_card_alone_gives_its_hue_to_the_chosen_one() {
    let lit = |one, light| tuned(card(one), light, &usual(light)).tokens.highlight;
    assert_eq!(lit(0xFFE3D0, true), Some(0xF3D1BA));
    assert_eq!(lit(0xFFE3D0, false), Some(0x57371E));
    assert_eq!(lit(0x405060, true), Some(0xC9D9EB));
    assert_eq!(lit(0x405060, false), Some(0x4E6780));
}

#[test]
fn in_the_dark_a_card_alone_gives_a_muted_hue_to_the_panel() {
    let panel = |one, light| tuned(card(one), light, &usual(light)).tokens.background;
    assert_eq!(panel(0xFFE3D0, false), Some(0x21150D));
    assert_eq!(panel(0xD8F0DC, false), Some(0x111B13));
    assert_eq!(panel(0x405060, false), Some(0x111921));
    assert_eq!(panel(0xFFE3D0, true), None);
    let both = Tokens {
        background: Some(0x101018),
        ..card(0xFFE3D0)
    };
    let said = tuned(both, false, &usual(false)).tokens;
    assert_eq!(said.background, Some(0x101018), "what is chosen wins");
}

#[test]
fn what_is_made_from_a_card_alone_is_told_from_the_rest() {
    for tone in Tone::ALL {
        for light in [true, false] {
            let usual = ground(tone, light);
            for one in EXTREMES {
                let said = tuned(card(one), light, &usual);
                let card = said.tokens.card.expect("a card");
                let lit = said.tokens.highlight.expect("a chosen one");
                let panel = said.tokens.background.unwrap_or(usual.background);
                let what = format!("{tone:?} light={light} {one:06X}");
                assert_eq!(said.moved, card != one, "{what}");
                assert_eq!(reads_light(panel), light, "{what}");
                assert!(
                    contrast(lit, panel) >= TOLD,
                    "{what}: {lit:06X} {panel:06X}"
                );
                assert!(contrast(lit, card) >= TOLD, "{what}: {lit:06X} {card:06X}");
                if !light {
                    let apart = contrast(usual.background, usual.card);
                    assert!(contrast(panel, card) >= apart, "{what}: {panel:06X}");
                }
            }
        }
    }
}
