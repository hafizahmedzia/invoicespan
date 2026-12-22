import { readRepoFile } from "./repo.ts";

type Values = Record<string, string | number>;

interface Tokens {
  color: { light: Record<string, string>; dark: Record<string, string> };
  typography: { family: Values; size: Values; weight: Values };
  space: Values;
  radius: Values;
  layout: Values;
}

export function tokens(): Tokens {
  return JSON.parse(readRepoFile("design.tokens.json")) as Tokens;
}

function variables(prefix: string, values: Values): string {
  const kebab = (name: string) => name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
  return Object.entries(values)
    .map(([name, value]) => `--${prefix}-${kebab(name)}:${value};`)
    .join("");
}

/** The approved values in design.tokens.json as CSS variables, for both colour schemes. */
export function tokensCss(): string {
  const { color, typography, space, radius, layout } = tokens();
  const shared = [
    variables("font", typography.family),
    variables("size", typography.size),
    variables("weight", typography.weight),
    variables("space", space),
    variables("radius", radius),
    variables("layout", layout),
  ].join("");
  return [
    `:root{color-scheme:light dark;${shared}${variables("color", color.light)}}`,
    `@media (prefers-color-scheme:dark){:root{${variables("color", color.dark)}}}`,
  ].join("\n");
}
