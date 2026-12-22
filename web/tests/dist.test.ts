// Checks the built files as a visitor or a search engine gets them.
import assert from "node:assert/strict";
import { existsSync, globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { it } from "node:test";
import { readmeTag } from "../src/lib/readme.ts";
import { readRepoFile, readRepoFolder } from "../src/lib/repo.ts";

const SITE = "https://invoicespan.ahmedzia.cc";
const pages = globSync("**/*.html", { cwd: "dist" }).map((file) => ({
  file,
  path: `/${file.replace(/index\.html$/, "")}`,
  html: readFileSync(join("dist", file), "utf8"),
}));
const content = pages.filter(({ path }) => path !== "/404.html" && path !== "/rules/");

const decode = (value: string) =>
  value
    .replaceAll("&quot;", '"')
    .replaceAll("&#34;", '"')
    .replaceAll("&#39;", "'")
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&#38;", "&")
    .replaceAll("&amp;", "&");
const one = (html: string, pattern: RegExp) => decode(html.match(pattern)?.[1] ?? "");

it("has exactly one page for every rule ID in the TOML files", () => {
  // Counted without the site's own loader, so a loader mistake cannot hide.
  const ids = new Set(
    readRepoFolder("rules-pack/explanations", ".toml").flatMap(({ text }) =>
      [...text.matchAll(/^\[rule\."(.+)"\]$/gm)].map(([, id]) => id!.toLowerCase()),
    ),
  );
  const built = pages.map(({ path }) => path.match(/^\/rules\/(.+)\/$/)?.[1]).filter(Boolean);
  assert.ok(ids.size > 0);
  assert.deepEqual(built.sort(), [...ids].sort());
  console.log(`${built.length} rule pages for ${ids.size} rule IDs`);
});

it("reads every rules file there is, in both formats", () => {
  // Found without readRepoFolder: by looking on the disk, and as ispan itself lists them.
  const read = ["explanations", "bt-map"]
    .flatMap((folder) => readRepoFolder(`rules-pack/${folder}`, ".toml"))
    .map(({ name }) => name)
    .sort();
  const onDisk = globSync("../rules-pack/{explanations,bt-map}/**/*.toml").map((file) =>
    file.replace("../", ""),
  );
  const profiles = readFileSync("../rules-pack/profiles.toml", "utf8");
  const used = [...profiles.matchAll(/^(?:explanations|bt_map) = "(.+)"$/gm)].map(
    ([, file]) => `rules-pack/${file}`,
  );
  assert.deepEqual(read, onDisk.sort());
  assert.deepEqual(read, used.sort());
});

it("shows every sentence of the TOML files unchanged, each fix under its own format", () => {
  const count = { UBL: 0, CII: 0 };
  for (const { name, text } of readRepoFolder("rules-pack/explanations", ".toml")) {
    const format = name.includes("/cii/") ? "CII" : "UBL";
    for (const block of text.split(/^\[rule\."/m).slice(1)) {
      const id = block.slice(0, block.indexOf('"'));
      const page = pages.find(({ path }) => path === `/rules/${id.toLowerCase()}/`)!;
      const words = decode(page.html.replace(/<[^>]+>/g, "")).replace(/\s+/g, " ");
      for (const [, sentence] of block.matchAll(/^(?:title|why|fix) = "(.+)"$/gm)) {
        assert.ok(words.includes(sentence!), `${id}: ${sentence}`);
      }
      const fix = block.match(/^fix = "(.+)"$/m)![1]!;
      const labels = [...page.html.matchAll(/<h[34][^>]*>(In [^<]+)<\/h[34]>\s*<p>(.*?)<\/p>/gs)]
        .filter(([, , shown]) => decode(shown!.replace(/<[^>]+>/g, "")).trim() === fix)
        .map(([, label]) => label!);
      assert.ok(
        labels.some((label) => label.includes(format)),
        `${name}: the fix of ${id} is not labelled ${format}`,
      );
      const foreign = format === "CII" ? /\b(?:cac|cbc):/ : /\b(?:ram|rsm|udt|qdt):/;
      assert.doesNotMatch(fix, foreign, `${name}: ${id} names elements of the other format`);
      count[format] += 1;
    }
  }
  console.log(`${count.UBL} UBL and ${count.CII} CII explanations shown`);
});

it("has no broken internal links or files", () => {
  let checked = 0;
  for (const { path, html } of pages) {
    for (const [, raw] of html.matchAll(/\s(?:href|src)="([^"]+)"/g)) {
      const url = new URL(decode(raw!), SITE + path);
      if (url.origin !== SITE) continue;
      const target = url.pathname.endsWith("/") ? `${url.pathname}index.html` : url.pathname;
      assert.ok(existsSync(join("dist", target)), `${path} links to ${url.pathname}`);
      if (url.hash) {
        const linked = readFileSync(join("dist", target), "utf8");
        assert.ok(linked.includes(`id="${url.hash.slice(1)}"`), `${path} links to ${url.hash}`);
      }
      checked += 1;
    }
  }
  console.log(`${checked} internal links and files on ${pages.length} pages`);
});

it("links to files of the repository that exist in the version it installs", () => {
  const readme = readRepoFile("README.md");
  const tag = readmeTag(readme);
  const links = new Set(
    pages.flatMap(({ html }) =>
      [...html.matchAll(/href="https:\/\/github\.com\/hafizahmedzia\/invoicespan([^"]*)"/g)].map(
        ([, path]) => path!,
      ),
    ),
  );
  let files = 0;
  for (const link of links) {
    if (link === "" || /^\/issues\/new\?template=problem\.yml(&amp;title=[\w%.-]+)?$/.test(link))
      continue;
    if (link === `/releases/tag/${tag}`) continue;
    const [, version, path] = link.match(/^\/(?:blob|tree)\/([^/]+)\/(.+)$/) ?? [];
    assert.ok(path && version === tag, `${link} is not a file of version ${tag}`);
    assert.ok(existsSync(join("..", path)), `${path} is not in the repository`);
    files += 1;
  }
  assert.ok(files >= 3);
});

it("sends no address to other sites, and has the license of each font", () => {
  for (const { path, html } of pages) {
    if (path === "/rules/") continue;
    assert.match(html, /<meta name="referrer" content="no-referrer">/, path);
    assert.ok(html.includes('href="/licenses.txt"'), path);
  }
  const licenses = readFileSync("dist/licenses.txt", "utf8");
  assert.equal(licenses.match(/SIL OPEN FONT LICENSE Version 1\.1/g)?.length, 2);
  for (const font of globSync("dist/**/*.woff2")) {
    assert.ok(licenses.includes(font.match(/bricolage-grotesque|jetbrains-mono/)![0]), font);
  }
});

it("shows no empty panel", () => {
  for (const { path, html } of pages) {
    assert.doesNotMatch(html, /<div class="(?:column|band|sheet)">\s*<\/div>/, path);
  }
});

it("loads nothing from other sites", () => {
  for (const { path, html } of pages) {
    const loaded = html.matchAll(/<(?:script|img|iframe|link)\b[^>]*\s(?:src|href)="([^"]+)"/g);
    for (const [tag, url] of loaded) {
      if (tag.includes('rel="canonical"')) continue;
      assert.match(url!, /^\/(?!\/)/, `${path}: ${tag}`);
    }
  }
  for (const file of globSync("**/*.css", { cwd: "dist" })) {
    assert.doesNotMatch(readFileSync(join("dist", file), "utf8"), /url\(["']?(?:https?:)?\/\//);
  }
});

it("has nothing that the security headers of the host would block", () => {
  const headers = readFileSync("dist/_headers", "utf8");
  const policy = headers.match(/^ {2}Content-Security-Policy: (.+)$/m)![1]!;
  assert.match(policy, /default-src 'none'/);
  assert.doesNotMatch(policy, /unsafe|\*|https?:/);
  for (const { path, html } of pages) {
    assert.doesNotMatch(
      html,
      /<style|\sstyle="|\son[a-z]+="|(?:src|href)="(?:data|javascript):/,
      path,
    );
    for (const [script] of html.matchAll(/<script\b[^>]*>/g)) assert.match(script, /\ssrc="/, path);
  }
});

it("gives search engines a unique title, a description and a canonical address", () => {
  const titles = new Set<string>();
  const descriptions = new Set<string>();
  for (const { path, html } of content) {
    const title = one(html, /<title>([^<]+)<\/title>/);
    const description = one(html, /<meta name="description" content="([^"]+)"/);
    assert.ok(title.endsWith("| InvoiceSpan") && !titles.has(title), `${path}: ${title}`);
    assert.ok(description.length > 40 && !descriptions.has(description), path);
    assert.equal(one(html, /<link rel="canonical" href="([^"]+)"/), SITE + path);
    assert.equal(html.match(/<h1[ >]/g)?.length, 1, `${path} needs one h1`);
    titles.add(title);
    descriptions.add(description);
  }
  assert.match(pages.find(({ path }) => path === "/404.html")!.html, /name="robots"[^>]*noindex/);
});

it("lists exactly the content pages in the sitemap", () => {
  const sitemap = readFileSync("dist/sitemap.xml", "utf8");
  const listed = [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map(([, url]) => url);
  assert.deepEqual(listed.sort(), content.map(({ path }) => SITE + path).sort());
  assert.match(readFileSync("dist/robots.txt", "utf8"), new RegExp(`Sitemap: ${SITE}/sitemap.xml`));
});
