import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, it } from "node:test";
import { readmeCommand } from "../src/lib/readme.ts";
import { readRepoFile } from "../src/lib/repo.ts";
import { allRules, buildRules, relatedRules, targetName } from "../src/lib/rules.ts";
import { search } from "../src/lib/search.ts";
import { names, segments } from "../src/lib/text.ts";

const header = (version: string, profile = "peppol") =>
  `schema = 1\nprofile = "${profile}"\nversion = "${version}"\n`;
const entry = (id: string, why = "Why.") =>
  `[rule."${id}"]\nstylesheet = "CEN"\ntitle = "Title (BT-1)"\nwhy = "${why}"\nfix = "Fix."\nreviewed = "2026-12-15"\n`;
const file = (name: string, text: string) => ({ name, text });
const explain = (text: string, name = "explain.toml") => file(name, text);
const map = (text: string, name = "map.toml") => file(name, text);

const GOOD = header("1.0") + entry("BR-1");
const GOOD_MAP = header("1.0") + '[rule]\n"BR-1" = ["BT-1", "BG-2"]\n';

describe("rules", () => {
  it("joins the two files", () => {
    const [rule, ...rest] = buildRules([explain(GOOD)], [map(GOOD_MAP)]);
    assert.equal(rest.length, 0);
    assert.equal(rule?.slug, "br-1");
    assert.deepEqual(rule?.explanations[0].terms, ["BT-1", "BG-2"]);
  });

  it("accepts text of exactly the longest length", () => {
    buildRules([explain(GOOD.replace("Why.", "x".repeat(200)))], [map(GOOD_MAP)]);
  });

  const broken: [string, string, string, RegExp][] = [
    ["invalid TOML", GOOD + "x =", GOOD_MAP, /explain\.toml/],
    ["a rule given twice", GOOD + entry("BR-1"), GOOD_MAP, /explain\.toml/],
    ["another schema", GOOD.replace("schema = 1", "schema = 2"), GOOD_MAP, /explain\.toml/],
    ["an unknown profile", GOOD.replace("peppol", "other"), GOOD_MAP, /explain\.toml/],
    ["an unknown field", GOOD + 'note = "x"\n', GOOD_MAP, /explain\.toml.*note/s],
    ["a missing field", GOOD.replace('fix = "Fix."\n', ""), GOOD_MAP, /explain\.toml.*fix/s],
    ["an empty field", GOOD.replace("Why.", ""), GOOD_MAP, /explain\.toml.*why/s],
    ["an untrimmed field", GOOD.replace("Why.", " Why."), GOOD_MAP, /explain\.toml.*why/s],
    ["a line break", GOOD.replace("Why.", "Why\\nnot."), GOOD_MAP, /explain\.toml.*why/s],
    [
      "a character outside ASCII",
      GOOD.replace("Why.", "Wh\u00e9."),
      GOOD_MAP,
      /explain\.toml.*why/s,
    ],
    ["a title over 80 characters", GOOD.replace("Title", "x".repeat(75)), GOOD_MAP, /title/],
    ["a reason over 200 characters", GOOD.replace("Why.", "x".repeat(201)), GOOD_MAP, /why/],
    ["an impossible date", GOOD.replace("12-15", "02-30"), GOOD_MAP, /explain\.toml.*reviewed/s],
    ["a bad rule ID", GOOD.replace("BR-1", "br/1"), GOOD_MAP, /explain\.toml/],
    ["no rules", header("1.0") + "[rule]\n", GOOD_MAP, /explain\.toml/],
    ["a bad BT number", GOOD, GOOD_MAP.replace("BT-1", "BT-01"), /map\.toml/],
    ["a repeated BT number", GOOD, GOOD_MAP.replace("BG-2", "BT-1"), /map\.toml/],
    ["a rule missing from the map", GOOD + entry("BR-2"), GOOD_MAP, /BR-2.*map\.toml/],
    ["a rule only in the map", GOOD, GOOD_MAP + '"BR-2" = []\n', /map\.toml.*BR-2/],
    ["a map for another version", GOOD, GOOD_MAP.replace("1.0", "1.1"), /map\.toml.*peppol 1\.1/],
  ];
  for (const [what, explanations, terms, message] of broken) {
    it(`rejects ${what}`, () => {
      assert.throws(() => buildRules([explain(explanations)], [map(terms)]), message);
    });
  }

  it("rejects a missing map, no files, and one version described twice", () => {
    assert.throws(() => buildRules([explain(GOOD)], []), /explain\.toml.*no BT map/);
    assert.throws(() => buildRules([], []), /no explanation files/);
    assert.throws(
      () => buildRules([explain(GOOD), explain(GOOD, "copy.toml")], [map(GOOD_MAP)]),
      /copy\.toml and explain\.toml/,
    );
  });

  it("keeps one page per rule across versions and profiles", () => {
    const versions = [
      { version: "3.0.9", profile: "peppol", why: "Same." },
      { version: "3.0.22", profile: "peppol", why: "Same." },
      { version: "3.1.0", profile: "peppol", why: "New." },
      { version: "3.0.2", profile: "xrechnung", why: "Same." },
    ];
    const rules = buildRules(
      versions.map(({ version, profile, why }, i) =>
        explain(header(version, profile) + entry("BR-1", why), `e${i}`),
      ),
      versions.map(({ version, profile }, i) =>
        map(header(version, profile) + '[rule]\n"BR-1" = ["BT-1"]\n', `m${i}`),
      ),
    );
    assert.equal(rules.length, 1);
    assert.deepEqual(
      rules[0]?.explanations.map(({ why, targets }) => [why, targets.map(targetName)]),
      [
        ["New.", ["Peppol BIS Billing 3.1.0"]],
        ["Same.", ["Peppol BIS Billing 3.0.22", "Peppol BIS Billing 3.0.9", "XRechnung 3.0.2"]],
      ],
    );
  });

  it("lists rules that share a field, closest first", () => {
    const rules = buildRules(
      [explain(header("1.0") + ["BR-1", "BR-2", "BR-3", "BR-4"].map((id) => entry(id)).join(""))],
      [
        map(
          `${header("1.0")}[rule]\n"BR-1" = ["BT-1", "BT-2"]\n"BR-2" = ["BT-1"]\n` +
            '"BR-3" = ["BT-2", "BT-1"]\n"BR-4" = []\n',
        ),
      ],
    );
    assert.deepEqual(
      relatedRules(rules[0]!, rules).map(({ id }) => id),
      ["BR-3", "BR-2"],
    );
  });
});

describe("text", () => {
  it("marks XML names and never changes the words", () => {
    for (const { explanations } of allRules()) {
      for (const { why, fix } of explanations) {
        for (const sentence of [why, fix]) {
          assert.equal(
            segments(sentence)
              .map(({ text }) => text)
              .join(""),
            sentence,
          );
        }
      }
    }
    const code = (sentence: string) =>
      segments(sentence)
        .filter((segment) => segment.code)
        .map(({ text }) => text);
    assert.deepEqual(code("Set cbc:ProfileID to urn:fdc:peppol.eu:2017:01:1.0, the ID."), [
      "cbc:ProfileID",
      "urn:fdc:peppol.eu:2017:01:1.0",
    ]);
    assert.deepEqual(code("Add cac:Item/cac:TaxScheme with its schemeID."), [
      "cac:Item/cac:TaxScheme",
      "schemeID",
    ]);
  });

  it("knows which fields a title names", () => {
    assert.ok(names("Amount due (BT-115) is wrong", "BT-115"));
    assert.ok(!names("Amount due (BT-115) is wrong", "BT-11"));
  });
});

describe("search", () => {
  // Fixed examples, so new rules in rules-pack cannot break these tests.
  const rules = [
    { id: "BR-CO-16", terms: ["BT-115", "BT-112"], text: "Amount due does not match" },
    { id: "BR-CL-14", terms: ["BT-40"], text: "Country code is not a valid code" },
    { id: "PEPPOL-EN16931-R120", terms: ["BT-131"], text: "Line net amount does not match" },
  ];
  const ids = (query: string) => search(rules, query).map(({ id }) => id);

  it("finds an ID in any spelling, and inside a pasted report line", () => {
    for (const query of ["BR-CO-16", "br-co-16", "br co 16", "brco16", " BR-CO-16 "]) {
      assert.deepEqual(ids(query), ["BR-CO-16"], query);
    }
    assert.deepEqual(ids("FATAL  BR-CO-16  BT-115,BT-112  /Invoice"), ["BR-CO-16"]);
    assert.deepEqual(ids("r120"), ["PEPPOL-EN16931-R120"]);
  });

  it("finds fields and words, and admits when there is nothing", () => {
    assert.deepEqual(ids("BT-115"), ["BR-CO-16"]);
    assert.deepEqual(ids("code country"), ["BR-CL-14"]);
    assert.deepEqual(ids("amount match"), ["BR-CO-16", "PEPPOL-EN16931-R120"]);
    assert.deepEqual(ids("BR-CO-99"), []);
    assert.equal(ids("  ").length, rules.length);
  });
});

describe("repository", () => {
  it("takes install commands from README.md", () => {
    const readme = "Text\n\n```sh\nispan check a.xml\nispan check b.xml --format json\n```\n";
    assert.equal(readmeCommand(readme, "ispan check"), "ispan check a.xml");
    assert.match(readmeCommand(readme, "ispan check", "json"), /b\.xml/);
    assert.throws(() => readmeCommand(readme, "cargo install"), /README\.md/);
  });

  it("pins the versions in versions.lock.json", () => {
    const { web } = JSON.parse(readRepoFile("versions.lock.json"));
    const { dependencies, devDependencies } = JSON.parse(readFileSync("package.json", "utf8"));
    assert.deepEqual({ ...dependencies, ...devDependencies }, web.dependencies);
    const dockerfile = readFileSync("Dockerfile", "utf8");
    assert.ok(dockerfile.includes(`FROM ${web.node.image}@${web.node.digest}\n`));
    assert.ok(dockerfile.includes(`playwright@${web.dependencies["@playwright/test"]} `));
  });
});
