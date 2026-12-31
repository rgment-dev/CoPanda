import { readFileSync } from "node:fs";
import type { Tone } from "../core";

export const sheet = readFileSync("src/index.css", "utf8").replaceAll("\r\n", "\n");

const DARK_SYSTEM = "@media (prefers-color-scheme: dark)";

type Block = { media: string | null; selector: string; said: Map<string, string> };

function blocksOf(css: string): Block[] {
  const blocks: Block[] = [];
  const open: string[] = [];
  let from = 0;
  const bare = css.replace(/\/\*[\s\S]*?\*\//g, "");
  for (const brace of bare.matchAll(/[{}](?=(?:[^"]*"[^"]*")*[^"]*$)/g)) {
    const text = bare.slice(from, brace.index);
    from = brace.index + 1;
    if (brace[0] === "{") {
      open.push(text.trim());
      continue;
    }
    const selector = open.pop() as string;
    const said = new Map(
      [...text.matchAll(/(?:^|;)\s*([\w-]+)\s*:\s*((?:"[^"]*"|[^;"])+)/g)].map(
        ([, name, value]) => [name, value.trim()] as const,
      ),
    );
    if (selector.startsWith(":root")) blocks.push({ media: open.at(-1) ?? null, selector, said });
  }
  return blocks;
}

const ROOT = blocksOf(sheet);

export type Worn = { tone: Tone; chosen: "light" | "dark" | null; system: "light" | "dark" };

function weight(selector: string, worn: Worn): number | null {
  const wears: Record<string, string | null> = {
    "data-tone": worn.tone,
    "data-theme": worn.chosen,
    "data-system": null,
  };
  let weighs = 1;
  const rest = selector
    .slice(":root".length)
    .replace(/(:not\()?\[([\w-]+)="(\w+)"\]\)?/g, (_, not, name, value) => {
      weighs = (wears[name] === value) === !not ? weighs + 1 : Number.NaN;
      return "";
    });
  return rest === "" && !Number.isNaN(weighs) ? weighs : null;
}

export function themeOf(worn: Worn) {
  const applying = ROOT.flatMap((block, at) => {
    if (block.media !== null && !(block.media === DARK_SYSTEM && worn.system === "dark")) return [];
    const weighs = weight(block.selector, worn);
    return weighs === null ? [] : [{ weighs, at, said: block.said }];
  }).sort((a, b) => a.weighs - b.weighs || a.at - b.at);
  const said = new Map(applying.flatMap((one) => [...one.said]));
  return (name: string): string => {
    const value = said.get(name);
    if (value === undefined) throw new Error(`${name} is not said for ${worn.tone} ${worn.chosen}`);
    return value;
  };
}

const PLACES = [
  ["light", "light", null, "light"],
  ["dark chosen", "dark", "dark", "light"],
  ["dark from the system", "dark", null, "dark"],
] as const;

export const THEMES = (["violet", "slate"] as const).flatMap((tone) =>
  PLACES.map(([place, mode, chosen, system]) => ({
    name: `${tone} ${place}`,
    tone,
    mode,
    worn: { tone, chosen, system } as Worn,
  })),
);
