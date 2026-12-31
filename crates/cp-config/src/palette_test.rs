use super::*;
use crate::look::{Tokens, Tone};

fn own(tokens: Tokens) -> Colors {
    Colors {
        light: tokens,
        dark: tokens,
    }
}

fn suits(worn: u32, chosen: u32, light: bool) -> bool {
    reads_light(worn) == light && (worn == chosen || !fits(chosen, light))
}

fn fits(chosen: u32, light: bool) -> bool {
    let only = Tokens {
        card: Some(chosen),
        ..Tokens::default()
    };
    !tuned(only, light, &ground(Tone::Violet, light)).moved
}

fn hard_to_read(said: &Palette) -> Vec<String> {
    hard_to_read_but(said, &[])
}

fn hard_to_read_but(said: &Palette, chosen: &[u32]) -> Vec<String> {
    let mut low = Vec::new();
    let mut check = |what: &str, ink: u32, back: u32, least: f64| {
        let ratio = contrast(ink, back);
        if ratio < least && !chosen.contains(&ink) {
            low.push(format!("{what} {ink:06X} on {back:06X}: {ratio:.2}"));
        }
    };
    for (what, inks, grounds) in [
        ("panel", said.on_panel, vec![said.panel, said.footer]),
        (
            "card",
            said.on_card,
            vec![said.card, said.tile, said.hover, said.menu],
        ),
        ("lit", said.on_lit, vec![said.selected]),
    ] {
        for back in grounds {
            for ink in [inks.muted, inks.accent, inks.danger] {
                check(what, ink, back, READABLE);
            }
            for hue in inks.hues {
                check(what, hue, back, READABLE);
            }
        }
    }
    check("title", said.on_panel.body, said.panel, READABLE);
    check("lit body", said.on_lit.body, said.selected, READABLE);
    check("on accent", said.on_accent, said.accent, READABLE);
    for (what, back) in [
        ("placeholder", said.card),
        ("placeholder on a tile", said.tile),
        ("placeholder on a sheet", said.menu),
    ] {
        check(what, said.placeholder, back, READABLE);
    }
    check("grip", said.grip, said.panel, SEEN);
    check("accent of a menu", said.menu_accent, said.menu, READABLE);
    low
}

fn some_colours() -> Vec<u32> {
    let mut all = vec![0x1F3A5F, 0xE8ECF5, 0x2B3142, 0xF3EEDF, 0xA21CAF, 0xF0ABFC];
    for level in [0x00, 0x33, 0x66, 0x75, 0x77, 0x80, 0x99, 0xCC, 0xFF] {
        all.push(level << 16 | level << 8 | level);
        all.push(level << 16 | (0xFF - level) << 8 | 0x40);
        all.push(0x20 << 16 | level << 8 | (0xFF - level));
    }
    all
}

#[test]
fn every_standard_text_reads_on_its_surface_with_every_accent() {
    for tone in Tone::ALL {
        for accent in Accent::ALL {
            for light in [true, false] {
                for strong in [true, false] {
                    let said = palette(tone, accent, &Colors::default(), light, strong);
                    let mut low = hard_to_read(&said);
                    for back in [said.card, said.tile, said.hover, said.menu] {
                        if contrast(said.on_card.body, back) < READABLE {
                            low.push(format!("body on {back:06X}"));
                        }
                    }
                    assert!(
                        low.is_empty(),
                        "{tone:?} {accent:?} {light} {strong}: {low:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn colours_of_ones_own_read_with_every_tone_and_accent() {
    for (tone, accent) in Tone::ALL
        .into_iter()
        .flat_map(|tone| Accent::ALL.map(|accent| (tone, accent)))
    {
        for light in [true, false] {
            for one in some_colours() {
                for tokens in [
                    Tokens {
                        background: Some(one),
                        ..Tokens::default()
                    },
                    Tokens {
                        card: Some(one),
                        ..Tokens::default()
                    },
                    Tokens {
                        highlight: Some(one),
                        ..Tokens::default()
                    },
                ] {
                    let said = palette(tone, accent, &own(tokens), light, false);
                    let low = hard_to_read_but(&said, &[one]);
                    assert!(
                        low.is_empty(),
                        "{tone:?} {accent:?} {light} {tokens:?}: {low:?}"
                    );
                }
            }
        }
    }
}

type Worn = [u32; 14];

fn worn_of(said: &Palette) -> Worn {
    [
        said.accent,
        said.panel,
        said.panel_border,
        said.card,
        said.card_edge,
        said.field_border,
        said.on_card.body,
        said.on_card.muted,
        said.selected,
        said.grip,
        said.tile,
        said.hover,
        said.menu,
        said.placeholder,
    ]
}

#[test]
fn each_tone_wears_its_approved_colours_in_the_dark_and_the_light() {
    for (tone, light, approved) in [
        (
            Tone::Violet,
            false,
            [
                0xA5A1FF, 0x181628, 0x2F2B4C, 0x211E37, 0x2F2B4C, 0x3F3A63, 0xE7E5F7, 0x9D99C0,
                0x2A2650, 0x716BA0, 0x181628, 0x262240, 0x1D1A31, 0x9D99C0,
            ],
        ),
        (
            Tone::Slate,
            false,
            [
                0xA5B4FC, 0x131622, 0x2B3047, 0x1B2031, 0x2B3047, 0x3A4058, 0xF1F2F6, 0x9A9DB0,
                0x272C4E, 0x6E7391, 0x191D2C, 0x20263A, 0x1A1E2E, 0x9A9DB0,
            ],
        ),
        (
            Tone::Violet,
            true,
            [
                0x5B4BDB, 0xFFFFFF, 0xDEDEEC, 0xF4F4FC, 0xDEDEEC, 0xCFCFE2, 0x1E1C33, 0x5E5D7A,
                0xE4E4FC, 0x7F7EA3, 0xEAEAF6, 0xECECFA, 0xFFFFFF, 0x5E5D7A,
            ],
        ),
        (
            Tone::Slate,
            true,
            [
                0x4F46E5, 0xEEEFF4, 0xD5D8E5, 0xFFFFFF, 0xD5D8E5, 0xC9CCDB, 0x1B1D27, 0x5C5F6E,
                0xE5EBFF, 0x7C7E98, 0xF1F2F7, 0xF5F6FA, 0xFFFFFF, 0x5C5F6E,
            ],
        ),
    ] {
        let said = palette(tone, Accent::Indigo, &Colors::default(), light, false);
        assert_eq!(worn_of(&said), approved, "{tone:?} light={light}");
    }
}

#[test]
fn the_chosen_accent_wins_over_the_accent_of_the_tone() {
    for tone in Tone::ALL {
        for light in [true, false] {
            for accent in Accent::ALL.into_iter().filter(|one| *one != Accent::Indigo) {
                let said = palette(tone, accent, &Colors::default(), light, false);
                assert_eq!(said.accent, accent.swatch(light).accent, "{tone:?}");
            }
            let mine = own(Tokens {
                accent: Some(0x123456),
                ..Tokens::default()
            });
            assert_eq!(
                palette(tone, Accent::Rose, &mine, light, false).accent,
                0x123456
            );
        }
    }
}

#[test]
fn with_every_colour_chosen_the_tone_changes_nothing() {
    let all = own(Tokens {
        accent: Some(0x0A84FF),
        background: Some(0x101010),
        text: Some(0xF0F0F0),
        card: Some(0x202020),
        border: Some(0x654321),
        highlight: Some(0x303050),
    });
    for accent in Accent::ALL {
        for light in [true, false] {
            assert_eq!(
                palette(Tone::Violet, accent, &all, light, false),
                palette(Tone::Slate, accent, &all, light, false),
                "{accent:?} light={light}"
            );
        }
    }
}

#[test]
fn whatever_one_colour_is_chosen_it_stays_and_the_rest_still_reads() {
    for (tone, light) in Tone::ALL
        .into_iter()
        .flat_map(|tone| [(tone, true), (tone, false)])
    {
        for one in some_colours() {
            let said = |tokens: Tokens| palette(tone, Accent::Indigo, &own(tokens), light, false);
            let background = said(Tokens {
                background: Some(one),
                ..Tokens::default()
            });
            assert!(
                suits(background.panel, one, light),
                "{:06X}",
                background.panel
            );
            let card = said(Tokens {
                card: Some(one),
                ..Tokens::default()
            });
            assert!(suits(card.card, one, light), "{:06X}", card.card);
            let accent = said(Tokens {
                accent: Some(one),
                ..Tokens::default()
            });
            assert_eq!(accent.accent, one);
            let highlight = said(Tokens {
                highlight: Some(one),
                ..Tokens::default()
            });
            assert!(
                suits(highlight.selected, one, light),
                "{:06X}",
                highlight.selected
            );
            for (what, said) in [
                ("background", background),
                ("card", card),
                ("accent", accent),
                ("highlight", highlight),
            ] {
                let low = hard_to_read_but(&said, &[one]);
                assert!(
                    low.is_empty(),
                    "{tone:?} {what} {one:06X} light={light}: {low:?}"
                );
                for ground in [said.card, said.tile, said.hover, said.menu] {
                    let ratio = contrast(said.on_card.body, ground);
                    assert!(
                        ratio >= READABLE,
                        "{tone:?} {what} {one:06X} light={light}: body on {ground:06X} {ratio:.2}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_chosen_text_stays_on_the_card_and_is_adjusted_only_on_the_panel() {
    for tone in Tone::ALL {
        let said = palette(
            tone,
            Accent::Indigo,
            &own(Tokens {
                text: Some(0x303030),
                card: Some(0x383838),
                background: Some(0x101010),
                ..Tokens::default()
            }),
            true,
            false,
        );
        assert_eq!(said.on_card.body, 0x303030);
        assert!(contrast(said.on_panel.body, said.panel) >= READABLE);
        assert!(contrast(said.on_card.muted, said.card) >= READABLE);
    }
}

#[test]
fn every_colour_chosen_at_once_is_kept() {
    for tone in Tone::ALL {
        for one in some_colours() {
            let said = palette(
                tone,
                Accent::Rose,
                &own(Tokens {
                    accent: Some(one),
                    background: Some(0xFFFFFF - one),
                    text: Some(0x123456),
                    card: Some(0xFAF3E0),
                    border: Some(0xC8B68C),
                    highlight: Some(0xFFE08A),
                }),
                true,
                false,
            );
            assert_eq!(
                (said.accent, said.on_card.body, said.card),
                (one, 0x123456, 0xFAF3E0)
            );
            assert!(suits(said.panel, 0xFFFFFF - one, true));
            assert_eq!(
                (said.panel_border, said.card_edge, said.field_border),
                (0xC8B68C, 0xC8B68C, 0xC8B68C)
            );
            assert_eq!((said.lit_edge, said.menu_edge), (0xC8B68C, 0xC8B68C));
            assert_eq!(said.selected, 0xFFE08A);
            assert_eq!(said.on_lit.body, 0x123456);
            if fits(0xFFFFFF - one, true) {
                assert_eq!((said.on_card.accent, said.on_lit.accent), (one, one));
            } else {
                assert!(contrast(said.on_card.accent, said.card) >= READABLE);
                assert!(contrast(said.on_lit.accent, said.selected) >= READABLE);
            }
            let low = hard_to_read_but(&said, &[one]);
            assert!(low.is_empty(), "{tone:?} {one:06X}: {low:?}");
        }
    }
}

#[test]
fn high_contrast_ignores_every_own_colour() {
    let all = own(Tokens {
        accent: Some(0x123456),
        background: Some(0x111111),
        text: Some(0x222222),
        card: Some(0x333333),
        border: Some(0x444444),
        highlight: Some(0x555555),
    });
    for tone in Tone::ALL {
        for light in [true, false] {
            let bare = palette(tone, Accent::Teal, &Colors::default(), light, true);
            assert_eq!(palette(tone, Accent::Teal, &all, light, true), bare);
            assert_eq!(bare.lit_edge, bare.accent);
            assert_ne!(bare.lit_edge, bare.card_edge);
        }
    }
}

#[test]
fn high_contrast_is_the_same_with_both_tones_and_keeps_its_colours() {
    for (light, kept) in [
        (
            true,
            [
                0xEEEFF4, 0xB7BACB, 0xE5E7EE, 0xFFFFFF, 0xC6C9D8, 0xF5F6FA, 0xA7ABBE, 0xF1F2F7,
                0x7C7E98, 0x1B1D25, 0x15171E, 0x464955, 0x5E6170,
            ],
        ),
        (
            false,
            [
                0x131622, 0x3B405A, 0x0D101A, 0x1F2437, 0x3C4161, 0x272C42, 0x484D6D, 0x191D2C,
                0x6E7391, 0xF4F5F7, 0xF4F5F7, 0xBABCC9, 0xAEB0BE,
            ],
        ),
    ] {
        for accent in Accent::ALL {
            let said = palette(Tone::Violet, accent, &Colors::default(), light, true);
            assert_eq!(
                said,
                palette(Tone::Slate, accent, &Colors::default(), light, true)
            );
            assert_eq!(
                [
                    said.panel,
                    said.panel_border,
                    said.footer,
                    said.card,
                    said.card_edge,
                    said.hover,
                    said.field_border,
                    said.tile,
                    said.grip,
                    said.on_panel.body,
                    said.on_card.body,
                    said.on_card.muted,
                    said.placeholder,
                ],
                kept,
                "{accent:?} light={light}"
            );
            let worn = accent.swatch(light);
            assert_eq!(
                (said.accent, said.selected, said.selected_edge),
                (worn.accent, worn.selected, worn.edge)
            );
            assert_eq!(
                (said.lit_edge, said.focused_edge, said.menu, said.menu_edge),
                (worn.accent, worn.accent, said.card, worn.edge)
            );
            assert!(said.outlined);
        }
    }
}

#[test]
fn the_colours_of_the_other_mode_do_not_leak() {
    let dark_only = Colors {
        dark: Tokens {
            accent: Some(0xFF8800),
            card: Some(0x030303),
            ..Tokens::default()
        },
        ..Colors::default()
    };
    for tone in Tone::ALL {
        assert_eq!(
            palette(tone, Accent::Blue, &dark_only, true, false),
            palette(tone, Accent::Blue, &Colors::default(), true, false)
        );
    }
}

#[test]
fn what_is_made_from_the_background_keeps_the_text_and_the_edge_in_sight() {
    for tone in Tone::ALL {
        for light in [true, false] {
            for one in some_colours() {
                let mine = own(Tokens {
                    background: Some(one),
                    text: Some(if light { 0x6E5540 } else { 0x9C8C7C }),
                    border: Some(if light { 0x000000 } else { 0xFFFFFF }),
                    ..Tokens::default()
                });
                let said = palette(tone, Accent::Indigo, &mine, light, false);
                let what = format!("{tone:?} light={light} {one:06X}");
                let text = contrast(said.on_lit.body, said.selected);
                assert!(text >= READABLE, "{what}: text {text:.2}");
                let edge = contrast(said.lit_edge, said.selected);
                assert!(edge >= APART, "{what}: edge {edge:.2}");
            }
        }
    }
}

#[test]
fn a_card_takes_the_hues_of_the_mode_whatever_colour_is_chosen() {
    for tone in Tone::ALL {
        for light in [true, false] {
            for one in some_colours() {
                let mine = own(Tokens {
                    card: Some(one),
                    ..Tokens::default()
                });
                let said = palette(tone, Accent::Indigo, &mine, light, false);
                assert_eq!(said.light_ground, light, "{tone:?} {one:06X}");
                assert_eq!(reads_light(said.on_card.hues[0]), !light);
            }
        }
    }
}

#[test]
fn an_ink_that_already_reads_is_left_alone_and_one_that_cannot_ends_at_a_pole() {
    assert_eq!(legible(0x4F46E5, &[0xFFFFFF], READABLE), 0x4F46E5);
    assert_eq!(legible(0x777777, &[0x777777], 21.0), 0x000000);
    assert!(contrast(legible(0x888888, &[0x202020], READABLE), 0x202020) >= READABLE);
}

#[test]
fn only_a_card_of_ones_own_or_made_from_the_background_counts_as_one() {
    let worn = |tone, tokens, contrast| {
        palette(tone, Accent::Indigo, &own(tokens), false, contrast).own_card
    };
    let card = Tokens {
        card: Some(0x405060),
        ..Tokens::default()
    };
    let around_it = Tokens {
        highlight: Some(0xFFE08A),
        text: Some(0xFFFFFF),
        accent: Some(0xFF8800),
        border: Some(0x888888),
        ..Tokens::default()
    };
    let background = Tokens {
        background: Some(0x101010),
        ..Tokens::default()
    };
    for tone in Tone::ALL {
        assert!(worn(tone, card, false));
        assert!(!worn(tone, card, true));
        assert!(!worn(tone, around_it, false));
        assert!(worn(tone, background, false), "its hue makes the card");
    }
}

#[test]
fn a_chosen_highlight_alone_turns_the_hover_into_a_veil() {
    let worn = |tone, highlight| {
        let colors = own(Tokens {
            highlight,
            ..Tokens::default()
        });
        palette(tone, Accent::Indigo, &colors, false, false).own_ground
    };
    for tone in Tone::ALL {
        assert!(worn(tone, Some(0xFFE08A)));
        assert!(!worn(tone, None));
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Shared {
    tone: Tone,
    accent: Accent,
    mode: String,
    own: Tokens,
    worn: std::collections::BTreeMap<String, String>,
    on_panel: std::collections::BTreeMap<String, String>,
    on_card: std::collections::BTreeMap<String, String>,
    on_lit: std::collections::BTreeMap<String, String>,
}

fn told<const N: usize>(all: [(&str, u32); N]) -> std::collections::BTreeMap<String, String> {
    all.into_iter()
        .map(|(name, rgb)| (name.to_owned(), crate::look::hex(rgb)))
        .collect()
}

fn inks_told(inks: &Inks) -> std::collections::BTreeMap<String, String> {
    told([
        ("text", inks.body),
        ("muted", inks.muted),
        ("accent", inks.accent),
        ("hueText", inks.hues[0]),
        ("hueCode", inks.hues[1]),
    ])
}

#[test]
fn the_colours_shared_with_the_settings_window_are_these() {
    let shared: Vec<Shared> =
        serde_json::from_str(include_str!("../../../fixtures/own-colors.json")).unwrap();
    for tone in Tone::ALL {
        assert!(shared.iter().any(|one| one.tone == tone), "{tone:?}");
    }
    for one in shared {
        let light = one.mode == "light";
        let said = palette(one.tone, one.accent, &own(one.own), light, false);
        let what = format!("{:?} {:?} {} {:?}", one.tone, one.accent, one.mode, one.own);
        let worn = told([
            ("accent", said.accent),
            ("panel", said.panel),
            ("card", said.card),
            ("tile", said.tile),
            ("panelBorder", said.panel_border),
            ("fieldBorder", said.field_border),
            ("placeholder", said.placeholder),
            ("selected", said.selected),
            ("focusedEdge", said.focused_edge),
            ("litEdge", said.lit_edge),
            ("litMark", said.lit_mark),
            ("menu", said.menu),
            ("menuEdge", said.menu_edge),
            ("menuAccent", said.menu_accent),
        ]);
        assert_eq!(worn, one.worn, "{what}");
        let mut on_panel = inks_told(&said.on_panel);
        on_panel.remove("accent");
        assert_eq!(on_panel, one.on_panel, "{what} on the panel");
        assert_eq!(inks_told(&said.on_card), one.on_card, "{what} on a card");
        assert_eq!(inks_told(&said.on_lit), one.on_lit, "{what} on a lit card");
    }
}

#[test]
fn a_card_is_flat_and_the_footer_is_the_panel_unless_an_edge_is_asked_for() {
    for tone in Tone::ALL {
        for accent in Accent::ALL {
            for light in [true, false] {
                let said = palette(tone, accent, &Colors::default(), light, false);
                assert!(!said.outlined);
                assert_eq!(said.footer, said.panel);
                let mine = own(Tokens {
                    background: Some(0x405060),
                    ..Tokens::default()
                });
                let said = palette(tone, accent, &mine, light, false);
                assert_eq!(said.footer, said.panel);
            }
        }
    }
}

#[test]
fn a_card_of_ones_own_is_also_the_sheet_and_its_tiles_are_its_hover() {
    for tone in Tone::ALL {
        for light in [true, false] {
            for one in some_colours() {
                let mine = own(Tokens {
                    card: Some(one),
                    ..Tokens::default()
                });
                let said = palette(tone, Accent::Indigo, &mine, light, false);
                assert_eq!((said.menu, said.tile), (said.card, said.hover));
                assert!(suits(said.card, one, light), "{:06X}", said.card);
            }
        }
    }
}

#[test]
fn no_edge_of_the_dark_is_as_bright_as_the_same_one_in_high_contrast() {
    for tone in Tone::ALL {
        for accent in Accent::ALL {
            let usual = palette(tone, accent, &Colors::default(), false, false);
            let strong = palette(tone, accent, &Colors::default(), false, true);
            let bright = |edge| contrast(edge, usual.panel);
            for (what, one, other) in [
                ("card", usual.card_edge, strong.card_edge),
                ("chosen card", usual.lit_edge, strong.lit_edge),
                ("button", usual.field_border, strong.field_border),
                ("panel", usual.panel_border, strong.panel_border),
                ("sheet", usual.menu_edge, strong.menu_edge),
                ("search", usual.focused_edge, strong.focused_edge),
            ] {
                let (one, other) = (bright(one), bright(other));
                assert!(
                    one < other * 0.95,
                    "{tone:?} {}, {what}: {one:.2} against {other:.2}",
                    accent.key()
                );
            }
        }
    }
}

#[test]
fn the_edge_of_the_search_in_use_is_softer_than_the_accent_and_always_seen() {
    for tone in Tone::ALL {
        for accent in Accent::ALL {
            for light in [true, false] {
                for card in [None, Some(0x405060), Some(0x757575), Some(0x101010)] {
                    let mine = own(Tokens {
                        card,
                        ..Tokens::default()
                    });
                    let said = palette(tone, accent, &mine, light, false);
                    assert!(contrast(said.focused_edge, said.card) >= SEEN);
                }
                let said = palette(tone, accent, &Colors::default(), light, false);
                assert_ne!(said.focused_edge, said.accent);
            }
        }
    }
}

#[test]
fn the_bar_and_the_edge_of_the_chosen_card_are_seen_on_a_card_of_any_colour() {
    for tone in Tone::ALL {
        for accent in Accent::ALL {
            for light in [true, false] {
                let plain = palette(tone, accent, &Colors::default(), light, false);
                assert_eq!(
                    (plain.lit_mark, plain.lit_edge),
                    (plain.accent, plain.selected_edge)
                );
                for card in some_colours()
                    .into_iter()
                    .chain([0x405060, 0xD8F0DC, 0xFFE3D0])
                {
                    let mine = own(Tokens {
                        card: Some(card),
                        ..Tokens::default()
                    });
                    let said = palette(tone, accent, &mine, light, false);
                    let what = format!("{tone:?} {} light={light} {card:06X}", accent.key());
                    let bar = contrast(said.lit_mark, said.selected);
                    assert!(bar >= SEEN, "{what}: bar {bar:.2}");
                    let edge = contrast(said.lit_edge, said.selected);
                    assert!(edge >= 1.4, "{what}: edge {edge:.2}");
                }
            }
        }
    }
}

#[test]
fn one_colour_of_ones_own_never_makes_the_cards_vanish_into_the_panel() {
    for tone in Tone::ALL {
        for light in [true, false] {
            for level in 0..=0xFF_u32 {
                let grey = level * 0x01_0101;
                for mine in [
                    Tokens {
                        card: Some(grey),
                        ..Tokens::default()
                    },
                    Tokens {
                        background: Some(grey),
                        ..Tokens::default()
                    },
                ] {
                    let said = palette(tone, Accent::Indigo, &own(mine), light, false);
                    let ratio = contrast(said.card, said.panel);
                    assert!(
                        ratio >= 1.04,
                        "{tone:?} light={light} {grey:06X}: {ratio:.3}"
                    );
                }
            }
        }
    }
    let white = own(Tokens {
        card: Some(0xFFFFFF),
        ..Tokens::default()
    });
    let said = palette(Tone::Violet, Accent::Indigo, &white, true, false);
    assert_eq!((said.panel, said.card), (0xF4F4FC, 0xFFFFFF));
}

#[test]
fn the_edge_of_a_sheet_stands_apart_from_a_card_of_any_colour() {
    for tone in Tone::ALL {
        for accent in Accent::ALL {
            for light in [true, false] {
                for card in [
                    None,
                    Some(0x405060),
                    Some(0x757575),
                    Some(0xC00000),
                    Some(0x0000FF),
                    Some(0xFFFFFF),
                    Some(0x000000),
                ] {
                    let mine = own(Tokens {
                        card,
                        ..Tokens::default()
                    });
                    let said = palette(tone, accent, &mine, light, false);
                    let ratio = contrast(said.menu_edge, said.menu);
                    assert!(
                        ratio >= APART,
                        "{tone:?} {} light={light} {card:?}: {ratio:.2}",
                        accent.key()
                    );
                }
            }
        }
    }
}

#[test]
fn high_contrast_and_an_edge_of_ones_own_draw_a_whole_outline() {
    let edge = own(Tokens {
        border: Some(0x654321),
        ..Tokens::default()
    });
    for tone in Tone::ALL {
        for light in [true, false] {
            let own = palette(tone, Accent::Indigo, &edge, light, false);
            assert!(own.outlined);
            assert_eq!(
                [
                    own.card_edge,
                    own.lit_edge,
                    own.field_border,
                    own.panel_border,
                    own.menu_edge,
                ],
                [if light { 0xD7BFA9 } else { 0x654321 }; 5]
            );
            let strong = palette(tone, Accent::Indigo, &Colors::default(), light, true);
            assert!(strong.outlined);
        }
    }
}

const FORMER: &str = r#"theme = "system"
shortcut = "Ctrl+Alt+V"
plain-shortcut = "Alt+Shift+V"
forms-shortcut = "Ctrl+Alt+P"
hides-when-left = true
paste-with = "single-click"
opens-at = "newest"
keeps-days = 30
images-quota-mb = 5120
thumb-quality = "medium"
text-size = "normal"
density = "normal"
accent = "indigo"
panel-size = "normal"
high-contrast = false
bubble = true
bubble-color = "panel"
bubble-shape = "pointed"
bubble-size = "medium"
keeps-private-windows = false
keeps-screenshots = false
chips-order = "by-use"
chips = []
hidden-chips = []
own-tags = []
rules = []
tag-rules = []
revised = 2
"#;

fn former(changed: &[(&str, &str)], tables: &str) -> String {
    let mut said = FORMER.to_owned();
    for (key, value) in changed {
        let start = format!("{key} = ");
        let kept: Vec<&str> = said
            .lines()
            .filter(|line| !line.starts_with(&start))
            .collect();
        said = format!("{start}{value}\n{}\n", kept.join("\n"));
    }
    said + tables
}

fn upgraded(said: &str) -> crate::Config {
    let dir = tempfile::tempdir().expect("a folder");
    let path = crate::at(dir.path());
    std::fs::write(&path, said).expect("written as the former version did");
    let read = crate::read(&path).expect("reads");
    assert_eq!(read.tone, Tone::Slate);
    crate::write(&path, &read).expect("written back");
    let written = std::fs::read_to_string(&path).expect("there");
    assert!(written.contains("tone = \"slate\""), "{written}");
    assert_eq!(crate::read(&path).expect("reads again"), read);
    read
}

fn shown(config: &crate::Config, light: bool) -> Palette {
    palette(
        config.tone,
        config.accent,
        &config.colors,
        light,
        config.high_contrast,
    )
}

fn grounds_of(said: &Palette) -> (u32, u32, u32, u32) {
    (said.panel, said.card, said.menu, said.accent)
}

const SLATE_OF_THE_LIGHT: (u32, u32, u32, u32) = (0xEEEFF4, 0xFFFFFF, 0xFFFFFF, 0x4F46E5);
const SLATE_OF_THE_DARK: (u32, u32, u32, u32) = (0x131622, 0x1B2031, 0x1A1E2E, 0xA5B4FC);

#[test]
fn a_file_of_the_former_version_left_as_it_came_is_painted_slate() {
    let config = upgraded(&former(&[], ""));
    assert_eq!(config.accent, Accent::Indigo);
    assert!(config.colors.is_plain());
    assert_eq!(grounds_of(&shown(&config, true)), SLATE_OF_THE_LIGHT);
    assert_eq!(grounds_of(&shown(&config, false)), SLATE_OF_THE_DARK);
}

#[test]
fn another_accent_of_the_former_version_is_kept() {
    for (name, accent, light, dark) in [
        ("blue", Accent::Blue, 0x1D4ED8, 0x93C5FD),
        ("teal", Accent::Teal, 0x0F766E, 0x5EEAD4),
        ("green", Accent::Green, 0x166534, 0x86EFAC),
        ("amber", Accent::Amber, 0x9A4A08, 0xFCD34D),
        ("rose", Accent::Rose, 0xBE123C, 0xFDA4AF),
    ] {
        let config = upgraded(&former(&[("accent", &format!("\"{name}\""))], ""));
        assert_eq!(config.accent, accent);
        assert_eq!(shown(&config, true).accent, light, "{name}");
        assert_eq!(shown(&config, false).accent, dark, "{name}");
    }
}

#[test]
fn some_colours_of_ones_own_from_the_former_version_leave_the_rest_slate_and_legible() {
    for (token, one) in [
        "card",
        "background",
        "accent",
        "border",
        "highlight",
        "text",
    ]
    .into_iter()
    .flat_map(|token| [0x101010, 0x777777, 0xF3EEDF].map(|one| (token, one)))
    {
        let side = |mode: &str| format!("[colors.{mode}]\n{token} = \"#{one:06X}\"\n");
        let config = upgraded(&former(&[], &(side("light") + &side("dark"))));
        for (light, slate) in [(true, SLATE_OF_THE_LIGHT), (false, SLATE_OF_THE_DARK)] {
            let what = format!("{token} {one:06X} light={light}");
            let said = shown(&config, light);
            let (panel, card, menu, accent) = slate;
            let wanted = match token {
                "card" if light && contrast(panel, one) >= TOLD => {
                    (panel, said.card, said.card, accent)
                }
                "card" if light => (0xFFFFFF, said.card, said.card, accent),
                "card" | "background" => (said.panel, said.card, said.card, accent),
                "accent" => (panel, card, menu, one),
                _ => slate,
            };
            assert_eq!(grounds_of(&said), wanted, "{what}");
            if token == "card" {
                assert_eq!(reads_light(said.panel), light, "{what}");
                let apart = contrast(said.panel, said.card);
                assert!(apart >= TOLD, "{what}: {:06X} {apart:.2}", said.panel);
            }
            let stays = match token {
                "border" => said.card_edge,
                "highlight" => said.selected,
                "text" => said.on_card.body,
                "card" => said.card,
                "background" => said.panel,
                _ => one,
            };
            if matches!(token, "card" | "background" | "highlight") {
                assert!(suits(stays, one, light), "{what}: {stays:06X}");
            } else if token == "border" {
                let seen = contrast(stays, said.card);
                assert!(
                    stays == one || seen >= APART,
                    "{what}: {stays:06X} {seen:.2}"
                );
            } else {
                assert_eq!(stays, one, "{what}");
            }
            let low = hard_to_read_but(&said, &[one]);
            assert!(low.is_empty(), "{what}: {low:?}");
            if token != "text" {
                for ground in [said.card, said.tile, said.hover, said.menu] {
                    let ratio = contrast(said.on_card.body, ground);
                    assert!(ratio >= READABLE, "{what}: body on {ground:06X} {ratio:.2}");
                }
            }
        }
    }
}

#[test]
fn every_colour_of_ones_own_from_the_former_version_is_painted_as_chosen() {
    let tables = r##"[colors.light]
accent = "#0A84FF"
background = "#FAF3E0"
text = "#202020"
card = "#FFFDF5"
border = "#C8B68C"
highlight = "#FFE08A"

[colors.dark]
accent = "#FF8800"
background = "#101010"
text = "#F0F0F0"
card = "#202020"
border = "#654321"
highlight = "#303050"
"##;
    let config = upgraded(&former(&[], tables));
    for (light, chosen) in [
        (
            true,
            [0x0A84FF, 0xFAF3E0, 0x202020, 0xFFFDF5, 0xC8B68C, 0xFFE08A],
        ),
        (
            false,
            [0xFF8800, 0x101010, 0xF0F0F0, 0x202020, 0x654321, 0x303050],
        ),
    ] {
        let said = shown(&config, light);
        assert_eq!(
            [
                said.accent,
                said.panel,
                said.on_card.body,
                said.card,
                said.card_edge,
                said.selected,
            ],
            chosen,
            "light={light}"
        );
    }
}

#[test]
fn high_contrast_from_the_former_version_keeps_its_colours() {
    let config = upgraded(&former(&[("high-contrast", "true")], ""));
    assert!(config.high_contrast);
    for (light, kept) in [
        (
            true,
            [
                0x4F46E5, 0xEEEFF4, 0xB7BACB, 0xE5E7EE, 0xFFFFFF, 0xC6C9D8, 0xF5F6FA, 0xA7ABBE,
                0xF1F2F7, 0x7C7E98, 0xE9E9FB, 0xB4B1EC, 0x1B1D25, 0x15171E, 0x464955, 0x5E6170,
            ],
        ),
        (
            false,
            [
                0xA5B4FC, 0x131622, 0x3B405A, 0x0D101A, 0x1F2437, 0x3C4161, 0x272C42, 0x484D6D,
                0x191D2C, 0x6E7391, 0x282C46, 0x4A5085, 0xF4F5F7, 0xF4F5F7, 0xBABCC9, 0xAEB0BE,
            ],
        ),
    ] {
        let said = shown(&config, light);
        assert_eq!(
            [
                said.accent,
                said.panel,
                said.panel_border,
                said.footer,
                said.card,
                said.card_edge,
                said.hover,
                said.field_border,
                said.tile,
                said.grip,
                said.selected,
                said.selected_edge,
                said.on_panel.body,
                said.on_card.body,
                said.on_card.muted,
                said.placeholder,
            ],
            kept,
            "light={light}"
        );
    }
}

#[test]
fn every_choice_of_appearance_made_in_the_former_version_is_kept() {
    let changed = [
        ("accent", "\"rose\""),
        ("high-contrast", "true"),
        ("font", "\"calibri\""),
        ("code-font", "\"cascadia-mono\""),
        ("text-size", "\"large\""),
        ("density", "\"compact\""),
        ("panel-size", "\"tall\""),
        ("bubble", "false"),
        ("bubble-color", "\"mint\""),
        ("bubble-shape", "\"straight\""),
        ("bubble-size", "\"large\""),
    ];
    let tables = "[colors.dark]\ncard = \"#202020\"\n";
    let config = upgraded(&former(&changed, tables));
    assert_eq!(config.accent, Accent::Rose);
    assert!(config.high_contrast);
    assert_eq!(config.font.as_deref(), Some("calibri"));
    assert_eq!(config.code_font.as_deref(), Some("cascadia-mono"));
    assert_eq!(config.text_size, crate::TextSize::Large);
    assert_eq!(config.density, crate::Density::Compact);
    assert_eq!(config.panel_size, crate::PanelSize::Tall);
    assert!(!config.bubble);
    assert_eq!(config.bubble_color, crate::BubbleColor::Mint);
    assert_eq!(config.bubble_shape, crate::BubbleShape::Straight);
    assert_eq!(config.bubble_size, crate::BubbleSize::Large);
    assert_eq!(config.colors.dark.card, Some(0x202020));
    assert!(config.colors.light.is_plain());
}
