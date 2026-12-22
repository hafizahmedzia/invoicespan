import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "tests",
  testMatch: "*.spec.ts",
  fullyParallel: true,
  forbidOnly: true,
  reporter: "line",
  use: { baseURL: "http://127.0.0.1:4329" },
  webServer: {
    // Astro's lock file holds a process ID that means nothing in the next container.
    command: "npx astro preview --host 127.0.0.1 --port 4329 --ignore-lock",
    url: "http://127.0.0.1:4329/",
    reuseExistingServer: false,
  },
});
