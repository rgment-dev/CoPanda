import { readFileSync } from "node:fs";
import { join } from "node:path";
import { listen } from "@tauri-apps/api/event";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from "vitest";
import App from "../App";
import {
  BUBBLE_COLORS,
  BUBBLE_CORNERS,
  BUBBLE_INKS,
  BUBBLE_TEXTS,
  type Finish,
  type Kept,
  PLAIN_LOOK,
  reachable,
  type Tone,
} from "../core";
import { languages } from "../languages";
import { adopt, t } from "../locales";
import { contrast, mix, READABLE, rgbOf } from "../tokens";
import Appearance, { accentSaid, previewStyle } from "../ui/Appearance";
import { ACCENTS, fixtureAccents } from "./choices";
import { scene } from "./setup";
import { sheet, THEMES, themeOf } from "./sheet";

async function opened() {
  const who = userEvent.setup();
  render(<App />);
  await who.click(await screen.findByRole("button", { name: "Apariencia" }));
  await screen.findByRole("button", { name: /^Fuente:/ });
  return who;
}

async function painting() {
  const who = await opened();
  await who.click(screen.getByRole("button", { name: "Personalizar" }));
  return who;
}

const theme = (name: string) =>
  within(screen.getByRole("radiogroup", { name: "Modo" })).getByRole("radio", { name });

async function saved() {
  const { invoke } = await import("@tauri-apps/api/core");
  return vi.mocked(invoke);
}

const KEPT: Kept = {
  locale: "es",
  theme: "system",
  shortcut: "Ctrl+Alt+V",
  "hides-when-left": true,
  "keeps-days": 30,
  "images-quota-mb": 0,
};

const CHOICES = {
  text: { id: "", label: "SF Pro", css: "-apple-system" },
  texts: [{ id: "avenir-next", label: "Avenir Next", css: '"Avenir Next"' }],
  code: { id: "", label: "Menlo", css: "Menlo" },
  codes: [{ id: "sf-mono", label: "SF Mono", css: "ui-monospace" }],
  plainSystem: true,
  accents: ACCENTS,
};

describe("the appearance", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("starts on what the panel always looked like, each one marked as the default", async () => {
    await opened();
    const size = screen.getByRole("radiogroup", { name: "Tamaño del texto" });
    expect(within(size).getByRole("radio", { name: "Normal" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "Índigo · predeterminado" })).toBeChecked();
    expect(screen.getByRole("button", { name: /^Fuente:/ })).toHaveTextContent(
      "Sistema (SF Pro) · predeterminado",
    );
    expect(screen.getByRole("button", { name: /^Fuente del código:/ })).toHaveTextContent(
      "Menlo · predeterminado",
    );
    const height = screen.getByRole("radiogroup", { name: "Densidad" });
    expect(within(height).getByRole("radio", { name: "Normal" })).toBeChecked();
  });

  it("each choice is sent to be saved as the panel reads it", async () => {
    const who = await opened();
    const invoke = await saved();
    await who.click(screen.getByRole("radio", { name: "Más grande" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "text-size": "larger" }),
    });
    await who.click(screen.getByRole("radio", { name: "Amplia" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ density: "comfortable" }),
    });
    await who.click(screen.getByRole("radio", { name: "Verde azulado" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ accent: "teal" }),
    });
    await who.click(screen.getByRole("button", { name: /^Fuente:/ }));
    await who.click(screen.getByRole("option", { name: "Avenir Next" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ font: "avenir-next" }),
    });
    await who.click(screen.getByRole("button", { name: /^Fuente del código:/ }));
    await who.click(screen.getByRole("option", { name: "SF Mono" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "code-font": "sf-mono" }),
    });
    await who.click(screen.getByRole("button", { name: /^Fuente:/ }));
    await who.click(screen.getByRole("option", { name: "Sistema (SF Pro) · predeterminado" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ font: null }),
    });
  });

  it("resetting brings back size, fonts, height and colour but leaves the theme alone", async () => {
    const who = await opened();
    const invoke = await saved();
    await who.click(theme("Oscuro"));
    await who.click(
      within(screen.getByRole("radiogroup", { name: "Tamaño del texto" })).getByRole("radio", {
        name: "Grande",
      }),
    );
    await who.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({
        theme: "dark",
        "text-size": "normal",
        density: "normal",
        font: null,
        "code-font": null,
        accent: "indigo",
        "panel-size": "normal",
        "high-contrast": false,
      }),
    });
  });

  it("the density offers the list and picking it is saved as such", async () => {
    const who = await opened();
    const invoke = await saved();
    const density = screen.getByRole("radiogroup", { name: "Densidad" });
    await who.click(within(density).getByRole("radio", { name: "Lista" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ density: "list" }),
    });
  });

  it("the panel size is offered as normal, large and tall and is saved", async () => {
    const who = await opened();
    const invoke = await saved();
    const panel = screen.getByRole("radiogroup", { name: "Tamaño del panel" });
    expect(within(panel).getAllByRole("radio")).toHaveLength(3);
    expect(within(panel).getByRole("radio", { name: "Normal" })).toBeChecked();
    await who.click(within(panel).getByRole("radio", { name: "Grande" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "panel-size": "large" }),
    });
    await who.click(within(panel).getByRole("radio", { name: "Alto" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "panel-size": "tall" }),
    });
  });

  it("the high contrast switch is saved on and off", async () => {
    const who = await opened();
    const invoke = await saved();
    const contrast = screen.getByRole("switch", { name: "Contraste alto" });
    expect(contrast).not.toBeChecked();
    await who.click(contrast);
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "high-contrast": true }),
    });
  });

  it("the preview shows rows for the list and marks the high contrast", async () => {
    const who = await opened();
    const preview = screen.getByRole("figure");
    expect(preview.querySelectorAll(".mock-row")).toHaveLength(0);
    expect(preview.querySelector(".mock")).not.toHaveClass("strong");
    const density = screen.getByRole("radiogroup", { name: "Densidad" });
    await who.click(within(density).getByRole("radio", { name: "Lista" }));
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(preview.querySelectorAll(".mock-row")).toHaveLength(4);
    expect(preview.querySelector(".mock")).toHaveClass("strong");
  });

  it("the size and the height move with the arrow keys, as one stop each", async () => {
    const who = await opened();
    const size = screen.getByRole("radiogroup", { name: "Tamaño del texto" });
    within(size).getByRole("radio", { name: "Normal" }).focus();
    await who.keyboard("{ArrowRight}");
    expect(within(size).getByRole("radio", { name: "Grande" })).toBeChecked();
  });

  it("the preview wears the chosen size, lines, colour and fonts", () => {
    const style = previewStyle(
      { ...KEPT, "text-size": "large", density: "compact", accent: "teal", font: "avenir-next" },
      CHOICES,
    ) as Record<string, unknown>;
    expect(style["--zoom"]).toBe(1.08);
    expect(style["--lines"]).toBe(1);
    expect(style["--light"]).toBe("#0F766E");
    expect(style["--dark"]).toBe("#5EEAD4");
    expect(style["--light-selected"]).toBe("#D1F4EF");
    expect(style["--dark-selected"]).toBe("#1C3938");
    expect(style["--look-font"]).toBe('"Avenir Next"');
    expect(style["--look-mono"]).toBe("Menlo");
  });

  it("an old file or a font no longer installed previews as the defaults", () => {
    const style = previewStyle({ ...KEPT, font: "gone" }, CHOICES) as Record<string, unknown>;
    expect(style["--zoom"]).toBe(1);
    expect(style["--lines"]).toBe(2);
    expect(style["--light"]).toBe("#4350D8");
    expect(style["--look-font"]).toBe("-apple-system");
  });

  it("names a colour it does not know by its id", () => {
    expect(accentSaid("teal", false)).toBe("Verde azulado");
    expect(accentSaid("violeta", false)).toBe("violeta");
  });
});

describe("choosing the finish", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  const finishes = () => within(screen.getByRole("radiogroup", { name: "Acabado" }));
  const keptAs = async (finish: Finish) => {
    const invoke = await saved();
    const real = invoke.getMockImplementation() as NonNullable<
      ReturnType<typeof invoke.getMockImplementation>
    >;
    invoke.mockImplementation((what, args) =>
      what === "settings" ? Promise.resolve({ ...KEPT, finish }) : real(what, args),
    );
    onTestFinished(() => {
      invoke.mockImplementation(real);
    });
    return invoke;
  };

  it.each([
    ["glass", "Vidrio", "Ligero"],
    ["solid", "Ligero", "Vidrio"],
  ] as const)("shows %s when that is what was saved", async (finish, on, off) => {
    await keptAs(finish);
    await opened();
    expect(finishes().getByRole("radio", { name: on })).toBeChecked();
    expect(finishes().getByRole("radio", { name: off })).not.toBeChecked();
  });

  it("picks none on its own when the settings do not say, and can still be reached", async () => {
    await opened();
    const [first, second] = finishes().getAllByRole("radio");
    expect(first).not.toBeChecked();
    expect(second).not.toBeChecked();
    expect(first).toHaveAttribute("tabindex", "0");
  });

  it("saves the finish picked with the mouse or the arrow keys", async () => {
    const invoke = await keptAs("solid");
    const who = await opened();
    await who.click(finishes().getByRole("radio", { name: "Vidrio" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ finish: "glass" }),
    });
    await who.keyboard("{ArrowRight}");
    expect(finishes().getByRole("radio", { name: "Ligero" })).toBeChecked();
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({ finish: "solid" }),
      }),
    );
  });

  it("goes back to the factory finish of the panel on resetting the look", async () => {
    const factory = /#\[default\]\s+(\w+)/.exec(
      readFileSync("../crates/cp-config/src/finish.rs", "utf8"),
    );
    expect(PLAIN_LOOK.finish).toBe(factory?.[1].toLowerCase());
    const invoke = await keptAs(PLAIN_LOOK.finish === "solid" ? "glass" : "solid");
    const who = await opened();
    await who.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ finish: PLAIN_LOOK.finish }),
    });
  });

  it("says that high contrast wins, and keeps the choice", async () => {
    const invoke = await keptAs("glass");
    const who = await opened();
    const group = screen.getByRole("radiogroup", { name: "Acabado" });
    expect(group).toHaveAccessibleDescription(t("finishNote"));
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(group).toHaveAccessibleDescription(t("finishContrastWins"));
    expect(finishes().getByRole("radio", { name: "Vidrio" })).toBeChecked();
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ finish: "glass", "high-contrast": true }),
    });
  });

  it("wears Solid where glass cannot be seen, and goes back to the choice once it can", async () => {
    const invoke = await keptAs("glass");
    scene.glass = false;
    onTestFinished(() => {
      scene.glass = true;
    });
    await opened();
    const glass = finishes().getByRole("radio", { name: "Vidrio" });
    await waitFor(() => expect(glass).toBeDisabled());
    expect(finishes().getByRole("radio", { name: "Ligero" })).toBeChecked();
    expect(screen.getByRole("radiogroup", { name: "Acabado" })).toHaveAccessibleDescription(
      t("finishNoGlass"),
    );
    scene.glass = true;
    fireEvent.focus(window);
    await waitFor(() => expect(glass).toBeEnabled());
    expect(glass).toBeChecked();
    expect(invoke).not.toHaveBeenCalledWith("keep", expect.anything());
  });
});

describe("choosing the theme", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });
  afterEach(() => {
    delete document.documentElement.dataset.tone;
  });

  const tones = () => within(screen.getByRole("radiogroup", { name: "Tema" }));

  it("has slate first, marked from the factory and named as the default", async () => {
    await opened();
    const [first, second] = tones().getAllByRole("radio");
    expect(first).toBe(tones().getByRole("radio", { name: "Pizarra · predeterminado" }));
    expect(second).toBe(tones().getByRole("radio", { name: "Violeta" }));
    expect(first).toBeChecked();
    expect(second).not.toBeChecked();
    expect(document.documentElement.dataset.tone).toBe("slate");
  });

  it("saves violet, once the factory one, and wears it at once, without waiting for the save", async () => {
    const who = await opened();
    const invoke = await saved();
    const real = invoke.getMockImplementation() as NonNullable<
      ReturnType<typeof invoke.getMockImplementation>
    >;
    invoke.mockImplementation((what, args) =>
      what === "keep" ? new Promise(() => {}) : real(what, args),
    );
    try {
      await who.click(tones().getByRole("radio", { name: "Violeta" }));
      expect(document.documentElement.dataset.tone).toBe("violet");
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({ tone: "violet" }),
      });
      expect(tones().getByRole("radio", { name: "Violeta" })).toBeChecked();
    } finally {
      invoke.mockImplementation(real);
    }
  });

  it("lays out theme, mode, accent, contrast and own colours in that order", async () => {
    await opened();
    const order = [
      screen.getByRole("radiogroup", { name: "Tema" }),
      screen.getByRole("radiogroup", { name: "Modo" }),
      screen.getByRole("radiogroup", { name: t("accent") }),
      screen.getByRole("switch", { name: "Contraste alto" }),
      screen.getByRole("button", { name: "Personalizar" }),
    ];
    for (const [at, one] of order.slice(1).entries()) {
      expect(order[at].compareDocumentPosition(one)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    }
  });

  it("goes back to slate on resetting the look, and keeps the mode", async () => {
    const who = await opened();
    const invoke = await saved();
    await who.click(tones().getByRole("radio", { name: "Violeta" }));
    await who.click(theme("Oscuro"));
    await who.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
    expect(invoke.mock.calls.filter(([what]) => what === "keep").at(-1)?.[1]).toEqual({
      config: expect.objectContaining({ tone: "slate", theme: "dark" }),
    });
    expect(tones().getByRole("radio", { name: "Pizarra · predeterminado" })).toBeChecked();
    expect(document.documentElement.dataset.tone).toBe("slate");
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
  });

  it("changes the swatch of the factory accent with the theme", async () => {
    const who = await opened();
    const swatch = () =>
      screen.getByRole("radio", { name: "Índigo · predeterminado" }).closest("label")?.style;
    expect(swatch()?.getPropertyValue("--light")).toBe("#4350D8");
    expect(swatch()?.getPropertyValue("--dark")).toBe("#A3B2FF");
    await who.click(tones().getByRole("radio", { name: "Violeta" }));
    expect(swatch()?.getPropertyValue("--light")).toBe("#5B45D6");
    expect(swatch()?.getPropertyValue("--dark")).toBe("#B3A8FF");
  });

  it("repaints the preview with the theme, and with the strong colours under high contrast", async () => {
    const who = await opened();
    const preview = screen.getByRole("figure");
    const said = (name: string) => preview.style.getPropertyValue(name);
    expect(said("--light")).toBe("#4350D8");
    await who.click(tones().getByRole("radio", { name: "Violeta" }));
    expect(said("--light")).toBe("#5B45D6");
    await who.click(tones().getByRole("radio", { name: "Pizarra · predeterminado" }));
    expect(said("--dark-selected")).toBe("#33384D");
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(said("--light-selected")).toBe("#E9E9FB");
    expect(said("--light-border")).toBe("#B7BACB");
    await who.click(tones().getByRole("radio", { name: "Violeta" }));
    expect(said("--light-selected")).toBe("#E9E9FB");
    expect(said("--light-border")).toBe("#B7BACB");
    expect(said("--light")).toBe("#4F46E5");
  });

  it("wears the theme that was saved", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation() as NonNullable<
      ReturnType<ReturnType<typeof vi.mocked<typeof invoke>>["getMockImplementation"]>
    >;
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "settings" ? Promise.resolve({ ...KEPT, tone: "violet" }) : real(what, args),
    );
    try {
      await opened();
      expect(tones().getByRole("radio", { name: "Violeta" })).toBeChecked();
      expect(document.documentElement.dataset.tone).toBe("violet");
    } finally {
      vi.mocked(invoke).mockImplementation(real);
    }
  });
});

describe("reaching every control with Tab", () => {
  it("asks for a tab stop on every control that does not say otherwise", () => {
    const root = document.createElement("div");
    root.innerHTML =
      '<button>a</button><select></select><input/><a href="#">b</a><div role="switch"></div><button tabindex="-1">c</button><span>d</span>';
    reachable(root);
    const stops = [...root.children].map((one) => one.getAttribute("tabindex"));
    expect(stops).toEqual(["0", "0", "0", "0", "0", "-1", null]);
  });
});

describe("supporting it", () => {
  it("offers the star first, then sponsoring and the coffee, side by side", async () => {
    adopt("es");
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Acerca de" }));
    const star = await screen.findByRole("button", { name: /estrella/i });
    const sponsor = screen.getByRole("button", { name: /Patrocina/i });
    const coffee = screen.getByRole("button", { name: /café/i });
    expect([...(star.closest(".gives") as HTMLElement).children]).toEqual([star, sponsor, coffee]);
  });
});

describe("each choice group", () => {
  it("is a single Tab stop on the chosen option", async () => {
    adopt("es");
    const who = userEvent.setup();
    render(<App />);
    await who.click(await screen.findByRole("button", { name: "Apariencia" }));
    await screen.findByRole("button", { name: /^Fuente:/ });
    const size = screen.getByRole("radiogroup", { name: "Tamaño del texto" });
    const stops = within(size)
      .getAllByRole("radio")
      .map((one) => one.getAttribute("tabindex"));
    expect(stops).toEqual(["-1", "0", "-1", "-1"]);
    const colours = screen.getByRole("radiogroup", { name: "Color de acento" });
    expect(
      within(colours)
        .getAllByRole("radio")
        .filter((one) => one.getAttribute("tabindex") === "0"),
    ).toHaveLength(1);
  });
});

describe("the full-text bubble", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("shows its section with the switch on and the three choices", async () => {
    await opened();
    expect(screen.getByRole("heading", { name: "Burbuja" })).toBeInTheDocument();
    expect(screen.getByRole("switch", { name: "Burbuja de texto completo" })).toBeChecked();
    expect(screen.getByRole("radiogroup", { name: "Color de la burbuja" })).toBeInTheDocument();
    expect(screen.getByRole("radiogroup", { name: "Forma de la burbuja" })).toBeInTheDocument();
    expect(screen.getByRole("radiogroup", { name: "Tamaño de la burbuja" })).toBeInTheDocument();
    expect(screen.getByRole("radio", { name: "Panel · predeterminado" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "Nota" })).not.toBeChecked();
    expect(screen.getByRole("radio", { name: "Con pico" })).toBeChecked();
    expect(screen.getByRole("radio", { name: "M" })).toBeChecked();
  });

  it("starts with the switch off on a Mac when nothing was chosen yet", async () => {
    const agent = vi
      .spyOn(navigator, "userAgent", "get")
      .mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
    try {
      await opened();
      expect(screen.getByRole("switch", { name: "Burbuja de texto completo" })).not.toBeChecked();
    } finally {
      agent.mockRestore();
    }
  });

  it("hides colour, shape and size when the switch is off, and saves it", async () => {
    const who = await opened();
    const invoke = await saved();
    await who.click(screen.getByRole("switch", { name: "Burbuja de texto completo" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ bubble: false }),
    });
    expect(screen.getByRole("switch", { name: "Burbuja de texto completo" })).not.toBeChecked();
    expect(screen.queryByRole("radiogroup", { name: "Color de la burbuja" })).toBeNull();
    expect(screen.queryByRole("radiogroup", { name: "Forma de la burbuja" })).toBeNull();
    expect(screen.queryByRole("radiogroup", { name: "Tamaño de la burbuja" })).toBeNull();
    await who.click(screen.getByRole("switch", { name: "Burbuja de texto completo" }));
    expect(screen.getByRole("radiogroup", { name: "Color de la burbuja" })).toBeInTheDocument();
  });

  it("sends the colour, the shape and the size under their own keys", async () => {
    const who = await opened();
    const invoke = await saved();
    const colour = screen.getByRole("radiogroup", { name: "Color de la burbuja" });
    await who.click(within(colour).getByRole("radio", { name: "Menta" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "bubble-color": "mint" }),
    });
    const shape = screen.getByRole("radiogroup", { name: "Forma de la burbuja" });
    await who.click(within(shape).getByRole("radio", { name: "Redondeada" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "bubble-shape": "rounded" }),
    });
    const size = screen.getByRole("radiogroup", { name: "Tamaño de la burbuja" });
    await who.click(within(size).getByRole("radio", { name: "L" }));
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "bubble-size": "large" }),
    });
  });
});

const drawn = () => screen.getByRole("figure").querySelector<HTMLElement>(".mock-bubble");

const worn = (name: string) => drawn()?.style.getPropertyValue(name);

const bubbleChoice = (group: string, name: string) =>
  within(screen.getByRole("radiogroup", { name: group })).getByRole("radio", { name });

const bubbleSwitch = () => screen.getByRole("switch", { name: "Burbuja de texto completo" });

describe("the bubble drawn in the preview", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  const onAMac = () =>
    vi
      .spyOn(navigator, "userAgent", "get")
      .mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");

  it("wears the paper and the inks of the colour chosen", async () => {
    const who = await opened();
    await who.click(bubbleChoice("Color de la burbuja", "Menta"));
    expect(worn("--b-paper")).toBe("#DDF5E8");
    expect(worn("--b-body")).toBe(BUBBLE_INKS.mint.body);
    expect(worn("--b-hue")).toBe(BUBBLE_INKS.mint.hue);
    expect(worn("--b-edge")).toBe(BUBBLE_INKS.mint.edge);
  });

  it("takes the corner of the shape, and only the pointed one has a tail", async () => {
    const who = await opened();
    for (const [name, corner, pointed] of [
      ["Recta", "3px", false],
      ["Redondeada", "14px", false],
      ["Con pico", "12px", true],
    ] as const) {
      await who.click(bubbleChoice("Forma de la burbuja", name));
      expect(worn("--b-corner")).toBe(corner);
      expect(drawn()?.classList.contains("pointed")).toBe(pointed);
    }
  });

  it("takes the letter and the share of the width of the size", async () => {
    const who = await opened();
    for (const [name, font, share] of [
      ["S", "12px", "0.75"],
      ["M", "13px", "0.85"],
      ["L", "15px", "1"],
    ]) {
      await who.click(bubbleChoice("Tamaño de la burbuja", name));
      expect(worn("--b-size")).toBe(font);
      expect(worn("--b-share")).toBe(share);
    }
  });

  it("leaves with the switch off and comes back with it on", async () => {
    const who = await opened();
    expect(drawn()).not.toBeNull();
    await who.click(bubbleSwitch());
    expect(drawn()).toBeNull();
    await who.click(bubbleSwitch());
    expect(drawn()).not.toBeNull();
  });

  const shapes = () =>
    within(screen.getByRole("radiogroup", { name: "Forma de la burbuja" }))
      .getAllByRole("radio")
      .map((one) => one.closest("label")?.textContent);

  it("offers the tail on Windows, where it is the shape it comes with", async () => {
    await opened();
    expect(shapes()).toEqual(["Recta", "Redondeada", "Con pico"]);
    expect(bubbleChoice("Forma de la burbuja", "Con pico")).toBeChecked();
    expect(drawn()).toHaveClass("pointed");
  });

  it("is not drawn on a Mac until turned on, and is rounded there in place of pointed", async () => {
    onAMac();
    const who = await opened();
    expect(drawn()).toBeNull();
    await who.click(bubbleSwitch());
    expect(shapes()).toEqual(["Recta", "Redondeada"]);
    expect(bubbleChoice("Forma de la burbuja", "Redondeada")).toBeChecked();
    expect(drawn()).not.toHaveClass("pointed");
    expect(worn("--b-corner")).toBe("14px");
    await who.click(bubbleChoice("Forma de la burbuja", "Recta"));
    expect(worn("--b-corner")).toBe("3px");
  });

  it("leaves the pointed shape written on a Mac, for the file may go to a Windows", async () => {
    onAMac();
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "settings"
        ? Promise.resolve({ ...KEPT, bubble: true, "bubble-shape": "pointed" })
        : (real?.(what, args) as Promise<unknown>),
    );
    try {
      const who = await opened();
      expect(bubbleChoice("Forma de la burbuja", "Redondeada")).toBeChecked();
      await who.click(bubbleChoice("Forma de la burbuja", "Redondeada"));
      expect(invoke).not.toHaveBeenCalledWith("keep", expect.anything());
      await who.click(bubbleChoice("Tamaño de la burbuja", "L"));
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({ "bubble-shape": "pointed", "bubble-size": "large" }),
      });
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("is marked strong under high contrast", async () => {
    const who = await opened();
    expect(drawn()).not.toHaveClass("strong");
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(drawn()).toHaveClass("strong");
  });

  it("draws the factory colour for one it does not know", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "settings"
        ? Promise.resolve({ ...KEPT, "bubble-color": "violet" })
        : (real?.(what, args) as Promise<unknown>),
    );
    try {
      await opened();
      expect(painted("light")).toEqual(bubbleOfTheSheet("slate", "light"));
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("is hidden from readers and says the whole text of the marked card", async () => {
    await opened();
    const marked = screen.getByRole("figure").querySelector(".mock-card.lit p");
    expect(drawn()).toHaveAttribute("aria-hidden", "true");
    expect(marked?.textContent).toBeTruthy();
    expect(drawn()?.querySelector("p")?.textContent).toBe(marked?.textContent);
  });

  it("sits under the marked card, which ends the drawing, in cards and in list", async () => {
    const who = await opened();
    const last = () =>
      [...(screen.getByRole("figure").querySelector(".mock")?.children ?? [])]
        .filter((one) => !(one as HTMLElement).hidden)
        .at(-1);
    expect(last()).toHaveClass("mock-card", "lit");
    await who.click(
      within(screen.getByRole("radiogroup", { name: "Densidad" })).getByRole("radio", {
        name: "Lista",
      }),
    );
    expect(last()).toHaveClass("mock-row", "lit");
  });
});

const declared = (selector: string) => {
  const from = sheet.indexOf(`\n${selector} {`);
  expect(from, selector).toBeGreaterThan(-1);
  const body = sheet.slice(sheet.indexOf("{", from) + 1, sheet.indexOf("}", from));
  return Object.fromEntries(
    [...body.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map(([, name, value]) => [name, value]),
  );
};

type Place = "light" | "dark chosen" | "dark from the system";

const PREVIEW_OF: Record<Place, string[]> = {
  light: [".preview"],
  "dark chosen": [".preview", ':root[data-theme="dark"] .preview'],
  "dark from the system": [".preview", '  :root:not([data-theme="light"]) .preview'],
};

const PARTS = ["paper", "body", "hue", "edge"] as const;

function painted(place: Place): Record<string, string | undefined> {
  const said: Record<string, string> = Object.assign(
    {},
    ...PREVIEW_OF[place].map(declared),
    declared(".mock-bubble"),
  );
  const resolved = (name: string): string | undefined => {
    for (let at = drawn(); at; at = at.parentElement) {
      const own = at.style.getPropertyValue(name);
      if (own) return own;
    }
    const through = said[name]?.match(/^var\((--[\w-]+)\)$/);
    return through ? resolved(through[1]) : said[name];
  };
  return Object.fromEntries(PARTS.map((part) => [part, resolved(`--b-${part}`)]));
}

function bubbleOfTheSheet(tone: Tone, mode: "light" | "dark") {
  const row = FIXTURE.find(
    (one) =>
      one.tone === tone &&
      one.accent === "indigo" &&
      one.mode === mode &&
      Object.keys(one.own).length === 0,
  ) as Row;
  return {
    paper: row.worn.menu,
    body: row.onCard.text,
    hue: row.worn.menuAccent,
    edge: row.worn.menuEdge,
  };
}

const swatchOf = (name: string) => {
  const style = bubbleChoice("Color de la burbuja", name).closest("label")?.style;
  return [style?.getPropertyValue("--light"), style?.getPropertyValue("--dark")];
};

const TONE_SAYS: Record<Tone, string> = { violet: "Violeta", slate: "Pizarra" };

const choose = (who: ReturnType<typeof userEvent.setup>, tone: Tone) =>
  who.click(screen.getByRole("radio", { name: new RegExp(`^${TONE_SAYS[tone]}`) }));

const PANEL = "Panel · predeterminado";

const FIXED = {
  Nota: { paper: "#FDE9B5", body: "#3A2A06", hue: "#7A4E07", edge: "#F5D07A" },
  Índigo: { paper: "#E9E9FB", body: "#1B1D25", hue: "#4F46E5", edge: "#B4B1EC" },
  Menta: { paper: "#DDF5E8", body: "#12301F", hue: "#1D7A4A", edge: "#9FDDBC" },
};

describe("the bubble of the colour of the panel", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  const modeOf = (place: Place) => (place === "light" ? "light" : "dark");
  const places = Object.keys(PREVIEW_OF) as Place[];

  it("wears the colours the panel paints with, and follows the theme chosen", async () => {
    const who = await opened();
    for (const tone of ["violet", "slate", "violet"] as const) {
      await choose(who, tone);
      for (const place of places) {
        expect(painted(place), `${tone} ${place}`).toEqual(bubbleOfTheSheet(tone, modeOf(place)));
      }
      expect(swatchOf(PANEL), tone).toEqual([
        bubbleOfTheSheet(tone, "light").paper,
        bubbleOfTheSheet(tone, "dark").paper,
      ]);
    }
    expect(bubbleOfTheSheet("slate", "dark")).not.toEqual(bubbleOfTheSheet("violet", "dark"));
  });

  it("is edged with the accent under high contrast, with either theme", async () => {
    const who = await opened();
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    const strong = {
      light: { paper: "#FFFFFF", body: "#15171E", hue: "#4F46E5", edge: "#4F46E5" },
      dark: { paper: "#1F2437", body: "#F4F5F7", hue: "#A5B4FC", edge: "#A5B4FC" },
    };
    for (const tone of ["violet", "slate"] as const) {
      await choose(who, tone);
      for (const place of places) {
        expect(painted(place), `${tone} ${place}`).toEqual(strong[modeOf(place)]);
      }
      expect(swatchOf(PANEL), tone).toEqual(["#FFFFFF", "#1F2437"]);
    }
  });

  it.each(Object.entries(FIXED))("leaves %s as it is under every theme", async (name, inks) => {
    const who = await opened();
    await who.click(bubbleChoice("Color de la burbuja", name));
    for (const strong of [false, true]) {
      if (strong) await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
      for (const tone of ["violet", "slate"] as const) {
        await choose(who, tone);
        for (const place of places) {
          expect(painted(place), `${tone} ${place} ${strong}`).toEqual(inks);
        }
        expect(swatchOf(name)).toEqual([inks.paper, inks.paper]);
      }
    }
  });
});

describe("the measures and inks of the bubble", () => {
  it("keeps its own colours under a contrast theme of the system", () => {
    const sheet = readFileSync("src/index.css", "utf8");
    const from = sheet.indexOf("\n.mock-bubble {");
    expect(from).toBeGreaterThan(-1);
    expect(sheet.slice(from, sheet.indexOf("}", from))).toContain("forced-color-adjust: none;");
  });

  const look = readFileSync(
    join(__dirname, "..", "..", "..", "crates", "cp-config", "src", "look.rs"),
    "utf8",
  ).replaceAll("\r\n", "\n");

  const said = (type: string, method: string) => {
    const from = look.indexOf(`impl ${type} {`);
    expect(from, type).toBeGreaterThan(-1);
    const start = look.indexOf(`fn ${method}(`, from);
    expect(start, method).toBeGreaterThan(-1);
    const body = look.slice(start, look.indexOf("\n    }", start));
    return Object.fromEntries(
      [...body.matchAll(/Self::(\w+) => ([\d.]+)/g)].map(([, name, value]) => [
        name.toLowerCase(),
        Number(value),
      ]),
    );
  };

  it("measures the shapes and the sizes as the panel does", () => {
    expect(BUBBLE_CORNERS).toEqual(said("BubbleShape", "radius"));
    const font = said("BubbleSize", "font");
    const width = said("BubbleSize", "width");
    expect(Object.keys(width)).toEqual(Object.keys(font));
    expect(BUBBLE_TEXTS).toEqual(
      Object.fromEntries(
        Object.keys(font).map((size) => [size, { font: font[size], width: width[size] }]),
      ),
    );
  });

  const fixed = BUBBLE_COLORS.filter((id) => id !== "panel");

  it.each(fixed)("reads on the %s paper", (id) => {
    const { paper, body, hue } = BUBBLE_INKS[id];
    for (const ink of [body, hue]) {
      expect(rgbOf(ink)).not.toBeNull();
      expect(rgbOf(paper)).not.toBeNull();
      expect(contrast(ink, paper), `${ink} on ${paper}`).toBeGreaterThanOrEqual(READABLE);
    }
  });

  it.each(THEMES)("reads on the paper of the panel in $name", ({ tone, mode }) => {
    const rows = FIXTURE.filter((one) => one.tone === tone && one.mode === mode && !one.own.text);
    expect(rows.length).toBeGreaterThan(0);
    for (const one of rows) {
      for (const ink of [one.onCard.text, one.worn.menuAccent]) {
        const what = `${ink} on ${one.worn.menu} ${one.accent} ${JSON.stringify(one.own)}`;
        expect(contrast(ink, one.worn.menu), what).toBeGreaterThanOrEqual(READABLE);
      }
    }
  });
});

function lastKept(
  invoke: ReturnType<typeof vi.mocked<typeof import("@tauri-apps/api/core").invoke>>,
) {
  const calls = invoke.mock.calls.filter(([what]) => what === "keep");
  const config = calls.at(-1)?.[1] as { config: { colors?: unknown } } | undefined;
  return config?.config.colors;
}

type Row = {
  tone: Tone;
  accent: string;
  mode: "light" | "dark";
  own: Record<string, string>;
  worn: Record<string, string>;
  onPanel: Record<string, string>;
  onCard: Record<string, string>;
  onLit: Record<string, string>;
};

const FIXTURE: Row[] = JSON.parse(readFileSync("../fixtures/own-colors.json", "utf8"));

const FIXTURE_CHOICES = {
  ...CHOICES,
  accents: { ...fixtureAccents(FIXTURE), strong: ACCENTS.strong },
};

function surfacesIn({ worn, onPanel, onCard, onLit }: Row): Record<string, string> {
  return {
    background: worn.panel,
    title: onPanel.text,
    card: worn.card,
    tile: worn.tile,
    border: worn.panelBorder,
    edge: worn.fieldBorder,
    placeholder: worn.placeholder,
    text: onCard.text,
    muted: onCard.muted,
    "hue-text": onCard.hueText,
    "hue-code": onCard.hueCode,
    "panel-muted": onPanel.muted,
    "panel-hue-text": onPanel.hueText,
    "panel-hue-code": onPanel.hueCode,
    "lit-text": onLit.text,
    "lit-muted": onLit.muted,
    "lit-hue-text": onLit.hueText,
    "lit-hue-code": onLit.hueCode,
  };
}

const UNSAID: Record<string, string> = {
  background: "--panel",
  title: "--title",
  card: "--card",
  tile: "--tile",
  border: "--hair",
  edge: "--edge",
  placeholder: "--placeholder",
  text: "--ink",
  muted: "--muted",
  "hue-text": "--hue-text",
  "hue-code": "--hue-code",
  "panel-muted": "--muted",
  "panel-hue-text": "--hue-text",
  "panel-hue-code": "--hue-code",
  "lit-text": "--ink",
  "lit-muted": "--muted",
  "lit-hue-text": "--hue-text",
  "lit-hue-code": "--hue-code",
};

function menuOf({ mode, worn, onCard }: Row) {
  return {
    [`--${mode}-menu`]: worn.menu,
    [`--${mode}-menu-text`]: onCard.text,
    [`--${mode}-menu-accent`]: worn.menuAccent,
    [`--${mode}-menu-edge`]: worn.menuEdge,
  };
}

function shown(kept: Kept, mode: "light" | "dark", name: string, choices = CHOICES): string {
  const style = previewStyle(kept, choices) as Record<string, string | undefined>;
  const said = style[`--${mode}-${name}`];
  if (said) return said;
  const tone = kept.tone ?? "slate";
  const chosen = mode === "dark" ? "dark" : "light";
  return themeOf({ tone, chosen, system: mode })(UNSAID[name]).toUpperCase();
}

describe("the colours of the panel", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("the preview wears the own tokens and what they change, and none under high contrast", () => {
    const kept: Kept = {
      ...KEPT,
      tone: "violet",
      colors: { light: { background: "#D8E4F0" }, dark: { card: "#405060", text: "#EEEEEE" } },
    };
    const style = previewStyle(kept, CHOICES) as Record<string, unknown>;
    expect(style["--light-background"]).toBe("#D8E4F0");
    expect(style["--dark-card"]).toBe("#405060");
    expect(style["--dark-text"]).toBe("#EEEEEE");
    expect(style["--light-card"]).toBe("#E5F1FD");
    expect(style["--dark-background"]).toBe("#111921");
    expect(style["--light-border"]).toBe(mix("#D8E4F0", "#1E1C33", 0.8));
    expect(contrast("#1E1C33", "#D8E4F0")).toBeGreaterThanOrEqual(4.5);
    expect(style["--dark-lit-text"]).toBe("#EEEEEE");
    const strong = { ...kept, "high-contrast": true };
    expect(previewStyle(strong, CHOICES)).toEqual(
      previewStyle({ ...strong, colors: null }, CHOICES),
    );
  });

  const OWN_ROWS = FIXTURE.filter((one) => Object.keys(one.own).length > 0);

  it.each(
    OWN_ROWS.map(
      (one) => [`${one.tone} ${one.accent} ${one.mode} ${JSON.stringify(one.own)}`, one] as const,
    ),
  )("the preview emits what the panel changes, in its mode only: %s", (_, one) => {
    const usual = FIXTURE.find(
      (row) =>
        row.tone === one.tone &&
        row.accent === "indigo" &&
        row.mode === one.mode &&
        Object.keys(row.own).length === 0,
    ) as Row;
    const kept = { ...KEPT, tone: one.tone, accent: one.accent };
    const style = previewStyle({ ...kept, colors: { [one.mode]: one.own } }, FIXTURE_CHOICES);
    const painted = (from: object, mode: string) =>
      Object.fromEntries(Object.entries(from).filter(([name]) => name.startsWith(`--${mode}`)));
    const usually = surfacesIn(usual);
    const changed = Object.entries(surfacesIn(one)).filter(
      ([name, value]) => value !== usually[name],
    );
    expect(painted(style, one.mode)).toEqual({
      [`--${one.mode}`]: one.worn.accent,
      [`--${one.mode}-selected`]: one.worn.selected,
      [`--${one.mode}-focused-edge`]: one.worn.focusedEdge,
      ...(one.worn.litMark === one.worn.accent
        ? {}
        : { [`--${one.mode}-lit-mark`]: one.worn.litMark }),
      ...menuOf(one),
      ...Object.fromEntries(changed.map(([name, value]) => [`--${one.mode}-${name}`, value])),
      ...(one.own.border
        ? {
            [`--${one.mode}-rim`]: one.worn.panelBorder,
            [`--${one.mode}-lit-rim`]: one.worn.litEdge,
          }
        : {}),
    });
    const other = one.mode === "light" ? "dark" : "light";
    expect(painted(style, other)).toEqual(painted(previewStyle(kept, FIXTURE_CHOICES), other));
  });

  it.each(["violet", "slate"] as const)(
    "under %s the preview emits only the accent, its highlight and its edge for another accent",
    (tone) => {
      const paint = ACCENTS[tone][1];
      const menus = FIXTURE.filter(
        (one) => one.tone === tone && one.accent === "teal" && Object.keys(one.own).length === 0,
      );
      expect(menus).toHaveLength(2);
      expect(previewStyle({ ...KEPT, tone, accent: "teal" }, CHOICES)).toEqual({
        "--zoom": 1,
        "--lines": 2,
        "--look-font": "-apple-system",
        "--look-mono": "Menlo",
        "--light": paint.light,
        "--light-selected": paint.lightSelected,
        "--light-focused-edge": "#6C9692",
        "--dark": paint.dark,
        "--dark-selected": paint.darkSelected,
        "--dark-focused-edge": tone === "violet" ? "#3F8385" : "#3D857F",
        ...Object.assign({}, ...menus.map(menuOf)),
      });
    },
  );

  it("an own border is drawn around the cards of the preview, and high contrast wears its own", () => {
    const kept: Kept = { ...KEPT, colors: { light: { border: "#654321" } } };
    const style = previewStyle(kept, CHOICES) as Record<string, unknown>;
    expect(style["--light-rim"]).toBe("#D7BFA9");
    expect(style["--light-lit-rim"]).toBe("#D7BFA9");
    expect(style["--dark-rim"]).toBeUndefined();
    expect(sheet).toContain("--m-rim: var(--light-rim);");
    expect(sheet).toContain("--m-rim: var(--m-lit-rim);");
    expect(sheet).toContain("border: 1px solid var(--m-rim, transparent);");
    const strong = previewStyle({ ...kept, "high-contrast": true }, CHOICES);
    expect(strong).toMatchObject({
      "--light-rim": "#C6C9D8",
      "--light-lit-rim": "#4F46E5",
      "--dark-rim": "#3C4161",
      "--dark-lit-rim": "#A5B4FC",
    });
  });

  it.each(["light", "dark"] as const)(
    "under high contrast the %s preview wears the strong colours with either theme",
    (mode) => {
      const wants =
        mode === "light"
          ? {
              background: "#EEEFF4",
              title: "#15171E",
              card: "#FFFFFF",
              tile: "#F1F2F7",
              border: "#B7BACB",
              edge: "#A7ABBE",
              text: "#15171E",
              muted: "#464955",
              placeholder: "#5E6170",
              "panel-muted": "#464955",
              selected: "#E9E9FB",
            }
          : {
              background: "#131622",
              title: "#F4F5F7",
              card: "#1F2437",
              tile: "#191D2C",
              border: "#3B405A",
              edge: "#484D6D",
              text: "#F4F5F7",
              muted: "#BABCC9",
              placeholder: "#AEB0BE",
              "panel-muted": "#BABCC9",
              selected: "#282C46",
            };
      for (const tone of ["violet", "slate"] as const) {
        const kept: Kept = { ...KEPT, tone, "high-contrast": true };
        const seen = Object.fromEntries(
          Object.keys(wants).map((name) => [name, shown(kept, mode, name)]),
        );
        expect(seen, tone).toEqual(wants);
      }
    },
  );

  it.each(
    FIXTURE.map(
      (one) => [`${one.tone} ${one.accent} ${one.mode} ${JSON.stringify(one.own)}`, one] as const,
    ),
  )("the preview shows the colours of the panel for %s", (_, one) => {
    const kept: Kept = {
      ...KEPT,
      tone: one.tone,
      accent: one.accent,
      colors: { [one.mode]: one.own },
    };
    const wants: Record<string, string> = {
      ...surfacesIn(one),
      selected: one.worn.selected,
      "focused-edge": one.worn.focusedEdge,
    };
    const seen = Object.fromEntries(
      Object.keys(wants).map((name) => [name, shown(kept, one.mode, name, FIXTURE_CHOICES)]),
    );
    expect(seen).toEqual(wants);
  });

  it("the preview lifts the lit inks when the highlight of another accent needs it", () => {
    const choices = {
      ...CHOICES,
      accents: {
        ...ACCENTS,
        slate: ACCENTS.slate.map((one) =>
          one.id === "teal" ? { ...one, lightSelected: "#1C4740" } : one,
        ),
      },
    };
    const style = previewStyle({ ...KEPT, accent: "teal" }, choices) as Record<string, unknown>;
    for (const name of ["text", "muted", "hue-text"]) {
      expect(contrast(String(style[`--light-lit-${name}`]), "#1C4740")).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps them folded behind a button until there are colours of your own", async () => {
    const who = await opened();
    const button = screen.getByRole("button", { name: "Personalizar" });
    expect(button).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByLabelText("Fondo · Claro")).toBeNull();
    await who.click(button);
    expect(screen.getByLabelText("Fondo · Claro")).toBeInTheDocument();
    await who.click(button);
    expect(screen.queryByLabelText("Fondo · Claro")).toBeNull();
  });

  it("starts with them open when there are colours of your own", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    const real = vi.mocked(invoke).getMockImplementation();
    vi.mocked(invoke).mockImplementation((what, args) =>
      what === "settings"
        ? Promise.resolve({ ...KEPT, colors: { light: { background: "#102030" } } })
        : (real?.(what, args) as Promise<unknown>),
    );
    try {
      await opened();
      expect(screen.getByRole("button", { name: "Personalizar" })).toHaveAttribute(
        "aria-expanded",
        "true",
      );
      expect(screen.getByLabelText("Fondo · Claro")).toHaveValue("#edf8ff");
      expect(screen.getByText(/se ajustaron a este modo/)).toBeInTheDocument();
    } finally {
      vi.mocked(invoke).mockImplementation(real as never);
    }
  });

  it("a colour picked is kept in uppercase, and the cross clears it", async () => {
    const who = await painting();
    const invoke = await saved();
    const picker = screen.getByLabelText("Fondo · Claro");
    fireEvent.change(picker, { target: { value: "#ff8800" } });
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({
          colors: { light: { background: "#FF8800" }, dark: {} },
        }),
      }),
    );
    await who.click(await screen.findByRole("button", { name: "Fondo: quitar tu color" }));
    await waitFor(() => expect(lastKept(invoke)).toEqual({ light: {}, dark: {} }));
    expect(screen.queryByRole("button", { name: "Fondo: quitar tu color" })).toBeNull();
  });

  it("resetting the colours, or the whole look, sends no colours", async () => {
    const who = await painting();
    const invoke = await saved();
    fireEvent.change(screen.getByLabelText("Texto · Claro"), { target: { value: "#112233" } });
    await who.click(await screen.findByRole("button", { name: "Restablecer los colores" }));
    await waitFor(() => expect(lastKept(invoke)).toEqual({}));
    fireEvent.change(screen.getByLabelText("Borde · Claro"), { target: { value: "#445566" } });
    await screen.findByRole("button", { name: "Restablecer los colores" });
    await who.click(screen.getByRole("button", { name: "Restablecer la apariencia" }));
    await waitFor(() => expect(lastKept(invoke)).toEqual({}));
    expect(screen.queryByRole("button", { name: "Restablecer los colores" })).toBeNull();
  });

  it("an unreadable pair is warned about and the high contrast says it wins", async () => {
    const who = await painting();
    fireEvent.change(screen.getByLabelText("Texto · Claro"), { target: { value: "#ffffff" } });
    const warning = await screen.findByText(/Texto sobre Tarjeta \(Claro\): 1\.0:1, se lee mal/);
    expect(warning).toBeInTheDocument();
    expect(screen.queryByText(/El contraste alto está activo/)).toBeNull();
    await who.click(screen.getByRole("switch", { name: "Contraste alto" }));
    expect(await screen.findByText(/El contraste alto está activo/)).toBeInTheDocument();
    expect(screen.queryByText(/se lee mal/)).toBeNull();
  });

  it("a colour that does not suit the mode shows the one worn and keeps the one chosen", async () => {
    await painting();
    const invoke = await saved();
    const said = /se ajustaron a este modo/;
    const picker = screen.getByLabelText("Tarjeta · Claro");
    fireEvent.change(picker, { target: { value: "#d8f0dc" } });
    await screen.findByRole("button", { name: "Tarjeta: quitar tu color" });
    expect(screen.queryByText(said)).toBeNull();
    picker.focus();
    fireEvent.change(picker, { target: { value: "#405060" } });
    expect(await screen.findByText(said)).toBeInTheDocument();
    expect(picker).toHaveValue("#dee9f5");
    expect(lastKept(invoke)).toEqual({ light: { card: "#405060" }, dark: {} });
  });

  it("picking a preset accent takes back your own accent and leaves the rest", async () => {
    const who = await painting();
    const invoke = await saved();
    fireEvent.change(screen.getByLabelText("Acento · Claro"), { target: { value: "#ff8800" } });
    await screen.findByRole("button", { name: "Acento: quitar tu color" });
    fireEvent.change(screen.getByLabelText("Fondo · Claro"), { target: { value: "#fafafa" } });
    await screen.findByRole("button", { name: "Fondo: quitar tu color" });
    await who.click(screen.getByRole("radio", { name: "Verde azulado" }));
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("keep", {
        config: expect.objectContaining({
          accent: "teal",
          colors: { light: { background: "#FAFAFA" }, dark: {} },
        }),
      }),
    );
  });

  it("the colours edited follow the theme chosen", async () => {
    const who = await painting();
    const modes = screen.getByRole("radiogroup", { name: "Colores para" });
    expect(within(modes).getByRole("radio", { name: "Claro" })).toBeChecked();
    await who.click(theme("Oscuro"));
    await waitFor(() => expect(within(modes).getByRole("radio", { name: "Oscuro" })).toBeChecked());
  });
});

const COLORS_WHY =
  "Un color tuyo para cada parte, en claro y en oscuro; lo que dejes vacío sigue los colores que elegiste";

function systemDark(initial: boolean) {
  const listeners: Array<(event: { matches: boolean }) => void> = [];
  const state = { matches: initial };
  vi.stubGlobal(
    "matchMedia",
    vi.fn((query: string) => ({
      get matches() {
        return query === "(prefers-color-scheme: dark)" && state.matches;
      },
      media: query,
      addEventListener: (_: string, fn: (event: { matches: boolean }) => void) => {
        listeners.push(fn);
      },
      removeEventListener: (_: string, fn: (event: { matches: boolean }) => void) => {
        const at = listeners.indexOf(fn);
        if (at >= 0) listeners.splice(at, 1);
      },
      addListener: (fn: (event: { matches: boolean }) => void) => {
        listeners.push(fn);
      },
      removeListener: (fn: (event: { matches: boolean }) => void) => {
        const at = listeners.indexOf(fn);
        if (at >= 0) listeners.splice(at, 1);
      },
    })),
  );
  return {
    flip(matches: boolean) {
      state.matches = matches;
      act(() => {
        for (const one of [...listeners]) one({ matches });
      });
    },
  };
}

function keptHandler() {
  const calls = vi.mocked(listen).mock.calls.filter(([name]) => name === "kept");
  const handler = calls.at(-1)?.[1] as ((event: { payload: Kept }) => void) | undefined;
  if (!handler) throw new Error("the kept event is not listened to");
  return handler;
}

describe("the colours follow the system and the other windows", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("with the theme on System, the colours edited follow the system going dark", async () => {
    const system = systemDark(false);
    await painting();
    const modes = screen.getByRole("radiogroup", { name: "Colores para" });
    expect(within(modes).getByRole("radio", { name: "Claro" })).toBeChecked();
    system.flip(true);
    await waitFor(() => expect(within(modes).getByRole("radio", { name: "Oscuro" })).toBeChecked());
    expect(screen.getByLabelText("Fondo · Oscuro")).toBeInTheDocument();
  });

  it("with the theme set to light, the system going dark does not switch the colours edited", async () => {
    const system = systemDark(false);
    const who = await painting();
    await who.click(theme("Claro"));
    const modes = screen.getByRole("radiogroup", { name: "Colores para" });
    system.flip(true);
    expect(within(modes).getByRole("radio", { name: "Claro" })).toBeChecked();
    expect(within(modes).getByRole("radio", { name: "Oscuro" })).not.toBeChecked();
  });

  it("a colour being chosen survives another window saving a different background", async () => {
    await painting();
    const input = screen.getByLabelText("Fondo · Claro") as HTMLInputElement;
    input.focus();
    input.value = "#123456";
    fireEvent.input(input);
    const invoke = await saved();
    act(() => {
      keptHandler()({
        payload: { ...KEPT, colors: { light: { background: "#ABCDEF" } } },
      });
    });
    const after = screen.getByLabelText("Fondo · Claro") as HTMLInputElement;
    expect(after).toBe(input);
    expect(after.value).toBe("#123456");
    fireEvent.change(after, { target: { value: "#123456" } });
    await waitFor(() =>
      expect((lastKept(invoke) as { light?: { background?: string } })?.light?.background).toBe(
        "#123456",
      ),
    );
  });

  it("a colour drafted in a chooser that outlives the focus is still the one saved", async () => {
    await painting();
    const input = screen.getByLabelText("Fondo · Claro") as HTMLInputElement;
    const plain = input.value;
    input.focus();
    input.blur();
    expect(input.value).toBe(plain);
    input.focus();
    input.value = "#123456";
    fireEvent.input(input);
    const invoke = await saved();
    fireEvent.blur(input);
    expect(input.value).toBe("#123456");
    fireEvent.change(input);
    await waitFor(() =>
      expect((lastKept(invoke) as { light?: { background?: string } })?.light?.background).toBe(
        "#123456",
      ),
    );
  });

  it("a colour being chosen survives another window saving a different accent", async () => {
    await painting();
    const input = screen.getByLabelText("Acento · Claro") as HTMLInputElement;
    input.focus();
    input.value = "#123456";
    fireEvent.input(input);
    const invoke = await saved();
    act(() => {
      keptHandler()({ payload: { ...KEPT, accent: "teal" } });
    });
    const after = screen.getByLabelText("Acento · Claro") as HTMLInputElement;
    expect(after).toBe(input);
    expect(after.value).toBe("#123456");
    fireEvent.change(after, { target: { value: "#123456" } });
    await waitFor(() =>
      expect((lastKept(invoke) as { light?: { accent?: string } })?.light?.accent).toBe("#123456"),
    );
  });

  it("a colour not being edited follows what another window saved", async () => {
    await painting();
    act(() => {
      keptHandler()({
        payload: { ...KEPT, colors: { light: { background: "#ABCDEF" } } },
      });
    });
    await waitFor(() =>
      expect((screen.getByLabelText("Fondo · Claro") as HTMLInputElement).value).toBe("#abcdef"),
    );
  });

  it("the cross and the reset give the plain value back to the inputs", async () => {
    const who = await painting();
    const plain = (screen.getByLabelText("Fondo · Claro") as HTMLInputElement).value;
    fireEvent.change(screen.getByLabelText("Fondo · Claro"), { target: { value: "#fafafa" } });
    fireEvent.change(screen.getByLabelText("Texto · Claro"), { target: { value: "#112233" } });
    await who.click(await screen.findByRole("button", { name: "Fondo: quitar tu color" }));
    await waitFor(() =>
      expect((screen.getByLabelText("Fondo · Claro") as HTMLInputElement).value).toBe(plain),
    );
    const plainText = (screen.getByLabelText("Texto · Claro") as HTMLInputElement).value;
    expect(plainText).toBe("#112233");
    await who.click(screen.getByRole("button", { name: "Restablecer los colores" }));
    await waitFor(() =>
      expect((screen.getByLabelText("Texto · Claro") as HTMLInputElement).value).not.toBe(
        "#112233",
      ),
    );
  });

  it("picking a preset accent shows the accent of that preset in the input", async () => {
    const who = await painting();
    fireEvent.change(screen.getByLabelText("Acento · Claro"), { target: { value: "#ff8800" } });
    await screen.findByRole("button", { name: "Acento: quitar tu color" });
    await who.click(screen.getByRole("radio", { name: "Verde azulado" }));
    await waitFor(() =>
      expect((screen.getByLabelText("Acento · Claro") as HTMLInputElement).value).toBe("#0f766e"),
    );
  });

  it("every colour input is described by what the colours are for", async () => {
    await painting();
    for (const token of ["Acento", "Fondo", "Texto", "Tarjeta", "Borde", "Resaltado"]) {
      expect(screen.getByLabelText(`${token} · Claro`)).toHaveAccessibleDescription(COLORS_WHY);
    }
  });
});

describe("the words of the preview", () => {
  afterEach(() => adopt("es"));

  it.each(languages.map((one) => one.code))("are the ones of the language, in %s", (code) => {
    adopt(code);
    const { container, rerender } = render(
      <Appearance kept={{ ...KEPT, density: "compact" }} change={vi.fn()} choices={null} />,
    );
    const said = (where: string) => container.querySelector(where)?.textContent;
    expect(said(".mock-card code")).toBe(t("previewCommit"));
    expect(said(".mock-card.lit .mock-head span")).toBe(`· ${t("previewNotes")}`);
    expect(said(".mock-card em")).toBe(t("previewAge", { minutes: 2 }));
    rerender(<Appearance kept={KEPT} change={vi.fn()} choices={null} />);
    expect(said(".mock-card code")).toBe(`${t("previewCommit")}\ngit push`);
    rerender(<Appearance kept={{ ...KEPT, density: "list" }} change={vi.fn()} choices={null} />);
    expect(said(".mock-row span")).toBe(t("previewCommit"));
    expect([...container.querySelectorAll(".mock-row em")].map((one) => one.textContent)).toEqual(
      [2, 4, 9, 15].map((minutes) => t("previewAge", { minutes })),
    );
  });
});

describe("the quality of the previews", () => {
  beforeEach(() => {
    adopt("es");
    vi.clearAllMocks();
  });

  it("shows medium by default and saves the quality that is chosen", async () => {
    const who = await opened();
    const invoke = await saved();
    const select = screen.getByRole("combobox", { name: "Calidad de las vistas previas" });
    expect(select).toHaveValue("medium");
    await who.selectOptions(select, "high");
    expect(invoke).toHaveBeenCalledWith("keep", {
      config: expect.objectContaining({ "thumb-quality": "high" }),
    });
  });

  it("shows the quality that was saved", () => {
    const kept: Kept = { ...KEPT, "thumb-quality": "low" };
    render(<Appearance kept={kept} change={vi.fn()} choices={null} />);
    expect(screen.getByRole("combobox", { name: "Calidad de las vistas previas" })).toHaveValue(
      "low",
    );
  });
});
