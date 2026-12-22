import { defineConfig } from "astro/config";
import { tokensCss } from "./src/lib/tokens.ts";

const TOKENS = "/__tokens.css";

export default defineConfig({
  // The only place that names the public host. Pending: the owner confirms it with W0-02.
  site: "https://invoicespan.ahmedzia.cc",
  trailingSlash: "always",
  redirects: { "/rules/": "/" },
  devToolbar: { enabled: false },
  // Keep CSS and scripts in their own files, so a strict Content-Security-Policy can be used.
  build: { inlineStylesheets: "never" },
  vite: {
    build: { assetsInlineLimit: 0 },
    plugins: [
      {
        name: "design-tokens",
        resolveId: (id) => (id === "virtual:tokens.css" ? TOKENS : undefined),
        load: (id) => (id === TOKENS ? tokensCss() : undefined),
      },
    ],
  },
});
