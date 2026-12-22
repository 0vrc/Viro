import { describe, expect, test } from "vitest";
import { OPTIONS } from "../lib/appearance";
import css from "./tokens.css?raw";

type Colours = Record<string, string>;
const THEMES = ["light", "dark"] as const;

/** Every `--c-name: light-dark(#light, #dark)` in a piece of the file. */
function pairs(text: string, theme: (typeof THEMES)[number]): Colours {
  const found = text.matchAll(/--c-([a-z0-9-]+): light-dark\((#[0-9a-f]{6}), (#[0-9a-f]{6})\);/g);
  return Object.fromEntries(
    [...found].map(([, name = "", light = "", dark = ""]): [string, string] => [name, theme === "light" ? light : dark]),
  );
}

const accents: Colours = Object.fromEntries(
  [...css.matchAll(/\[data-accent="(\w+)"\] \{([^}]*)\}/g)].map(([, name = "", body = ""]): [string, string] => [name, body]),
);
const shared = css.slice(0, css.indexOf("[data-accent="));
const glassAlpha = Math.min(...[...css.matchAll(/--glass-alpha: (\d+)%/g)].map(([, percent]) => Number(percent) / 100));
const selection = Number(/--color-selection: .*var\(--c-active\) (\d+)%/.exec(css)?.[1]) / 100;

/** The sidebar lies straight on the glass of Windows. Measured on Windows 11, with the hue that is hardest to read on. */
const MATERIAL = { light: ["#f4f1f9", "#dcd6e7", "#eccdec"], dark: ["#211f25", "#0f0323", "#00005b"] };

const channels = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
const mix = (top: string, share: number, under: string) => {
  const below = channels(under);
  const mixed = channels(top).map((value, index) => Math.round(value * share + (below[index] ?? 0) * (1 - share)));
  return `#${mixed.map((value) => value.toString(16).padStart(2, "0")).join("")}`;
};
const luminance = (hex: string) => {
  const [red = 0, green = 0, blue = 0] = channels(hex).map((value) => {
    const share = value / 255;
    return share <= 0.04045 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};
const contrast = (one: string, other: string) => {
  const [a, b] = [luminance(one), luminance(other)];
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
};

test("Settings offers exactly the accents that have colours", () => {
  expect(Object.keys(accents).sort()).toEqual([...OPTIONS.accent].sort());
});

describe.each(THEMES)("%s", (theme) => {
  test.each(Object.keys(accents))("%s is readable everywhere", (accent) => {
    const colour = { ...pairs(shared, theme), ...pairs(accents[accent] ?? "", theme) };
    const of = (name: string) => colour[name] ?? "missing";
    // A panel floats over a page that is about one third text once it is blurred.
    const page = mix(of("primary"), 0.35, of("canvas"));
    const surfaces: Colours = {
      ...Object.fromEntries(["chrome", "canvas", "panel", "raised", "hover", "glass"].map((name) => [name, of(name)])),
      ...Object.fromEntries(MATERIAL[theme].map((hex) => [`material ${hex}`, hex])),
      "glass over text": mix(of("glass"), glassAlpha, page),
      "selected on the page": mix(of("active"), selection, of("canvas")),
      "selected in a group": mix(of("active"), selection, of("panel")),
    };
    const weakOn = (surface: string, hex: string, names: string[], least = 4.5) =>
      names.flatMap((name) => {
        const ratio = contrast(of(name), hex);
        return ratio >= least ? [] : [`${name} on ${surface} has ${ratio.toFixed(2)}`];
      });
    const weak = Object.entries(surfaces).flatMap(([surface, hex]) => [
      ...weakOn(surface, hex, ["primary", "secondary", "tertiary", "active", "danger", "warn", "good"]),
      ...weakOn(surface, hex, ["control"], 3),
    ]);
    // The current page in the sidebar: its name and number, and its icon.
    for (const hex of MATERIAL[theme]) {
      const current = mix(of("active"), selection, hex);
      weak.push(...weakOn(`the current page over ${hex}`, current, ["primary", "secondary"]));
      weak.push(...weakOn(`the current page over ${hex}`, current, ["active"], 3));
    }
    const fills = [["on-accent", "accent"], ["on-accent", "accent-2"], ["on-danger", "danger-fill"]] as const;
    weak.push(...fills.flatMap(([text, fill]) =>
      contrast(of(text), of(fill)) >= 4.5 ? [] : [`${text} on ${fill} has ${contrast(of(text), of(fill)).toFixed(2)}`],
    ));
    for (const under of ["canvas", "panel"]) {
      if (contrast(of("accent"), of(under)) < 3) {
        weak.push(`the accent does not stand out from the ${under}`);
      }
    }
    expect(weak).toEqual([]);
  });
});
