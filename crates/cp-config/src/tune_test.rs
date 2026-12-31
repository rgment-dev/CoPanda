use super::*;
use crate::look::reads_light;

const EXTREMES: [u32; 14] = [
    0x000000, 0xFFFFFF, 0x101010, 0x405060, 0x757575, 0x777777, 0xC00000, 0xFF0000, 0x00FF00,
    0x0000FF, 0xFFFF00, 0xFF8800, 0xA21CAF, 0xFFE3D0,
];
const WHITE: u32 = 0xFFFFFF;

fn card(one: u32) -> Tokens {
    Tokens {
        card: Some(one),
        ..Tokens::default()
    }
}

fn card_in(one: u32, light: bool) -> u32 {
    tuned(card(one), light, WHITE).tokens.card.expect("a card")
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
        let said = tuned(card(one), light, WHITE);
        assert_eq!((said.tokens, said.moved), (card(one), false), "{one:06X}");
    }
    assert!(!tuned(Tokens::default(), true, WHITE).moved);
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
                WHITE,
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
                let said = tuned(own, light, WHITE);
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
    let text_in = |own, light| tuned(own, light, WHITE).tokens.text;
    assert_eq!(text_in(with(0xEEEEEE, 0x405060), true), Some(0x2E2E2E));
    assert_eq!(text_in(with(0x202020, 0x405060), true), Some(0x202020));
    assert_eq!(text_in(with(0xEEEEEE, 0xFFE3D0), true), Some(0xEEEEEE));
    assert_eq!(text_in(with(0x202020, 0xFFE3D0), false), Some(0xE4E4E4));
    assert_eq!(text_in(with(0xFFFFFF, 0xFFE3D0), false), Some(0xFFFFFF));
}

#[test]
fn the_accent_and_the_edge_are_never_moved() {
    for light in [true, false] {
        let own = Tokens {
            accent: Some(0x123456),
            border: Some(0xFAFAFA),
            card: Some(if light { 0x101010 } else { 0xFFFFFF }),
            ..Tokens::default()
        };
        let said = tuned(own, light, WHITE);
        assert!(said.moved);
        assert_eq!(
            (said.tokens.accent, said.tokens.border),
            (own.accent, own.border)
        );
    }
}
