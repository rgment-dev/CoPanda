import { afterEach, describe, expect, it, vi } from "vitest";
import { wearSystem } from "../core";
import { sheet, themeOf } from "./sheet";

describe("the three ways of each theme", () => {
  it("light slate is the base, so with no choice it does not fall to dark or to violet", () => {
    const root = sheet.slice(sheet.indexOf(":root {"), sheet.indexOf("}"));
    expect(root).toContain("--panel: #f1f2f6");
    expect(root).toContain("color-scheme: light");
  });

  it.each(["violet", "slate"] as const)(
    "%s follows the system, and what is chosen wins over it both ways",
    (tone) => {
      const panel = (chosen: "light" | "dark" | null, system: "light" | "dark") =>
        themeOf({ tone, chosen, system })("--panel");
      const [light, dark] = [panel(null, "light"), panel(null, "dark")];
      expect(light).not.toBe(dark);
      expect(panel("light", "dark")).toBe(light);
      expect(panel("dark", "light")).toBe(dark);
      expect(panel("dark", "dark")).toBe(dark);
    },
  );

  it.each([
    [null, "light"],
    ["dark", "light"],
    [null, "dark"],
  ] as const)("violet has its own ground when %s is chosen on a %s system", (chosen, system) => {
    const panel = (tone: "violet" | "slate") => themeOf({ tone, chosen, system })("--panel");
    expect(panel("slate")).not.toBe(panel("violet"));
  });
});

describe("what each block of violet says", () => {
  const namesIn = (opens: string) => {
    const from = sheet.indexOf(opens);
    expect(from, opens).toBeGreaterThan(-1);
    const block = sheet.slice(from, sheet.indexOf("}", from));
    return [...block.matchAll(/\s(--[\w-]+):/g)].map((one) => one[1]).sort();
  };

  it.each([
    ["chosen", '\n:root[data-tone="violet"][data-theme="dark"] {'],
    ["the system", ':root[data-tone="violet"]:not([data-theme="light"]) {'],
  ])("dark %s says every colour that light violet says", (_, opens) => {
    expect(namesIn(opens)).toEqual(namesIn('\n:root[data-tone="violet"] {'));
  });
});

describe("the colours of the preview", () => {
  const read = [...new Set([...sheet.matchAll(/var\(--m-([a-z-]+)/g)].map((one) => one[1]))];

  it.each([
    ["light", "the base", "\n.preview {"],
    ["dark", "the system", ':root:not([data-theme="light"]) .preview {'],
    ["dark", "the chosen", ':root[data-theme="dark"] .preview {'],
  ])("takes every one it reads from the %s paint in %s block", (mode, _, opens) => {
    const from = sheet.indexOf(opens);
    expect(from).toBeGreaterThan(-1);
    const block = sheet.slice(from, sheet.indexOf("}", from));
    expect(read.length).toBeGreaterThan(0);
    expect(read.filter((name) => !block.includes(`--m-${name}: var(--${mode}-${name});`))).toEqual(
      [],
    );
  });
});

describe("the measures of each system", () => {
  const root = document.documentElement;

  afterEach(() => {
    vi.restoreAllMocks();
    delete root.dataset.system;
  });

  it.each([
    ["Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15", "mac"],
    ["Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36", undefined],
  ])("%s", (agent, system) => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
    wearSystem();
    expect(root.dataset.system).toBe(system);
  });

  it("a Mac has its own sizes in the sheet and the same corners", () => {
    const from = sheet.indexOf(':root[data-system="mac"] {');
    expect(from).toBeGreaterThan(-1);
    const block = sheet.slice(from, sheet.indexOf("}", from));
    expect(block).toContain("--fs-body: 13px");
    expect(block).not.toContain("--r-");
  });
});

describe("the preview in high contrast", () => {
  it("does not take the margins of the main button, which is strong too", () => {
    expect(sheet).toContain(".shell button.strong {");
    expect(sheet).not.toMatch(/\.shell \.strong\b/);
  });
});
