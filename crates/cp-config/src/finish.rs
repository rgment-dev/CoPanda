use crate::look::{READABLE, contrast, mix, reads_light};
use crate::palette::{Inks, Palette, Steep, legible};
use serde::{Deserialize, Serialize};

const PANEL_DARK: f32 = 0.80;
const PANEL_LIGHT: f32 = 0.80;
const PANEL_STEEP: f32 = 0.86;
const FOOTER: f32 = 0.20;
const CARD_DARK: f32 = 0.055;
const CARD_LIGHT: f32 = 0.58;
const HOVER_DARK: f32 = 0.10;
const HOVER_LIGHT: f32 = 0.80;
const CARD_STEEP: f32 = 0.10;
const HOVER_STEEP: f32 = 0.17;
const EDGE_STEEP: f32 = 0.16;
const FIELD_EDGE_STEEP: f32 = 0.24;
const SHEEN: f32 = 0.07;
const CHOSEN_DARK: f32 = 0.20;
const CHOSEN_LIGHT: f32 = 0.13;
const CHOSEN_VEIL: f32 = 0.72;
const OWN_CARD: f32 = 0.70;
const MENU: f32 = 0.97;
const MUTED_DARK: u32 = 0xBCC0CE;
const MUTED_LIGHT: u32 = 0x474C5B;

const MATERIAL_DARK: [u32; 2] = [0x1C1C1C, 0x4A4A4A];
const MATERIAL_LIGHT: [u32; 2] = [0xC8C8C8, 0xFFFFFF];

const PAGES: [u32; 2] = [0x000000, 0xFFFFFF];
const VEIL: u32 = 0xFFFFFF;
const STEPS: u8 = 20;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Finish {
    #[default]
    Glass,
    Solid,
}

impl Finish {
    #[must_use]
    pub const fn worn(self, system_can: bool, contrast: bool) -> Self {
        match self {
            Self::Glass if system_can && !contrast => Self::Glass,
            _ => Self::Solid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coat {
    pub rgb: u32,
    pub alpha: f32,
}

impl Coat {
    const fn solid(rgb: u32) -> Self {
        Self { rgb, alpha: 1.0 }
    }

    #[must_use]
    pub fn argb(self) -> u32 {
        ((self.alpha * 255.0).round() as u32) << 24 | self.rgb
    }

    #[must_use]
    pub fn over(self, ground: u32) -> u32 {
        mix(self.rgb, ground, self.alpha)
    }

    fn upon(self, under: Self) -> Self {
        let alpha = self.alpha + under.alpha * (1.0 - self.alpha);
        Self {
            rgb: mix(self.rgb, under.rgb, self.alpha / alpha),
            alpha,
        }
    }

    fn denser(self, by: f32) -> Self {
        Self {
            alpha: self.alpha + (1.0 - self.alpha) * by,
            ..self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coats {
    pub panel: Coat,
    pub footer: Coat,
    pub card: Coat,
    pub hover: Coat,
    pub selected: Coat,
    pub selected_solid: u32,
    pub field: Coat,
    pub menu: Coat,
    pub sheen: Coat,
}

impl Coats {
    #[must_use]
    pub const fn solid(worn: &Palette) -> Self {
        Self {
            panel: Coat::solid(worn.panel),
            footer: Coat::solid(worn.footer),
            card: Coat::solid(worn.card),
            hover: Coat::solid(worn.hover),
            selected: Coat::solid(worn.selected),
            selected_solid: worn.selected,
            field: Coat::solid(worn.card),
            menu: Coat::solid(worn.menu),
            sheen: Coat {
                rgb: VEIL,
                alpha: 0.0,
            },
        }
    }

    fn glass(worn: &Palette, denser: f32) -> Self {
        let coat = |rgb, alpha| Coat { rgb, alpha };
        let panel = if reads_light(worn.panel) {
            PANEL_LIGHT
        } else if worn.steep.is_some() {
            PANEL_STEEP
        } else {
            PANEL_DARK
        };
        let apart = worn.own_card || reads_light(worn.panel) != worn.light_ground;
        let (card, hover) = if apart {
            (
                coat(worn.card, OWN_CARD).denser(denser),
                coat(worn.hover, OWN_CARD).denser(denser),
            )
        } else if worn.light_ground {
            (
                coat(worn.card, CARD_LIGHT).denser(denser),
                coat(worn.hover, HOVER_LIGHT).denser(denser),
            )
        } else if let Some(Steep { veil, .. }) = worn.steep {
            (coat(veil, CARD_STEEP), coat(veil, HOVER_STEEP))
        } else {
            (coat(VEIL, CARD_DARK), coat(VEIL, HOVER_DARK))
        };
        let panel = seen_through(worn.panel, coat(worn.panel, panel).denser(denser).alpha);
        let selected = if worn.own_ground {
            Coat::solid(worn.selected)
        } else if worn.light_ground {
            Coat {
                rgb: worn.accent,
                alpha: CHOSEN_LIGHT,
            }
            .upon(coat(VEIL, CHOSEN_VEIL))
            .denser(denser)
        } else {
            coat(worn.accent, CHOSEN_DARK)
        };
        let [dim, bright] = material(worn.panel);
        Self {
            panel,
            footer: coat(worn.footer, FOOTER),
            card,
            hover,
            selected,
            selected_solid: selected.over(panel.over(mix(dim, bright, 0.5))),
            field: card,
            menu: coat(worn.menu, MENU),
            sheen: coat(worn.steep.map_or(VEIL, |steep| steep.veil), SHEEN),
        }
    }

    fn under_panel_inks(&self, worn: &Palette) -> Vec<u32> {
        material(worn.panel)
            .map(|end| self.panel.over(end))
            .into_iter()
            .flat_map(|panel| [panel, self.footer.over(panel)])
            .collect()
    }

    fn under_card_inks(&self, worn: &Palette) -> Vec<u32> {
        material(worn.panel)
            .map(|end| self.panel.over(end))
            .into_iter()
            .flat_map(|panel| [self.card, self.hover, self.field].map(|coat| coat.over(panel)))
            .chain(self.under_menu_inks())
            .chain([worn.tile])
            .collect()
    }

    fn under_chosen_inks(&self, worn: &Palette) -> Vec<u32> {
        material(worn.panel)
            .map(|end| self.panel.over(end))
            .into_iter()
            .chain(self.under_menu_inks())
            .map(|ground| self.selected.over(ground))
            .collect()
    }

    fn chosen_over_a_page(&self) -> [u32; 2] {
        PAGES.map(|page| self.selected.over(self.panel.over(page)))
    }

    fn under_menu_inks(&self) -> [u32; 2] {
        PAGES.map(|under| self.menu.over(under))
    }
}

#[must_use]
pub fn material(panel: u32) -> [u32; 2] {
    if reads_light(panel) {
        MATERIAL_LIGHT
    } else {
        MATERIAL_DARK
    }
}

// the material is gray of its own: what it adds is taken off, so the panel is seen in the color asked for
fn seen_through(asked: u32, alpha: f32) -> Coat {
    let [dim, bright] = material(asked);
    let gray = (mix(dim, bright, 0.5) & 0xFF) as f32;
    let less = |shift: u32| {
        let seen = (asked >> shift & 0xFF) as f32;
        let laid = (seen - (1.0 - alpha) * gray) / alpha;
        (laid.round().clamp(0.0, 255.0) as u32) << shift
    };
    let laid = less(16) | less(8) | less(0);
    let kept = reads_light(asked) || reads_light(laid);
    Coat {
        rgb: if kept { asked } else { laid },
        alpha,
    }
}

fn steeped(worn: &Palette) -> Palette {
    let Some(Steep { panel, veil }) = worn.steep else {
        return *worn;
    };
    let lit = |weight| mix(veil, panel, weight);
    let edge = |chosen, weight| if worn.outlined { chosen } else { lit(weight) };
    Palette {
        panel,
        footer: panel,
        tile: panel,
        card: lit(CARD_STEEP),
        menu: lit(CARD_STEEP),
        hover: lit(HOVER_STEEP),
        card_edge: edge(worn.card_edge, EDGE_STEEP),
        panel_border: edge(worn.panel_border, EDGE_STEEP),
        field_border: edge(worn.field_border, FIELD_EDGE_STEEP),
        ..*worn
    }
}

#[must_use]
pub fn coated(worn: &Palette, finish: Finish) -> (Palette, Coats) {
    if finish == Finish::Solid {
        return (*worn, Coats::solid(worn));
    }
    let steep = steeped(worn);
    (0..STEPS)
        .find_map(|step| {
            let coats = Coats::glass(&steep, f32::from(step) / f32::from(STEPS));
            Some((relit(worn, &steep, &coats)?, coats))
        })
        .unwrap_or_else(|| (*worn, Coats::solid(worn)))
}

fn relit(worn: &Palette, steep: &Palette, coats: &Coats) -> Option<Palette> {
    let on_panel = coats.under_panel_inks(steep);
    let on_card = coats.under_card_inks(steep);
    let on_chosen = coats.under_chosen_inks(steep);
    let was_card = [worn.card, worn.tile, worn.hover, worn.menu];
    let mut card_inks = inks(&worn.on_card, &was_card, &on_card)?;
    if !worn.own_ground {
        card_inks = inks(&card_inks, &was_card, &on_chosen)?;
    }
    let mut on_lit = inks(&worn.on_lit, &[worn.selected], &on_chosen)?;
    for ink in [&mut on_lit.body, &mut on_lit.muted] {
        *ink = lifted(*ink, &on_chosen, &coats.chosen_over_a_page())?;
    }
    Some(Palette {
        on_panel: inks(&worn.on_panel, &[worn.panel, worn.footer], &on_panel)?,
        on_card: card_inks,
        on_lit,
        placeholder: lifted(worn.placeholder, &was_card, &on_card)?,
        menu_accent: lifted(worn.menu_accent, &[worn.menu], &coats.under_menu_inks())?,
        grip: lifted(worn.grip, &[worn.panel], &on_panel)?,
        ..*steep
    })
}

fn inks(kept: &Inks, was: &[u32], grounds: &[u32]) -> Option<Inks> {
    let read = |ink: u32| lifted(ink, was, grounds);
    let mut hues = kept.hues;
    for hue in &mut hues {
        *hue = read(*hue)?;
    }
    Some(Inks {
        body: read(kept.body)?,
        muted: marked(read(kept.muted)?, kept.body, grounds),
        accent: read(kept.accent)?,
        danger: read(kept.danger)?,
        hues,
    })
}

fn marked(muted: u32, body: u32, grounds: &[u32]) -> u32 {
    let mark = if reads_light(grounds[0]) {
        MUTED_LIGHT
    } else {
        MUTED_DARK
    };
    let least = weakest(mark, grounds).min(weakest(body, grounds));
    legible(muted, grounds, least)
}

fn lifted(ink: u32, was: &[u32], grounds: &[u32]) -> Option<u32> {
    let least = weakest(ink, was).min(READABLE);
    let said = legible(ink, grounds, least);
    (weakest(said, grounds) >= least).then_some(said)
}

fn weakest(ink: u32, grounds: &[u32]) -> f64 {
    grounds
        .iter()
        .map(|ground| contrast(ink, *ground))
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
#[path = "finish_test.rs"]
mod tests;
