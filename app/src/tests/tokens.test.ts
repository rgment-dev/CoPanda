import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { type Choices, type Kept, TONES, type Tone } from "../core";
import {
  accentsOf,
  contrast,
  hexOf,
  MODES,
  mix,
  ownOf,
  READABLE,
  readsLight,
  rgbOf,
  tunedOf,
  unreadable,
  withToken,
  wornOf,
} from "../tokens";
import { ACCENTS, fixtureAccents } from "./choices";
import { THEMES, themeOf } from "./sheet";

const KEPT: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
  tone: "violet",
};

const CHOICES = { accents: ACCENTS } as unknown as Choices;

describe("reading and writing a colour", () => {
  it("reads six or three digits in any case and trimmed, and refuses the rest", () => {
    expect(rgbOf("#FF8800")).toBe(0xff8800);
    expect(rgbOf("#ff8800")).toBe(0xff8800);
    expect(rgbOf("#f80")).toBe(0xff8800);
    expect(rgbOf("  #0a84ff ")).toBe(0x0a84ff);
    for (const bad of ["FF8800", "#FF8800FF", "#GG8800", "#12", "#", "", "  ", null, undefined]) {
      expect(rgbOf(bad)).toBeNull();
    }
  });

  it("writes six uppercase digits, padded", () => {
    expect(hexOf(0xff8800)).toBe("#FF8800");
    expect(hexOf(0x00000a)).toBe("#00000A");
    expect(hexOf(0)).toBe("#000000");
  });

  it("mixes at the ends and in the middle, clamped like the panel does", () => {
    expect(mix("#102030", "#A0B0C0", 1)).toBe("#102030");
    expect(mix("#102030", "#A0B0C0", 0)).toBe("#A0B0C0");
    expect(mix("#000000", "#FFFFFF", 0.5)).toBe("#808080");
  });

  it("measures the contrast from one to twenty-one, the same both ways", () => {
    expect(contrast("#000000", "#FFFFFF")).toBeCloseTo(21, 9);
    expect(contrast("#336699", "#336699")).toBeCloseTo(1, 9);
    expect(contrast("#4F46E5", "#F7F8FB")).toBeCloseTo(contrast("#F7F8FB", "#4F46E5"), 12);
  });
});

describe("the colours kept", () => {
  it("keeps only the valid ones of a mode, in uppercase", () => {
    const kept: Kept = {
      ...KEPT,
      colors: {
        light: { accent: "nope", text: "#f80", card: "#102030" },
        dark: { border: "#abc" },
      },
    };
    expect(ownOf(kept, "light")).toEqual({ text: "#FF8800", card: "#102030" });
    expect(ownOf(kept, "dark")).toEqual({ border: "#AABBCC" });
    expect(ownOf({ ...KEPT, colors: null }, "light")).toEqual({});
    expect(ownOf(KEPT, "dark")).toEqual({});
  });

  it.each([
    ["violet", "#181628", "#211E37", "#1E393D"],
    ["slate", "#131622", "#1B2031", "#1C393B"],
  ] as const)(
    "wears the %s preset when nothing is own, with the accent chosen",
    (tone, background, card, highlight) => {
      const worn = wornOf({ ...KEPT, tone, accent: "teal" }, CHOICES, "dark");
      expect(worn.accent).toBe("#5EEAD4");
      expect(worn.highlight).toBe(highlight);
      expect(worn.background).toBe(background);
      expect(worn.card).toBe(card);
    },
  );

  it("wears slate when no theme was ever chosen", () => {
    const unsaid = { ...KEPT, tone: undefined };
    expect(wornOf(unsaid, CHOICES, "light")).toEqual(
      wornOf({ ...KEPT, tone: "slate" }, CHOICES, "light"),
    );
    expect(wornOf(unsaid, CHOICES, "light").accent).toBe("#4F46E5");
  });

  it("offers the accents of the theme, and the strong ones under high contrast", () => {
    expect(accentsOf({ ...KEPT, tone: undefined }, CHOICES)).toEqual(ACCENTS.slate);
    expect(accentsOf({ ...KEPT, tone: "violet" }, CHOICES)).toEqual(ACCENTS.violet);
    for (const tone of ["violet", "slate"] as const) {
      expect(accentsOf({ ...KEPT, tone, "high-contrast": true }, CHOICES)).toEqual(ACCENTS.strong);
    }
    expect(accentsOf(KEPT, null)).toEqual([]);
  });

  it.each([
    ["light", "#4F46E5", "#E9E9FB", "#EEEFF4", "#FFFFFF", "#B7BACB"],
    ["dark", "#A5B4FC", "#282C46", "#131622", "#1F2437", "#3B405A"],
  ] as const)(
    "wears the same strong colours under either theme in %s",
    (mode, accent, highlight, background, card, border) => {
      for (const choices of [CHOICES, null]) {
        const [violet, slate] = (["violet", "slate"] as const).map((tone) =>
          wornOf({ ...KEPT, tone, "high-contrast": true }, choices, mode),
        );
        expect(violet).toEqual(slate);
        expect(violet).toMatchObject({ accent, background, card, border });
        expect(violet.litEdge).toBe(accent);
        expect(violet.focusedEdge).toBe(accent);
      }
      expect(wornOf({ ...KEPT, "high-contrast": true }, CHOICES, mode).highlight).toBe(highlight);
    },
  );

  it("ignores the own colours under high contrast", () => {
    const kept: Kept = {
      ...KEPT,
      "high-contrast": true,
      colors: { dark: { accent: "#FF8800", background: "#000000" } },
    };
    const worn = wornOf(kept, CHOICES, "dark");
    expect(worn.accent).toBe("#A5B4FC");
    expect(worn.background).toBe("#131622");
  });

  it("derives the highlight from an own accent unless an own highlight is chosen", () => {
    const accent: Kept = {
      ...KEPT,
      colors: { light: { accent: "#FF8800" } },
    };
    expect(wornOf(accent, CHOICES, "light").highlight).toBe(mix("#FF8800", "#F4F4FC", 0.12));
    const both: Kept = { ...KEPT, colors: { light: { accent: "#FF8800", highlight: "#FFE08A" } } };
    expect(wornOf(both, CHOICES, "light").highlight).toBe("#FFE08A");
  });

  it("stays in step with the panel for an own orange accent on dark", () => {
    const kept: Kept = { ...KEPT, colors: { dark: { accent: "#FF8800" } } };
    const worn = wornOf(kept, CHOICES, "dark");
    expect(worn.accent).toBe("#FF8800");
    expect(worn.highlight).toBe(mix("#FF8800", "#211E37", 0.16));
    expect(wornOf(kept, CHOICES, "light").accent).toBe("#5B4BDB");
  });
});

describe("what reads badly", () => {
  it("says nothing on the defaults of any accent offered", () => {
    for (const accent of ["indigo", "teal"]) {
      expect(unreadable({ ...KEPT, accent }, CHOICES)).toEqual([]);
    }
    expect(unreadable(KEPT, null)).toEqual([]);
  });

  it("warns of a white text on a white card in light, and only for light", () => {
    const kept: Kept = { ...KEPT, colors: { light: { text: "#FFFFFF" } } };
    const said = unreadable(kept, CHOICES);
    const card = said.find((one) => one.ink === "text" && one.on === "card");
    expect(card).toBeDefined();
    expect(card?.mode).toBe("light");
    expect(card?.ratio).toBeCloseTo(contrast("#FFFFFF", "#F4F4FC"), 9);
    expect(said.every((one) => one.mode === "light" && one.ratio < READABLE)).toBe(true);
  });

  it.each([
    [
      "own text and highlight",
      { text: "#B0B0B0", card: "#FFFFFF", highlight: "#FFE08A" },
      ["text on card", "text on highlight"],
    ],
    [
      "own accent and highlight",
      { accent: "#FFC400", highlight: "#FFE08A" },
      ["accent on card", "accent on highlight"],
    ],
    ["own accent on the card", { accent: "#FFFF00" }, ["accent on card"]],
  ])("warns of %s", (_, light, pairs) => {
    const said = unreadable({ ...KEPT, colors: { light } }, CHOICES);
    expect(said.map((one) => `${one.ink} on ${one.on}`)).toEqual(pairs);
    expect(said.every((one) => one.mode === "light" && one.ratio < READABLE)).toBe(true);
  });

  it.each([
    ["a dark highlight", { highlight: "#2C2E3A" }],
    ["a dark card", { card: "#2C2E3A" }],
    ["a dark background", { background: "#2C2E3A" }],
  ])("says nothing when the panel makes the colour readable itself on %s", (_, light) => {
    expect(unreadable({ ...KEPT, colors: { light } }, CHOICES)).toEqual([]);
  });

  it("says nothing under high contrast", () => {
    const kept: Kept = { ...KEPT, "high-contrast": true, colors: { light: { text: "#FFFFFF" } } };
    expect(unreadable(kept, CHOICES)).toEqual([]);
  });
});

describe("changing one token", () => {
  const kept: Kept = {
    ...KEPT,
    colors: { light: { accent: "#112233" }, dark: { text: "#EEEEEE" } },
  };

  it("sets it in uppercase and keeps the other mode", () => {
    expect(withToken(kept, "light", "card", "#abcdef")).toEqual({
      light: { accent: "#112233", card: "#ABCDEF" },
      dark: { text: "#EEEEEE" },
    });
  });

  it("clears it with null or a colour that is not one", () => {
    expect(withToken(kept, "light", "accent", null)).toEqual({
      light: {},
      dark: { text: "#EEEEEE" },
    });
    expect(withToken(kept, "dark", "text", "rojo").dark).toEqual({});
  });
});

describe("the colours of the kinds", () => {
  it("follow the mode, whatever the own cards are", () => {
    const kept: Kept = {
      ...KEPT,
      colors: { dark: { card: "#FFFFFF" }, light: { card: "#14161C" } },
    };
    const dark = wornOf(kept, CHOICES as Choices, "dark");
    const light = wornOf(kept, CHOICES as Choices, "light");
    expect([dark.hueText, dark.hueCode]).toEqual(["#A5B4FC", "#7DD3FC"]);
    expect([light.hueText, light.hueCode]).toEqual(["#4B43DA", "#036499"]);
    const strong = wornOf({ ...kept, "high-contrast": true }, CHOICES as Choices, "dark");
    expect(strong.hueText).toBe("#A5B4FC");
  });

  it("reads a colour as light when dark text reads better on it", () => {
    expect(readsLight("#FFFFFF")).toBe(true);
    expect(readsLight("#1E2132")).toBe(false);
  });
});

type Seen = {
  tone: Tone;
  accent: string;
  mode: "light" | "dark";
  own: Record<string, string>;
  worn: Record<string, string>;
  onPanel: Record<string, string>;
  onCard: Record<string, string>;
  onLit: Record<string, string>;
};

describe("the text on a card of your own", () => {
  it("reads on the card and on the tile under a code block", () => {
    const steps = [0, 51, 102, 119, 128, 153, 204, 255];
    const hex = (one: number) => one.toString(16).padStart(2, "0");
    const low = MODES.flatMap((mode) =>
      steps.flatMap((red) =>
        steps.flatMap((green) =>
          steps.map((blue) => {
            const card = `#${hex(red)}${hex(green)}${hex(blue)}`;
            const said = wornOf({ ...KEPT, colors: { [mode]: { card } } }, CHOICES, mode);
            return [
              mode,
              card,
              Math.min(contrast(said.text, said.card), contrast(said.text, said.tile)),
            ] as const;
          }),
        ),
      ),
    ).filter(([, , ratio]) => ratio < READABLE);
    expect(low).toEqual([]);
  });

  it("stays as chosen when the text is yours too", () => {
    const dark = { card: "#405060", text: "#8A8A8A" };
    expect(wornOf({ ...KEPT, colors: { dark } }, CHOICES, "dark").text).toBe("#8A8A8A");
  });
});

describe("the grounds of a mode", () => {
  const COLOURS = ["#000000", "#FFFFFF", "#405060", "#757575", "#FF0000", "#0000FF", "#FFE3D0"];

  it("are light in the light and dark in the dark, with their text readable", () => {
    const off = MODES.flatMap((mode) =>
      (["violet", "slate"] as const).flatMap((tone) =>
        COLOURS.flatMap((background) =>
          COLOURS.flatMap((card) => {
            const kept: Kept = { ...KEPT, tone, colors: { [mode]: { background, card } } };
            const said = wornOf(kept, null, mode);
            const grounds = [said.background, said.card, said.highlight, said.menu, said.tile];
            const sides = grounds.every((one) => readsLight(one) === (mode === "light"));
            const reads = contrast(said.text, said.card) >= READABLE;
            return sides && reads ? [] : [`${tone} ${mode} ${background} ${card}`];
          }),
        ),
      ),
    );
    expect(off).toEqual([]);
  });

  it("move only when they do not suit it, and leave what was kept as it was", () => {
    const kept: Kept = {
      ...KEPT,
      colors: { light: { card: "#405060" }, dark: { card: "#405060" } },
    };
    expect(tunedOf(kept, "light")).toEqual({
      own: { card: "#DEE9F5", highlight: "#C9D9EB" },
      moved: true,
      edged: false,
    });
    expect(tunedOf(kept, "dark")).toEqual({
      own: { background: "#121A22", card: "#405060", highlight: "#435C74" },
      moved: false,
      edged: false,
    });
    expect(ownOf(kept, "light")).toEqual({ card: "#405060" });
    expect(withToken(kept, "light", "accent", "#112233").light).toEqual({
      card: "#405060",
      accent: "#112233",
    });
  });
});

describe("a background alone", () => {
  it("adjusts the text of your own on the chosen card it makes, and warns of none", () => {
    const light = { background: "#FFE3D0", text: "#6E5540" };
    const kept: Kept = { ...KEPT, colors: { light } };
    const { highlight, lit, text } = wornOf(kept, CHOICES, "light");
    expect(text).toBe("#6E5540");
    expect(contrast(lit.text, highlight)).toBeGreaterThanOrEqual(READABLE);
    expect(unreadable(kept, CHOICES)).toEqual([]);
  });
});

describe("an edge of your own", () => {
  it("shows on the chosen card too once it is softened", () => {
    const light = { background: "#00FFFF", border: "#000000" };
    const worn = wornOf({ ...KEPT, tone: "slate", colors: { light } }, CHOICES, "light");
    expect(contrast(worn.litEdge, worn.highlight)).toBeGreaterThanOrEqual(1.2);
  });

  it("is softened when it is too strong for the mode, and moves nothing else", () => {
    const kept: Kept = {
      ...KEPT,
      colors: { light: { border: "#000000" }, dark: { border: "#FFFFFF" } },
    };
    expect(tunedOf(kept, "light")).toEqual({
      own: { border: "#C4C4C4" },
      moved: false,
      edged: true,
    });
    expect(tunedOf(kept, "dark").own).toEqual({ border: "#424242" });
    expect(wornOf(kept, CHOICES, "light").card).toBe("#F4F4FC");
  });
});

describe("the bar of the chosen card", () => {
  it("is seen on a dark card of your own in the light, and so is the edge of its button", () => {
    const kept: Kept = { ...KEPT, colors: { light: { card: "#405060" } } };
    const { highlight, litMark, litEdge } = wornOf(kept, null, "light");
    expect(contrast(litMark, highlight)).toBeGreaterThanOrEqual(3);
    expect(contrast(litEdge, highlight)).toBeGreaterThanOrEqual(1.8);
  });
});

describe("a single colour of your own", () => {
  it.each([
    [{ card: "#FFFFFF" }, "#F4F4FC", "#FFFFFF"],
    [{ background: "#F4F4FC" }, "#F4F4FC", "#E7E7EF"],
    [{ background: "#FFE3D0" }, "#FFE3D0", "#F5D9C6"],
    [{ card: "#FFFFFF", background: "#FFFFFF" }, "#FFFFFF", "#FFFFFF"],
  ])("with %o the cards are told from the panel, unless both are yours", (light, panel, card) => {
    const worn = wornOf({ ...KEPT, colors: { light } }, null, "light");
    expect([worn.background, worn.card]).toEqual([panel, card]);
  });
});

describe("the edge of the bubble and the sheets", () => {
  it.each(["#405060", "#757575", "#C00000", "#0000FF", "#FFFFFF", "#000000"])(
    "stands apart from an own card in %s",
    (card) => {
      for (const tone of TONES) {
        for (const mode of MODES) {
          for (const accent of ["#5EEAD4", "#FCD34D", "#9A4A08", "#BE123C"]) {
            const kept: Kept = { ...KEPT, tone, colors: { [mode]: { card, accent } } };
            const { menu, menuEdge } = wornOf(kept, null, mode);
            expect(contrast(menuEdge, menu)).toBeGreaterThanOrEqual(1.2);
          }
        }
      }
    },
  );
});

describe("the same colours as the panel", () => {
  const seen: Seen[] = JSON.parse(readFileSync("../fixtures/own-colors.json", "utf8"));
  const choices = { accents: { ...fixtureAccents(seen), strong: ACCENTS.strong } } as Choices;

  it("covers both themes", () => {
    expect([...new Set(seen.map((one) => one.tone))]).toEqual(["violet", "slate"]);
  });

  it.each(
    seen.map(
      (one) => [`${one.tone} ${one.accent} ${one.mode} ${JSON.stringify(one.own)}`, one] as const,
    ),
  )("%s", (_, one) => {
    const kept = { ...KEPT, tone: one.tone, accent: one.accent, colors: { [one.mode]: one.own } };
    const said = wornOf(kept as Kept, choices, one.mode);
    expect({
      accent: said.accent,
      panel: said.background,
      card: said.card,
      tile: said.tile,
      panelBorder: said.border,
      fieldBorder: said.fieldBorder,
      placeholder: said.placeholder,
      selected: said.highlight,
      focusedEdge: said.focusedEdge,
      litEdge: said.litEdge,
      litMark: said.litMark,
      menu: said.menu,
      menuEdge: said.menuEdge,
      menuAccent: said.menuAccent,
    }).toEqual(one.worn);
    const { text, muted, hueText, hueCode, cardAccent, lit, panel } = said;
    expect(panel).toEqual(one.onPanel);
    expect({ text, muted, accent: cardAccent, hueText, hueCode }).toEqual(one.onCard);
    expect(lit).toEqual(one.onLit);
    expect(said.rim).toBe(one.own.border ? one.worn.panelBorder : null);
  });

  it.each(THEMES)("wears the colours of the sheet in $name when nothing is own", (theme) => {
    const css = themeOf(theme.worn);
    const said = (name: string) => css(name).toUpperCase();
    const worn = wornOf({ ...KEPT, tone: theme.tone }, null, theme.mode);
    expect({
      accent: said("--accent"),
      background: said("--panel"),
      title: said("--title"),
      text: said("--ink"),
      card: said("--card"),
      tile: said("--tile"),
      border: said("--hair"),
      fieldBorder: said("--edge"),
      muted: said("--muted"),
      panelMuted: said("--muted"),
      placeholder: said("--placeholder"),
      highlight: said("--selected"),
    }).toEqual({
      accent: worn.accent,
      background: worn.background,
      title: worn.panel.text,
      text: worn.text,
      card: worn.card,
      tile: worn.tile,
      border: worn.border,
      fieldBorder: worn.fieldBorder,
      muted: worn.muted,
      panelMuted: worn.panel.muted,
      placeholder: worn.placeholder,
      highlight: worn.highlight,
    });
  });
});
