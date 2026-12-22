import { readFileSync } from "node:fs";

// The fonts are copied into the site, and their license asks for its text to go with them.
const FONTS = ["atkinson-hyperlegible-next", "atkinson-hyperlegible-mono"];

export function GET() {
  const texts = FONTS.map((name) => {
    const text = readFileSync(`node_modules/@fontsource-variable/${name}/LICENSE`, "utf8");
    if (!text.includes("SIL OPEN FONT LICENSE Version 1.1"))
      throw new Error(`${name}: no OFL text`);
    return `${name}, unchanged, from @fontsource-variable/${name}\n\n${text.trim()}\n`;
  });
  return new Response(`Fonts on this site\n\n${texts.join(`\n${"-".repeat(72)}\n\n`)}`);
}
