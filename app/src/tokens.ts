import { type Accents, type Choices, type Kept, type Paint, TONES } from "./core";
import { TOLD, type Tuned, tuned } from "./tune";

export const TOKENS = ["accent", "background", "text", "card", "border", "highlight"] as const;

export type Token = (typeof TOKENS)[number];

export type Tokens = Partial<Record<Token, string>>;

export type Colors = { light?: Tokens; dark?: Tokens };

export type Mode = "light" | "dark";

export const MODES: Mode[] = ["light", "dark"];

export const READABLE = 4.5;
const SEEN = 3;
const APART = 1.2;

type Inks = { text: string; muted: string; hueText: string; hueCode: string };

export type Painted = Inks & {
  accent: string;
  background: string;
  card: string;
  tile: string;
  border: string;
  fieldBorder: string;
  placeholder: string;
  highlight: string;
  cardAccent: string;
  focusedEdge: string;
  litEdge: string;
  litMark: string;
  menu: string;
  menuEdge: string;
  menuAccent: string;
  rim: string | null;
  panel: Inks;
  lit: Inks & { accent: string };
};

const HUES = {
  light: { text: "#4F46E5", code: "#0369A1" },
  dark: { text: "#A5B4FC", code: "#7DD3FC" },
};

export function readsLight(color: string): boolean {
  return contrast(color, BLACK) >= contrast(color, WHITE);
}

const BLACK = "#000000";
const WHITE = "#FFFFFF";

type Shade = keyof Accents;

type Plain = Record<
  | "accent"
  | "selected"
  | "background"
  | "text"
  | "card"
  | "border"
  | "hover"
  | "fieldBorder"
  | "tile"
  | "menu"
  | "muted"
  | "placeholder",
  string
>;

const PLAIN: Record<Shade, Record<Mode, Plain>> = {
  violet: {
    light: {
      accent: "#5B4BDB",
      selected: "#E4E4FC",
      background: "#FFFFFF",
      text: "#1E1C33",
      card: "#F4F4FC",
      border: "#DEDEEC",
      hover: "#ECECFA",
      fieldBorder: "#CFCFE2",
      tile: "#EAEAF6",
      menu: "#FFFFFF",
      muted: "#5E5D7A",
      placeholder: "#5E5D7A",
    },
    dark: {
      accent: "#A5A1FF",
      selected: "#2A2650",
      background: "#181628",
      text: "#E7E5F7",
      card: "#211E37",
      border: "#2F2B4C",
      hover: "#262240",
      fieldBorder: "#3F3A63",
      tile: "#181628",
      menu: "#1D1A31",
      muted: "#9D99C0",
      placeholder: "#9D99C0",
    },
  },
  slate: {
    light: {
      accent: "#4F46E5",
      selected: "#E5EBFF",
      background: "#EEEFF4",
      text: "#1B1D27",
      card: "#FFFFFF",
      border: "#D5D8E5",
      hover: "#F5F6FA",
      fieldBorder: "#C9CCDB",
      tile: "#F1F2F7",
      menu: "#FFFFFF",
      muted: "#5C5F6E",
      placeholder: "#5C5F6E",
    },
    dark: {
      accent: "#A5B4FC",
      selected: "#272C4E",
      background: "#131622",
      text: "#F1F2F6",
      card: "#1B2031",
      border: "#2B3047",
      hover: "#20263A",
      fieldBorder: "#3A4058",
      tile: "#191D2C",
      menu: "#1A1E2E",
      muted: "#9A9DB0",
      placeholder: "#9A9DB0",
    },
  },
  strong: {
    light: {
      accent: "#4F46E5",
      selected: "#E9E9FB",
      background: "#EEEFF4",
      text: "#15171E",
      card: "#FFFFFF",
      border: "#B7BACB",
      hover: "#F5F6FA",
      fieldBorder: "#A7ABBE",
      tile: "#F1F2F7",
      menu: "#FFFFFF",
      muted: "#464955",
      placeholder: "#5E6170",
    },
    dark: {
      accent: "#A5B4FC",
      selected: "#282C46",
      background: "#131622",
      text: "#F4F5F7",
      card: "#1F2437",
      border: "#3B405A",
      hover: "#272C42",
      fieldBorder: "#484D6D",
      tile: "#191D2C",
      menu: "#1F2437",
      muted: "#BABCC9",
      placeholder: "#AEB0BE",
    },
  },
};

const STRONG_RIM: Record<Mode, string> = { light: "#C6C9D8", dark: "#3C4161" };

export function rgbOf(said: string | undefined | null): number | null {
  const digits = said?.trim().replace(/^#/, "") ?? "";
  if (!said?.trim().startsWith("#") || !/^[0-9a-f]+$/i.test(digits)) return null;
  if (digits.length === 6) return Number.parseInt(digits, 16);
  if (digits.length === 3) {
    return Number.parseInt([...digits].map((one) => one + one).join(""), 16);
  }
  return null;
}

export function hexOf(rgb: number): string {
  return `#${(rgb & 0xffffff).toString(16).toUpperCase().padStart(6, "0")}`;
}

// The panel mixes in f32, and one bit of difference moves a colour
export function mix(one: string, other: string, weight: number): string {
  const [a, b] = [rgbOf(one) ?? 0, rgbOf(other) ?? 0];
  const near = Math.fround(weight);
  const far = Math.fround(1 - near);
  const at = (shift: number) => {
    const sum =
      Math.fround(((a >> shift) & 0xff) * near) + Math.fround(((b >> shift) & 0xff) * far);
    return Math.round(Math.fround(sum)) << shift;
  };
  return hexOf(at(16) | at(8) | at(0));
}

function channel(value: number): number {
  const one = (value & 0xff) / 255;
  return one <= 0.03928 ? one / 12.92 : ((one + 0.055) / 1.055) ** 2.4;
}

function luminance(rgb: number): number {
  return 0.2126 * channel(rgb >> 16) + 0.7152 * channel(rgb >> 8) + 0.0722 * channel(rgb);
}

export function contrast(one: string, other: string): number {
  const [a, b] = [luminance(rgbOf(one) ?? 0), luminance(rgbOf(other) ?? 0)];
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

function pole(grounds: string[]): string {
  const least = (ink: string) => Math.min(...grounds.map((ground) => contrast(ink, ground)));
  return least(BLACK) > least(WHITE) ? BLACK : WHITE;
}

const STEP = Math.fround(0.05);

export function legible(ink: string, grounds: string[], least = READABLE): string {
  const reads = (one: string) => grounds.every((ground) => contrast(one, ground) >= least);
  const end = pole(grounds);
  let weight = 1;
  let said = ink;
  while (!reads(said) && weight > 0) {
    weight = Math.fround(weight - STEP);
    said = mix(ink, end, Math.max(weight, 0));
  }
  return said;
}

function toldFrom(chosen: string | undefined, factory: string[]): string {
  const told = chosen && factory.find((one) => contrast(chosen, one) >= TOLD);
  return told || factory[0];
}

function beside(ground: string, ink: string, weight: number): string {
  const near = mix(ground, ink, weight);
  const end = pole([ground]);
  if (contrast(end, near) >= READABLE) return near;
  return mix(ground, end === BLACK ? WHITE : BLACK, weight);
}

function inksOn(grounds: string[], text: string, muted: string): Inks {
  const hues = HUES[readsLight(grounds[0]) ? "light" : "dark"];
  return {
    text,
    muted: legible(muted, grounds),
    hueText: legible(hues.text, grounds),
    hueCode: legible(hues.code, grounds),
  };
}

export function ownOf(kept: Kept, mode: Mode): Tokens {
  const said = kept.colors?.[mode] ?? {};
  const own: Tokens = {};
  for (const token of TOKENS) {
    const rgb = rgbOf(said[token]);
    if (rgb !== null) own[token] = hexOf(rgb);
  }
  return own;
}

export function tunedOf(kept: Kept, mode: Mode): Tuned {
  return tuned(ownOf(kept, mode), mode, PLAIN[kept.tone ?? TONES[0]][mode]);
}

export function owns(kept: Kept): boolean {
  return MODES.some((mode) => Object.keys(ownOf(kept, mode)).length > 0);
}

function shadeOf(kept: Kept): Shade {
  return kept["high-contrast"] ? "strong" : (kept.tone ?? TONES[0]);
}

export function accentsOf(kept: Kept, choices: Choices | null): Paint[] {
  return choices?.accents[shadeOf(kept)] ?? [];
}

export function plainOf(kept: Kept, choices: Choices | null, mode: Mode): Record<Token, string> {
  const plain = PLAIN[shadeOf(kept)][mode];
  const accents = accentsOf(kept, choices);
  const paint = accents.find((one) => one.id === (kept.accent ?? "indigo")) ?? accents[0];
  const [accent, highlight] =
    mode === "light" ? [paint?.light, paint?.lightSelected] : [paint?.dark, paint?.darkSelected];
  return {
    accent: accent ?? plain.accent,
    highlight: highlight ?? plain.selected,
    background: plain.background,
    text: plain.text,
    card: plain.card,
    border: plain.border,
  };
}

// Same steps and proportions as `palette` in crates/cp-config/src/palette.rs
export function wornOf(kept: Kept, choices: Choices | null, mode: Mode): Painted {
  const plain = plainOf(kept, choices, mode);
  const base = PLAIN[shadeOf(kept)][mode];
  const strong = kept["high-contrast"] ?? false;
  const none: Tuned = { own: {}, moved: false, edged: false };
  const { own, moved, edged } = strong ? none : tunedOf(kept, mode);
  const choseHighlight = ownOf(kept, mode).highlight !== undefined;
  const keptText = moved ? undefined : own.text;
  const keptAccent = moved ? undefined : own.accent;
  const accent = own.accent ?? plain.accent;
  const background =
    own.background ?? toldFrom(own.card, [plain.background, plain.card, base.tile]);
  const card = own.card ?? plain.card;
  const onCard = keptText ?? legible(own.text ?? plain.text, [card]);

  const near = own.card && beside(card, onCard, 0.93);
  const tile = near ?? base.tile;
  const menu = own.card ?? base.menu;
  const grounds = [card, tile, near ?? base.hover, menu];
  const text = keptText ?? legible(onCard, grounds);
  const tinted = own.card || own.accent;
  const highlight =
    own.highlight ?? (tinted ? mix(accent, card, readsLight(card) ? 0.12 : 0.16) : plain.highlight);

  const title = legible(own.text ?? plain.text, [background]);
  const border = own.background ? mix(background, title, 0.8) : plain.border;
  const fieldBorder = own.card || own.background ? mix(card, text, 0.78) : base.fieldBorder;
  const panelMuted = own.text || own.background ? mix(title, background, 0.75) : base.muted;

  const softer = own.text || own.card;
  const muted = softer ? mix(text, card, 0.75) : base.muted;
  const placeholder = softer ? muted : base.placeholder;

  const menuAccent = legible(accent, [menu]);
  const keepsText = choseHighlight && keptText;
  const keepsAccent = choseHighlight && keptAccent;
  return {
    ...inksOn(grounds, text, muted),
    accent,
    background,
    card,
    tile,
    border: own.border ?? border,
    fieldBorder: own.border ?? fieldBorder,
    placeholder: legible(placeholder, [card, tile, menu]),
    highlight,
    cardAccent: keptAccent ?? legible(accent, grounds),
    focusedEdge: strong ? accent : legible(mix(accent, card, 0.5), [card], SEEN),
    litEdge:
      (edged && own.border ? legible(own.border, [highlight], APART) : own.border) ??
      (strong ? accent : mix(legible(accent, [highlight]), highlight, 0.45)),
    litMark: strong ? accent : legible(accent, [highlight], SEEN),
    menu,
    menuEdge: own.border ?? (strong ? accent : legible(mix(menuAccent, menu, 0.22), [menu], APART)),
    menuAccent,
    rim: own.border ?? (strong ? STRONG_RIM[mode] : null),
    panel: inksOn([background], title, panelMuted),
    lit: {
      ...inksOn([highlight], keepsText || legible(text, [highlight]), muted),
      accent: keepsAccent || legible(accent, [highlight]),
    },
  };
}

export type Unreadable = {
  mode: Mode;
  ink: "text" | "accent";
  on: "card" | "highlight";
  ratio: number;
};

export function unreadable(kept: Kept, choices: Choices | null): Unreadable[] {
  if (kept["high-contrast"]) return [];
  return MODES.flatMap((mode) => {
    if (Object.keys(ownOf(kept, mode)).length === 0) return [];
    const worn = wornOf(kept, choices, mode);
    const pairs: [Unreadable["ink"], Unreadable["on"], string][] = [
      ["text", "card", worn.text],
      ["text", "highlight", worn.lit.text],
      ["accent", "card", worn.cardAccent],
      ["accent", "highlight", worn.lit.accent],
    ];
    return pairs
      .map(([ink, on, said]) => ({ mode, ink, on, ratio: contrast(said, worn[on]) }))
      .filter((one) => one.ratio < READABLE);
  });
}

export function withToken(kept: Kept, mode: Mode, token: Token, said: string | null): Colors {
  const own = { ...ownOf(kept, mode) };
  const rgb = rgbOf(said);
  if (rgb === null) {
    delete own[token];
  } else {
    own[token] = hexOf(rgb);
  }
  return { light: ownOf(kept, "light"), dark: ownOf(kept, "dark"), [mode]: own };
}

export function withoutAccent(kept: Kept): Colors {
  const { accent: _light, ...light } = ownOf(kept, "light");
  const { accent: _dark, ...dark } = ownOf(kept, "dark");
  return { light, dark };
}
