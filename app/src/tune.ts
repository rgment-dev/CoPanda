import { contrast, hexOf, type Mode, rgbOf, type Tokens } from "./tokens";

export const TOLD = 1.06;
const EDGED = 1.2;
const RICHER = 1.5;
const MUTED = 0.6;
const FADES = 20;
const SLACK = 0.001;

type Place = { levels: [number, number]; chroma: number };

type Range = {
  fits: (level: number) => boolean;
  softer: number;
  panel: Place;
  card: Place;
  lit: Place;
  edgeFits: (level: number) => boolean;
  edge: Place;
  inkFits: (level: number) => boolean;
  ink: Place;
};

// Same levels and steps as crates/cp-config/src/tune.rs
const RANGES: Record<Mode, Range> = {
  light: {
    fits: (level) => level >= 0.8,
    softer: 0.6,
    panel: { levels: [0.975, 0.91], chroma: 0.02 },
    card: { levels: [0.93, 0.985], chroma: 0.035 },
    lit: { levels: [0.89, 0.95], chroma: 0.05 },
    edgeFits: (level) => level >= 0.7,
    edge: { levels: [0.82, 0.72], chroma: 0.06 },
    inkFits: (level) => level <= 0.45,
    ink: { levels: [0.3, 0.3], chroma: 0.08 },
  },
  dark: {
    fits: (level) => level <= 0.45,
    softer: 1,
    panel: { levels: [0.21, 0.28], chroma: 0.035 },
    card: { levels: [0.27, 0.33], chroma: 0.045 },
    lit: { levels: [0.34, 0.27], chroma: 0.07 },
    edgeFits: (level) => level <= 0.5,
    edge: { levels: [0.38, 0.54], chroma: 0.06 },
    inkFits: (level) => level >= 0.75,
    ink: { levels: [0.92, 0.92], chroma: 0.06 },
  },
};

type Lab = { level: number; a: number; b: number };

function linear(value: number): number {
  const one = (value & 0xff) / 255;
  return one <= 0.04045 ? one / 12.92 : ((one + 0.055) / 1.055) ** 2.4;
}

function byte(value: number): number {
  const one = Math.min(1, Math.max(0, value));
  return Math.round(255 * (one <= 0.0031308 ? 12.92 * one : 1.055 * one ** (1 / 2.4) - 0.055));
}

function lab(color: string): Lab {
  const rgb = rgbOf(color) ?? 0;
  const [r, g, b] = [linear(rgb >> 16), linear(rgb >> 8), linear(rgb)];
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return {
    level: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    a: 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    b: 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  };
}

function channelsOf({ level, a, b }: Lab): number[] {
  const l = (level + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (level - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (level - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
}

function hexOfLab(one: Lab): string {
  const [red, green, blue] = channelsOf(one).map(byte);
  return hexOf((red << 16) | (green << 8) | blue);
}

function faded({ level, a, b }: Lab): string {
  const fits = (one: Lab) =>
    channelsOf(one).every((channel) => channel >= -SLACK && channel <= 1 + SLACK);
  let said = { level, a, b };
  for (let step = 1; step <= FADES && !fits(said); step += 1) {
    const keeps = 1 - step / FADES;
    said = { level, a: a * keeps, b: b * keeps };
  }
  return hexOfLab(said);
}

function movedTo(color: string, level: number, chroma: number, softer: number): string {
  const { a, b } = lab(color);
  const had = Math.sqrt(a * a + b * b);
  const keeps = had * softer > chroma ? chroma / had : softer;
  return hexOfLab({ level, a: a * keeps, b: b * keeps });
}

function nearest(
  range: Range,
  color: string,
  place: Place,
  beside: string | undefined,
  apart: number,
): string {
  const [usual, other] = place.levels.map((level) =>
    movedTo(color, level, place.chroma, range.softer),
  );
  return beside && contrast(usual, beside) < apart ? other : usual;
}

function placed(range: Range, color: string, place: Place, beside: string | undefined): string {
  return range.fits(lab(color).level) ? color : nearest(range, color, place, beside, TOLD);
}

function asFarAs(
  from: string,
  [one, other]: [string, string],
  richer: number,
  chroma: number,
): string {
  const { level, a, b } = lab(from);
  const had = Math.sqrt(a * a + b * b);
  const most = Math.max(chroma, had * Math.min(richer, 1));
  const keeps = had * richer > most ? most / had : richer;
  const apart = contrast(one, other);
  const up = lab(other).level > lab(one).level;
  for (const way of [up, !up]) {
    for (let step = 1; step <= 100; step += 1) {
      const at = way ? level + step * 0.01 : level - step * 0.01;
      if (at < 0 || at > 1) break;
      const said = faded({ level: at, a: a * keeps, b: b * keeps });
      if (contrast(said, from) >= apart) return said;
    }
  }
  return from;
}

function behind(card: string, [usualCard, usualPanel]: [string, string], chroma: number): string {
  const panel = movedTo(card, lab(usualPanel).level, chroma, MUTED);
  const apart = contrast(usualCard, usualPanel);
  if (contrast(panel, card) >= apart) return panel;
  return asFarAs(card, [usualCard, usualPanel], MUTED, chroma);
}

function ahead(card: string, panel: string, usual: [string, string], chroma: number): string {
  const lit = asFarAs(card, usual, RICHER, chroma);
  return contrast(lit, panel) < TOLD ? asFarAs(panel, usual, RICHER, chroma) : lit;
}

export type Tuned = { own: Tokens; moved: boolean; edged: boolean };

export function tuned(
  own: Tokens,
  mode: Mode,
  usual: { background: string; card: string; selected: string },
): Tuned {
  const range = RANGES[mode];
  const said = { ...own };
  const fixed = own.card && range.fits(lab(own.card).level) ? own.card : undefined;
  if (own.background) said.background = placed(range, own.background, range.panel, fixed);
  if (own.card) said.card = placed(range, own.card, range.card, said.background);
  else if (said.background)
    said.card = asFarAs(said.background, [usual.background, usual.card], 1, range.card.chroma);
  if (mode === "dark" && said.card && !own.background)
    said.background = behind(said.card, [usual.card, usual.background], range.panel.chroma);
  const beside = said.card ?? usual.card;
  if (own.highlight) said.highlight = placed(range, own.highlight, range.lit, beside);
  else if (said.card && !own.accent)
    said.highlight = ahead(
      beside,
      said.background ?? usual.background,
      [usual.card, usual.selected],
      range.lit.chroma,
    );
  const moved = (["background", "card", "highlight"] as const).some(
    (token) => own[token] !== undefined && own[token] !== said[token],
  );
  if (own.text && moved && !range.inkFits(lab(own.text).level))
    said.text = movedTo(own.text, range.ink.levels[0], range.ink.chroma, 1);
  if (own.border && !range.edgeFits(lab(own.border).level))
    said.border = nearest(range, own.border, range.edge, beside, EDGED);
  return { own: said, moved, edged: own.border !== said.border };
}
