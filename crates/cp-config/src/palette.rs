use crate::look::{Accent, Colors, READABLE, Surface, Tone, contrast, mix, reads_light, surface};
use crate::tune::{TOLD, Tuned, tuned};

pub const HUES: usize = 14;
const SEEN: f64 = 3.0;
const APART: f64 = 1.2;
const STEP: f32 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inks {
    pub body: u32,
    pub muted: u32,
    pub accent: u32,
    pub danger: u32,
    pub hues: [u32; HUES],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub accent: u32,
    pub on_accent: u32,
    pub panel: u32,
    pub panel_border: u32,
    pub footer: u32,
    pub card: u32,
    pub card_edge: u32,
    pub hover: u32,
    pub field_border: u32,
    pub tile: u32,
    pub grip: u32,
    pub selected: u32,
    pub selected_edge: u32,
    pub lit_edge: u32,
    pub lit_mark: u32,
    pub menu: u32,
    pub menu_edge: u32,
    pub menu_accent: u32,
    pub outlined: bool,
    pub focused_edge: u32,
    pub placeholder: u32,
    pub on_panel: Inks,
    pub on_card: Inks,
    pub on_lit: Inks,
    pub light_ground: bool,
    pub own_ground: bool,
    pub own_card: bool,
    pub steep: Option<Steep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Steep {
    pub panel: u32,
    pub veil: u32,
}

#[derive(Clone, Copy)]
enum Ink {
    Kept(u32),
    Lifted(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ground {
    pub background: u32,
    pub text: u32,
    pub card: u32,
    pub border: u32,
    pub accent: u32,
    pub selected: u32,
    pub hover: u32,
    pub field_border: u32,
    pub tile: u32,
    pub menu: u32,
    pub grip: u32,
    pub muted: u32,
    pub steep: Option<Steep>,
}

pub const VIOLET_LIGHT: Ground = Ground {
    background: 0xF3F1FA,
    text: 0x1E1C33,
    card: 0xFFFFFF,
    border: 0xDDDAEA,
    accent: 0x5B45D6,
    selected: 0xEFECFB,
    hover: 0xF8F9FC,
    field_border: 0xCFCFE2,
    tile: 0xF3F2FB,
    menu: 0xFFFFFF,
    grip: 0x7F7EA3,
    muted: 0x5E5D7A,
    steep: None,
};

pub const VIOLET_DARK: Ground = Ground {
    background: 0x181528,
    text: 0xECE9F9,
    card: 0x201C35,
    border: 0x343047,
    accent: 0xB3A8FF,
    selected: 0x393457,
    hover: 0x272240,
    field_border: 0x3F3A63,
    tile: 0x181528,
    menu: 0x211D36,
    grip: 0x716BA0,
    muted: 0xAAA5C8,
    steep: Some(Steep {
        panel: 0x1F183E,
        veil: 0x9682FF,
    }),
};

pub const SLATE_LIGHT: Ground = Ground {
    background: 0xF1F2F6,
    text: 0x1A1C25,
    card: 0xFFFFFF,
    border: 0xDADCE5,
    accent: 0x4350D8,
    selected: 0xECEEFB,
    hover: 0xF8F9FC,
    field_border: 0xC9CCDB,
    tile: 0xF1F2F7,
    menu: 0xFFFFFF,
    grip: 0x7C7E98,
    muted: 0x565B6B,
    steep: None,
};

pub const SLATE_DARK: Ground = Ground {
    background: 0x14161E,
    text: 0xECEEF5,
    card: 0x1C1F29,
    border: 0x30333C,
    accent: 0xA3B2FF,
    selected: 0x33384D,
    hover: 0x222632,
    field_border: 0x3D4150,
    tile: 0x181B24,
    menu: 0x1D202B,
    grip: 0x6F7386,
    muted: 0xA3A8B8,
    steep: Some(Steep {
        panel: 0x151C2E,
        veil: 0x82A0EB,
    }),
};

#[must_use]
pub fn ground(tone: Tone, light: bool) -> Ground {
    match (tone, light) {
        (Tone::Violet, true) => VIOLET_LIGHT,
        (Tone::Violet, false) => VIOLET_DARK,
        (Tone::Slate, true) => SLATE_LIGHT,
        (Tone::Slate, false) => SLATE_DARK,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tint {
    pub accent: u32,
    pub selected: u32,
}

#[must_use]
pub fn tint(tone: Tone, accent: Accent, light: bool) -> Tint {
    let ground = ground(tone, light);
    if accent == Accent::Indigo {
        return Tint {
            accent: ground.accent,
            selected: ground.selected,
        };
    }
    let swatch = accent.swatch(light);
    Tint {
        accent: swatch.accent,
        selected: if light {
            swatch.lit
        } else {
            mix(swatch.lit, ground.card, 0.65)
        },
    }
}

struct Strong {
    border: u32,
    card_edge: u32,
    field_border: u32,
    text: u32,
    title: u32,
    muted: u32,
    placeholder: u32,
    footer: u32,
    hover: u32,
    tile: u32,
    grip: u32,
}

const LIGHT: Strong = Strong {
    border: 0xB7BACB,
    card_edge: 0xC6C9D8,
    field_border: 0xA7ABBE,
    text: 0x15171E,
    title: 0x1B1D25,
    muted: 0x464955,
    placeholder: 0x5E6170,
    footer: 0xE5E7EE,
    hover: 0xF5F6FA,
    tile: 0xF1F2F7,
    grip: 0x7C7E98,
};

const DARK: Strong = Strong {
    border: 0x3B405A,
    card_edge: 0x3C4161,
    field_border: 0x484D6D,
    text: 0xF4F5F7,
    title: 0xF4F5F7,
    muted: 0xBABCC9,
    placeholder: 0xAEB0BE,
    footer: 0x0D101A,
    hover: 0x272C42,
    tile: 0x191D2C,
    grip: 0x6E7391,
};

const LIGHT_DANGER: u32 = 0xC0392B;
const DARK_DANGER: u32 = 0xF28B82;

const LIGHT_HUES: [u32; HUES] = [
    0x4F46E5, 0x0369A1, 0x7C3AED, 0x1D4ED8, 0xB91C1C, 0x92570A, 0xA21CAF, 0x475569, 0xB83D0B,
    0x137238, 0x525252, 0xA64D0A, 0xBE185D, 0x0E7490,
];

const DARK_HUES: [u32; HUES] = [
    0xA5B4FC, 0x7DD3FC, 0xC4B5FD, 0x93C5FD, 0xFCA5A5, 0xFCD34D, 0xF0ABFC, 0x94A3B8, 0xFDBA74,
    0x86EFAC, 0xA3A3A3, 0xFBBF24, 0xF9A8D4, 0x67E8F9,
];

fn pole(grounds: &[u32]) -> u32 {
    let least = |ink: u32| {
        grounds
            .iter()
            .map(|ground| contrast(ink, *ground))
            .fold(f64::INFINITY, f64::min)
    };
    if least(0x000000) > least(0xFFFFFF) {
        0x000000
    } else {
        0xFFFFFF
    }
}

#[must_use]
pub fn legible(ink: u32, grounds: &[u32], least: f64) -> u32 {
    let reads = |ink: u32| grounds.iter().all(|ground| contrast(ink, *ground) >= least);
    let pole = pole(grounds);
    let (mut weight, mut said) = (1.0, ink);
    while !reads(said) && weight > 0.0 {
        weight -= STEP;
        said = mix(ink, pole, weight);
    }
    said
}

fn told_from(chosen: Option<u32>, factory: [u32; 3]) -> u32 {
    chosen
        .and_then(|one| {
            factory
                .into_iter()
                .find(|other| contrast(one, *other) >= TOLD)
        })
        .unwrap_or(factory[0])
}

fn beside(ground: u32, ink: u32, weight: f32) -> u32 {
    let near = mix(ground, ink, weight);
    let pole = pole(&[ground]);
    if contrast(pole, near) >= READABLE {
        near
    } else {
        mix(ground, 0xFFFFFF - pole, weight)
    }
}

fn inks(body: u32, muted: u32, accent: Ink, grounds: &[u32]) -> Inks {
    let light = reads_light(grounds[0]);
    let read = |ink: u32| legible(ink, grounds, READABLE);
    let (danger, hues) = if light {
        (LIGHT_DANGER, LIGHT_HUES)
    } else {
        (DARK_DANGER, DARK_HUES)
    };
    Inks {
        body,
        muted: read(muted),
        accent: match accent {
            Ink::Kept(one) => one,
            Ink::Lifted(one) => read(one),
        },
        danger: read(danger),
        hues: hues.map(read),
    }
}

fn strong(accent: Accent, light: bool) -> Palette {
    let base = if light { LIGHT } else { DARK };
    let Surface { background, card } = surface(light);
    let worn = accent.swatch(light);
    let on = |body: u32, grounds: &[u32]| inks(body, base.muted, Ink::Lifted(worn.accent), grounds);
    Palette {
        accent: worn.accent,
        on_accent: legible(background, &[worn.accent], READABLE),
        panel: background,
        panel_border: base.border,
        footer: base.footer,
        card,
        card_edge: base.card_edge,
        hover: base.hover,
        field_border: base.field_border,
        tile: base.tile,
        grip: base.grip,
        selected: worn.selected,
        selected_edge: worn.edge,
        lit_edge: worn.accent,
        lit_mark: worn.accent,
        menu: card,
        menu_edge: worn.edge,
        menu_accent: legible(worn.accent, &[card], READABLE),
        outlined: true,
        focused_edge: worn.accent,
        placeholder: base.placeholder,
        on_panel: on(base.title, &[background, base.footer]),
        on_card: on(base.text, &[card, base.tile, base.hover]),
        on_lit: on(base.text, &[worn.selected]),
        light_ground: light,
        own_ground: false,
        own_card: false,
        steep: None,
    }
}

#[must_use]
pub fn palette(
    tone: Tone,
    accent: Accent,
    colors: &Colors,
    light: bool,
    contrast: bool,
) -> Palette {
    if contrast {
        return strong(accent, light);
    }
    let base = ground(tone, light);
    let chosen = *colors.of(light);
    let Tuned { tokens: own, moved } = tuned(chosen, light, &base);
    let kept_text = own.text.filter(|_| !moved);
    let preset = tint(tone, accent, light);
    let plain = accent == Accent::Indigo && own.accent.is_none();
    let accent = own.accent.unwrap_or(preset.accent);
    let panel = own
        .background
        .unwrap_or_else(|| told_from(own.card, [base.background, base.card, base.tile]));
    let own_ink = own.text.is_some() || own.card.is_some();
    let card = own.card.unwrap_or(base.card);
    let body =
        kept_text.unwrap_or_else(|| legible(own.text.unwrap_or(base.text), &[card], READABLE));
    let light_ground = reads_light(card);

    let (hover, tile, menu) = if own.card.is_some() {
        let near = beside(card, body, 0.93);
        (near, near, card)
    } else {
        (base.hover, base.tile, base.menu)
    };
    let on_card = [card, tile, hover, menu];
    let body = kept_text.unwrap_or_else(|| legible(body, &on_card, READABLE));
    let selected = own.highlight.unwrap_or_else(|| {
        if own.card.is_none() && own.accent.is_none() {
            preset.selected
        } else {
            mix(accent, card, if light_ground { 0.12 } else { 0.16 })
        }
    });
    let on_lit = [selected];

    let title = legible(own.text.unwrap_or(base.text), &[panel], READABLE);
    let panel_border = own.border.unwrap_or_else(|| {
        if own.background.is_some() {
            mix(panel, title, 0.8)
        } else {
            base.border
        }
    });
    let panel_muted = if own.text.is_some() || own.background.is_some() {
        mix(title, panel, 0.75)
    } else {
        base.muted
    };
    let muted = if own_ink {
        mix(body, card, 0.75)
    } else {
        base.muted
    };
    let field_border = own.border.unwrap_or_else(|| {
        if own.card.is_some() || own.background.is_some() {
            mix(card, body, 0.78)
        } else {
            base.field_border
        }
    });
    let card_edge = own.border.unwrap_or_else(|| {
        if own.card.is_some() {
            mix(card, body, 0.88)
        } else {
            base.border
        }
    });
    let grip = if plain && panel == base.background {
        base.grip
    } else {
        legible(mix(accent, panel, 0.5), &[panel], SEEN)
    };
    let selected_edge = mix(accent, selected, 0.45);
    let menu_accent = legible(accent, &[menu], READABLE);
    let card_accent = own
        .accent
        .filter(|_| !moved)
        .map_or(Ink::Lifted(accent), Ink::Kept);
    let (lit_body, lit_accent) = if chosen.highlight.is_some() {
        (
            kept_text.unwrap_or_else(|| legible(body, &on_lit, READABLE)),
            card_accent,
        )
    } else {
        (legible(body, &on_lit, READABLE), Ink::Lifted(accent))
    };
    Palette {
        accent,
        on_accent: legible(panel, &[accent], READABLE),
        panel,
        panel_border,
        footer: panel,
        card,
        card_edge,
        hover,
        field_border,
        tile,
        grip,
        selected,
        selected_edge,
        lit_edge: match own.border {
            Some(edge) if own.border != chosen.border => legible(edge, &on_lit, APART),
            Some(edge) => edge,
            None => mix(legible(accent, &on_lit, READABLE), selected, 0.45),
        },
        lit_mark: legible(accent, &on_lit, SEEN),
        menu,
        menu_edge: own
            .border
            .unwrap_or_else(|| legible(mix(menu_accent, menu, 0.22), &[menu], APART)),
        menu_accent,
        outlined: own.border.is_some(),
        focused_edge: legible(mix(accent, card, 0.5), &[card], SEEN),
        placeholder: legible(muted, &[card, tile, menu], READABLE),
        on_panel: inks(title, panel_muted, Ink::Lifted(accent), &[panel]),
        on_card: inks(body, muted, card_accent, &on_card),
        on_lit: inks(lit_body, muted, lit_accent, &on_lit),
        light_ground,
        own_ground: own.background.is_some() || own.card.is_some() || own.highlight.is_some(),
        own_card: own.card.is_some(),
        steep: base
            .steep
            .filter(|_| own.background.is_none() && own.card.is_none()),
    }
}

#[cfg(test)]
#[path = "palette_test.rs"]
mod tests;
