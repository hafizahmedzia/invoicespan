import { globSync } from "node:fs";
import { AxeBuilder } from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

const paths = globSync("**/*.html", { cwd: "dist" })
  .filter((file) => file !== "rules/index.html")
  .map((file) => `/${file.replace(/index\.html$/, "")}`);
const RULES = paths.filter((path) => path.startsWith("/rules/")).length;
const WCAG = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

// Every page is checked. Sharing one browser tab between some of them saves most of the time.
const PAGES_PER_TEST = 20;
const groups = Array.from({ length: Math.ceil(paths.length / PAGES_PER_TEST) }, (_, index) =>
  paths.slice(index * PAGES_PER_TEST, (index + 1) * PAGES_PER_TEST),
);

for (const group of groups) {
  test(`${group[0]} to ${group.at(-1)}: accessible, and everything fits`, async ({ page }) => {
    test.setTimeout(group.length * 10_000);
    const problems: string[] = [];
    page.on("pageerror", (error) => problems.push(error.message));
    page.on("console", (message) => message.type() === "error" && problems.push(message.text()));
    page.on("request", (request) => {
      if (new URL(request.url()).hostname !== "127.0.0.1") problems.push(request.url());
    });

    for (const path of group) {
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.goto(path);
      for (const colorScheme of ["light", "dark"] as const) {
        await page.emulateMedia({ colorScheme });
        // Legacy mode only leaves out frames, and the pages have none.
        const axe = new AxeBuilder({ page }).setLegacyMode().withTags(WCAG);
        const { violations } = await axe.analyze();
        expect(violations, `${path} ${colorScheme}`).toEqual([]);
      }

      // 320 px, then 200% text, then both: nothing may be cut off or scroll sideways.
      for (const [width, size] of [
        [320, "100%"],
        [1280, "200%"],
        [320, "200%"],
      ] as const) {
        await page.setViewportSize({ width, height: 800 });
        await page.evaluate((value) => (document.documentElement.style.fontSize = value), size);
        const cut = await page.evaluate(() =>
          [...document.querySelectorAll("body *")]
            .filter((element) => !element.closest(".skip"))
            .filter((element) => element.getBoundingClientRect().right > innerWidth + 0.5)
            .map((element) => element.outerHTML.slice(0, 80)),
        );
        expect(cut, `${path} at ${width}px, ${size} text`).toEqual([]);
      }
      expect(problems, path).toEqual([]);
    }
  });
}

test("the keyboard reaches everything, visibly and in order", async ({ page }) => {
  await page.goto("/");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("main")).toBeFocused();
  await page.keyboard.press("Tab");
  const search = page.getByLabel("Rule ID, field or word");
  await expect(search).toBeFocused();
  await expect(search).toHaveCSS("outline-style", "solid");

  await page.keyboard.type("br co 16");
  await expect(page.getByRole("status")).toHaveText(`1 of ${RULES} rules`);
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Clear" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "BR-CO-16" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL("/rules/br-co-16/");
});

test("search filters, explains an empty result, clears and can be linked", async ({ page }) => {
  await page.goto("/");
  const search = page.getByLabel("Rule ID, field or word");
  const rows = page.locator(".rules li:visible");
  await expect(rows).toHaveCount(RULES);

  await search.fill("BR-CO-99");
  await expect(rows).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "No explanation for this yet" })).toBeVisible();
  await page.getByRole("button", { name: "Clear" }).click();
  await expect(rows).toHaveCount(RULES);
  await expect(search).toBeFocused();

  await search.fill("BR-CO-16");
  await search.press("Enter");
  await expect(page).toHaveURL("/rules/br-co-16/");
  await page.getByRole("link", { name: "BT-112" }).first().click();
  await expect(page).toHaveURL("/?q=BT-112");
  await expect(rows.filter({ hasNotText: "BT-112" })).toHaveCount(0);
  await expect(rows.filter({ hasText: "BR-CO-16" })).toHaveCount(1);
});

test("a wrong address leads back to the rule", async ({ page }) => {
  expect((await page.goto("/rules/BR-CO-99/"))?.status()).toBe(404);
  await page.getByRole("link", { name: "Search for BR-CO-99" }).click();
  await expect(page).toHaveURL("/?q=BR-CO-99");

  // A Mac serves this file whatever the capitals; the public host answers with the 404 page.
  await page.route("**/rules/BR-CO-16/", async (route) => {
    const notFound = await route.fetch({ url: new URL("/404.html", page.url()).href });
    await route.fulfill({ response: notFound, status: 404 });
  });
  await page.goto("/rules/BR-CO-16/");
  await expect(page).toHaveURL("/rules/br-co-16/");
  await page.goto("/rules/");
  await expect(page).toHaveURL("/");
});

test("a rule ID that ends in a small letter is found and opened", async ({ page }) => {
  test.skip(!paths.includes("/rules/br-de-23-a/"), "needs the XRechnung rules in rules-pack");
  await page.goto("/");
  const search = page.getByLabel("Rule ID, field or word");
  const rows = page.locator(".rules li:visible");
  await search.fill("BR-DE-23");
  await expect(rows).toHaveCount(2);
  await search.fill("FATAL BR-DE-23-A");
  await expect(rows).toHaveCount(1);
  await search.press("Enter");
  await expect(page).toHaveURL("/rules/br-de-23-a/");
  await expect(page.getByRole("heading", { level: 1 })).toContainText("BR-DE-23-a");
  await expect(page.getByRole("heading", { name: "In UBL" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "In CII" })).toBeVisible();
});

test("a CII element name leads to the rules that fix it", async ({ page }) => {
  test.skip(!paths.includes("/rules/cii-sr-009/"), "needs the CII rules in rules-pack");
  await page.goto("/?q=ram:DuePayableAmount");
  await expect(page.locator(".rules li:visible").filter({ hasText: "BR-CO-16" })).toHaveCount(1);
});

test("a rule that differs between UBL and CII leads each reader to their part", async ({
  page,
}) => {
  test.skip(!paths.includes("/rules/cii-sr-009/"), "needs the CII rules in rules-pack");
  await page.goto("/rules/br-03/");
  const choices = page.getByRole("navigation", { name: "The explanation depends on" });
  await choices.getByRole("link", { name: /^CII: / }).click();
  await expect(page.getByRole("heading", { name: /^CII: / })).toBeInViewport();
  await expect(page.getByText("written as YYYYMMDD")).toBeVisible();
});

test("install commands can be copied", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/install/");
  await page.getByRole("button", { name: "Copy" }).first().click();
  await expect(page.getByRole("button", { name: "Copied" })).toBeVisible();
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(copied).toBe(await page.locator("pre").first().innerText());
  expect(copied).toMatch(/^cargo install /);
});

test.describe("without scripts", () => {
  test.use({ javaScriptEnabled: false });
  test("the full list and every link still work", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByLabel("Rule ID, field or word")).toBeHidden();
    await expect(page.locator(".rules li:visible")).toHaveCount(RULES);
    await page.getByRole("link", { name: "BR-CO-16" }).click();
    await expect(page.getByRole("heading", { level: 1 })).toContainText("BR-CO-16");
  });
});
