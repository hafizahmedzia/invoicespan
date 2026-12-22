import { globSync, readFileSync } from "node:fs";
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
  await expect(page.getByRole("button", { name: "Search" })).toBeFocused();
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

test("what somebody types stays in this browser", async ({ page }) => {
  const sent: string[] = [];
  const referrers: string[] = [];
  page.on("request", async (request) => {
    const headers = await request.allHeaders();
    sent.push(request.url(), JSON.stringify(headers));
    referrers.push(headers.referer ?? "");
  });
  await page.goto("/");
  const search = page.getByLabel("Rule ID, field or word");
  await search.fill("ReviewCanary BR-CO-16");
  await expect(page.locator(".rules li:visible")).toHaveCount(1);
  await expect(page).toHaveURL("/");
  await page.reload();
  await expect(search).toHaveValue("ReviewCanary BR-CO-16");
  await search.press("Enter");
  await expect(page).toHaveURL("/rules/br-co-16/");
  await page.goBack();
  await expect(search).toHaveValue("ReviewCanary BR-CO-16");
  await search.fill("bt 115");
  await expect(page).toHaveURL("/?q=BT-115");
  // An old link with other words: they leave the address at once.
  await page.goto("/install/");
  await page.goto("/?q=amount+due");
  await expect(search).toHaveValue("amount due");
  await expect(page).toHaveURL("/");
  expect(sent.filter((text) => text.includes("ReviewCanary"))).toEqual([]);
  // A font names the style sheet that asks for it. No request names the page.
  expect(referrers.filter((from) => from && !/\/_astro\/[\w.-]+\.css$/.test(from))).toEqual([]);
});

test("a rule with several causes does not name one of them for all", async ({ page }) => {
  await page.goto("/rules/br-03/");
  const heading = page.getByRole("heading", { level: 1 });
  await expect(heading).toHaveText("BR-03 The cause depends on your invoice");
  await page.goto("/?q=BR-03");
  const row = page.locator(".rules li:visible");
  await expect(row).toContainText("UBL: Issue date (BT-2) is missing");
  await expect(row).toContainText("CII: Issue date (BT-2) is missing or not in format 102");
});

test("a wrong address leads back to the rule", async ({ page }) => {
  expect((await page.goto("/rules/BR-CO-99/"))?.status()).toBe(404);
  await page.getByRole("link", { name: "Search for BR-CO-99" }).click();
  await expect(page.getByLabel("Rule ID, field or word")).toHaveValue("BR-CO-99");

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

test("everything works under the security headers of the host", async ({ page }) => {
  // The preview server does not send them, so they are added to each page here.
  const [, rules] = readFileSync("dist/_headers", "utf8").match(/^\/\*\n((?: {2}.+\n)+)/m)!;
  const headers = Object.fromEntries(
    rules!
      .trim()
      .split("\n")
      .map((line) => {
        const [name, ...value] = line.trim().split(": ");
        return [name!.toLowerCase(), value.join(": ")];
      }),
  );
  expect(Object.keys(headers)).toContain("content-security-policy");
  await page.route("**/*", async (route) => {
    if (route.request().resourceType() !== "document") return route.continue();
    const response = await route.fetch({ maxRedirects: 0 });
    await route.fulfill({ response, headers: { ...response.headers(), ...headers } });
  });
  const problems: string[] = [];
  page.on("pageerror", (error) => problems.push(error.message));
  page.on("console", (message) => message.type() === "error" && problems.push(message.text()));

  for (const path of ["/install/", "/privacy/", "/404.html", "/rules/br-co-16/", "/"]) {
    await page.goto(path);
    await expect(page.getByRole("heading", { level: 1 })).toHaveCSS("font-family", /Bricolage/);
    await page.evaluate(() => document.fonts.ready.then(() => undefined));
  }
  await page.getByLabel("Rule ID, field or word").fill("BR-CO-16");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL("/rules/br-co-16/");
  // A bad header would show up here too: the browser reports what it cannot read.
  expect(problems).toEqual([]);
});

test("install commands can be copied", async ({ page, context, browserName }) => {
  if (browserName === "chromium") await context.grantPermissions(["clipboard-write"]);
  await page.goto("/install/");
  await page.getByRole("button", { name: "Copy" }).first().click();
  await expect(page.getByRole("button", { name: "Copied" })).toBeVisible();
  const command = await page.locator("pre").first().innerText();
  // Paste it, as a person does: Firefox lets no page read the clipboard.
  await page.goto("/");
  await page.getByLabel("Rule ID, field or word").focus();
  await page.keyboard.press("ControlOrMeta+v");
  await expect(page.getByLabel("Rule ID, field or word")).toHaveValue(command);
  expect(command).toMatch(/^git clone /);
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
