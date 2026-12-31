import type { Accents, Paint } from "../core";

const paint = (
  id: string,
  light: string,
  dark: string,
  lightSelected: string,
  darkSelected: string,
): Paint => ({ id, light, dark, lightSelected, darkSelected });

export const ACCENTS: Accents = {
  violet: [
    paint("indigo", "#5B4BDB", "#A5A1FF", "#E4E4FC", "#2A2650"),
    paint("teal", "#0F766E", "#5EEAD4", "#D1F4EF", "#1E393D"),
  ],
  slate: [
    paint("indigo", "#4F46E5", "#A5B4FC", "#E5EBFF", "#272C4E"),
    paint("teal", "#0F766E", "#5EEAD4", "#D1F4EF", "#1C393B"),
  ],
  strong: [
    paint("indigo", "#4F46E5", "#A5B4FC", "#E9E9FB", "#282C46"),
    paint("teal", "#0F766E", "#5EEAD4", "#DFF3F0", "#1E3639"),
  ],
};

type Preset = {
  tone: string;
  accent: string;
  mode: string;
  own: object;
  worn: Record<string, string>;
};

export function fixtureAccents(seen: Preset[]): Omit<Accents, "strong"> {
  const of = (tone: string) => {
    const plain = seen.filter((one) => one.tone === tone && Object.keys(one.own).length === 0);
    const at = (id: string, mode: string) =>
      plain.find((one) => one.accent === id && one.mode === mode) as Preset;
    return [...new Set(plain.map((one) => one.accent))].map((id) =>
      paint(
        id,
        at(id, "light").worn.accent,
        at(id, "dark").worn.accent,
        at(id, "light").worn.selected,
        at(id, "dark").worn.selected,
      ),
    );
  };
  return { violet: of("violet"), slate: of("slate") };
}
