import type { APIRoute } from "astro";
import { tokens } from "../lib/tokens.ts";

// A placeholder in the approved colours until there is a logo: one highlighted line of an invoice.
export const GET: APIRoute = () => {
  const { primaryContainer, onPrimaryContainer } = tokens().color.light;
  return new Response(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">` +
      `<rect width="32" height="32" rx="6" fill="${primaryContainer}"/>` +
      `<path d="M8 11h16M8 21h9" stroke="${onPrimaryContainer}" stroke-width="4"/></svg>`,
  );
};
