use crate::look::{Tokens, contrast};
use crate::palette::Ground;

pub(crate) const TOLD: f64 = 1.06;
const EDGED: f64 = 1.2;
const RICHER: f64 = 1.5;
const MUTED: f64 = 0.6;
const FADES: u32 = 20;
const SLACK: f64 = 0.001;

#[derive(Clone, Copy)]
struct Place {
    levels: [f64; 2],
    chroma: f64,
}

struct Mode {
    fits: fn(f64) -> bool,
    softer: f64,
    panel: Place,
    card: Place,
    lit: Place,
    edge_fits: fn(f64) -> bool,
    edge: Place,
    ink_fits: fn(f64) -> bool,
    ink: Place,
}

const LIGHT: Mode = Mode {
    fits: |level| level >= 0.8,
    softer: 0.6,
    panel: Place {
        levels: [0.975, 0.91],
        chroma: 0.02,
    },
    card: Place {
        levels: [0.93, 0.985],
        chroma: 0.035,
    },
    lit: Place {
        levels: [0.89, 0.95],
        chroma: 0.05,
    },
    edge_fits: |level| level >= 0.7,
    edge: Place {
        levels: [0.82, 0.72],
        chroma: 0.06,
    },
    ink_fits: |level| level <= 0.45,
    ink: Place {
        levels: [0.3, 0.3],
        chroma: 0.08,
    },
};

const DARK: Mode = Mode {
    fits: |level| level <= 0.45,
    softer: 1.0,
    panel: Place {
        levels: [0.21, 0.28],
        chroma: 0.035,
    },
    card: Place {
        levels: [0.27, 0.33],
        chroma: 0.045,
    },
    lit: Place {
        levels: [0.34, 0.27],
        chroma: 0.07,
    },
    edge_fits: |level| level <= 0.5,
    edge: Place {
        levels: [0.38, 0.54],
        chroma: 0.06,
    },
    ink_fits: |level| level >= 0.75,
    ink: Place {
        levels: [0.92, 0.92],
        chroma: 0.06,
    },
};

#[derive(Clone, Copy)]
struct Lab {
    level: f64,
    a: f64,
    b: f64,
}

fn linear(value: u32) -> f64 {
    let one = f64::from(value & 0xFF) / 255.0;
    if one <= 0.040_45 {
        one / 12.92
    } else {
        ((one + 0.055) / 1.055).powf(2.4)
    }
}

fn byte(linear: f64) -> u32 {
    let one = linear.clamp(0.0, 1.0);
    let said = if one <= 0.003_130_8 {
        12.92 * one
    } else {
        1.055 * one.powf(1.0 / 2.4) - 0.055
    };
    (255.0 * said).round() as u32
}

// Oklab, https://bottosson.github.io/posts/oklab/
fn lab(rgb: u32) -> Lab {
    let (r, g, b) = (linear(rgb >> 16), linear(rgb >> 8), linear(rgb));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    Lab {
        level: 0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        a: 1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        b: 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    }
}

fn channels(Lab { level, a, b }: Lab) -> [f64; 3] {
    let cube = |one: f64| one * one * one;
    let l = cube(level + 0.396_337_777_4 * a + 0.215_803_757_3 * b);
    let m = cube(level - 0.105_561_345_8 * a - 0.063_854_172_8 * b);
    let s = cube(level - 0.089_484_177_5 * a - 1.291_485_548_0 * b);
    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s,
    ]
}

fn rgb(lab: Lab) -> u32 {
    let [red, green, blue] = channels(lab).map(byte);
    red << 16 | green << 8 | blue
}

// Cutting a channel that does not fit turns the hue, so the colour fades until all of them do
fn faded(Lab { level, a, b }: Lab) -> u32 {
    let at = |step: u32| {
        let keeps = 1.0 - f64::from(step) / f64::from(FADES);
        Lab {
            level,
            a: a * keeps,
            b: b * keeps,
        }
    };
    let fits = |one: &Lab| {
        channels(*one)
            .iter()
            .all(|channel| (-SLACK..=1.0 + SLACK).contains(channel))
    };
    rgb((0..FADES).map(at).find(fits).unwrap_or_else(|| at(FADES)))
}

fn moved(color: u32, level: f64, chroma: f64, softer: f64) -> u32 {
    let Lab { a, b, .. } = lab(color);
    let had = (a * a + b * b).sqrt();
    let keeps = if had * softer > chroma {
        chroma / had
    } else {
        softer
    };
    rgb(Lab {
        level,
        a: a * keeps,
        b: b * keeps,
    })
}

impl Mode {
    fn takes(&self, color: u32) -> bool {
        (self.fits)(lab(color).level)
    }

    fn placed(&self, color: u32, place: Place, beside: Option<u32>) -> u32 {
        if self.takes(color) {
            return color;
        }
        self.moved_to(color, place, beside, TOLD)
    }

    fn edged(&self, color: u32, card: u32) -> u32 {
        if (self.edge_fits)(lab(color).level) {
            return color;
        }
        self.moved_to(color, self.edge, Some(card), EDGED)
    }

    fn moved_to(&self, color: u32, place: Place, beside: Option<u32>, apart: f64) -> u32 {
        let [usual, other] = place
            .levels
            .map(|level| moved(color, level, place.chroma, self.softer));
        match beside {
            Some(beside) if contrast(usual, beside) < apart => other,
            _ => usual,
        }
    }
}

fn as_far_as(from: u32, [one, other]: [u32; 2], richer: f64, chroma: f64) -> u32 {
    let Lab { level, a, b } = lab(from);
    let had = (a * a + b * b).sqrt();
    let most = chroma.max(had * richer.min(1.0));
    let keeps = if had * richer > most {
        most / had
    } else {
        richer
    };
    let apart = contrast(one, other);
    let up = lab(other).level > lab(one).level;
    for up in [up, !up] {
        for step in 1..=100 {
            let by = f64::from(step) * 0.01;
            let level = if up { level + by } else { level - by };
            if !(0.0..=1.0).contains(&level) {
                break;
            }
            let said = faded(Lab {
                level,
                a: a * keeps,
                b: b * keeps,
            });
            if contrast(said, from) >= apart {
                return said;
            }
        }
    }
    from
}

fn behind(card: u32, [usual_card, usual_panel]: [u32; 2], chroma: f64) -> u32 {
    let panel = moved(card, lab(usual_panel).level, chroma, MUTED);
    if contrast(panel, card) >= contrast(usual_card, usual_panel) {
        panel
    } else {
        as_far_as(card, [usual_card, usual_panel], MUTED, chroma)
    }
}

fn ahead(card: u32, panel: u32, usual: [u32; 2], chroma: f64) -> u32 {
    let lit = as_far_as(card, usual, RICHER, chroma);
    if contrast(lit, panel) < TOLD {
        as_far_as(panel, usual, RICHER, chroma)
    } else {
        lit
    }
}

pub(crate) struct Tuned {
    pub tokens: Tokens,
    pub moved: bool,
}

pub(crate) fn tuned(own: Tokens, light: bool, usual: &Ground) -> Tuned {
    let mode = if light { &LIGHT } else { &DARK };
    let fixed = own.card.filter(|card| mode.takes(*card));
    let background = own
        .background
        .map(|one| mode.placed(one, mode.panel, fixed));
    let card = match (own.card, background) {
        (Some(one), _) => Some(mode.placed(one, mode.card, background)),
        (None, Some(panel)) => Some(as_far_as(
            panel,
            [usual.background, usual.card],
            1.0,
            mode.card.chroma,
        )),
        (None, None) => None,
    };
    let background = match (background, card) {
        (None, Some(card)) if !light => Some(behind(
            card,
            [usual.card, usual.background],
            mode.panel.chroma,
        )),
        _ => background,
    };
    let beside = card.unwrap_or(usual.card);
    let highlight = match own.highlight {
        Some(one) => Some(mode.placed(one, mode.lit, Some(beside))),
        None if own.accent.is_none() => card.map(|card| {
            ahead(
                card,
                background.unwrap_or(usual.background),
                [usual.card, usual.selected],
                mode.lit.chroma,
            )
        }),
        None => None,
    };
    let moved = own.background.is_some_and(|one| background != Some(one))
        || own.card.is_some_and(|one| card != Some(one))
        || own.highlight.is_some_and(|one| highlight != Some(one));
    let text = own.text.map(|one| {
        if moved && !(mode.ink_fits)(lab(one).level) {
            self::moved(one, mode.ink.levels[0], mode.ink.chroma, 1.0)
        } else {
            one
        }
    });
    Tuned {
        tokens: Tokens {
            background,
            card,
            highlight,
            text,
            border: own.border.map(|one| mode.edged(one, beside)),
            ..own
        },
        moved,
    }
}

#[cfg(test)]
#[path = "tune_test.rs"]
mod tests;
