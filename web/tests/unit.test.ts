import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, it } from "node:test";
import { parse } from "smol-toml";
import { EXAMPLES, money, right, xml } from "../src/lib/examples.ts";
import { readmeCommand, readmeTag } from "../src/lib/readme.ts";
import { readRepoFile, readRepoFolder } from "../src/lib/repo.ts";
import {
  allRules,
  buildRules,
  checkProfiles,
  fixLabel,
  headings,
  neverFails,
  relatedRules,
  reviewedOn,
  syntaxesOf,
  targetNames,
  targetsOf,
  wordingName,
} from "../src/lib/rules.ts";
import { address, search } from "../src/lib/search.ts";
import { names, segments } from "../src/lib/text.ts";

const header = (version: string, profile = "peppol") =>
  `schema = 1\nprofile = "${profile}"\nversion = "${version}"\n`;
const entry = (id: string, { why = "Why.", fix = "Fix.", syntax = "UBL", day = "15" } = {}) =>
  `[rule."${id}"]\nstylesheet = "CEN-${syntax}"\ntitle = "Title (BT-1)"\nwhy = "${why}"\nfix = "${fix}"\nreviewed = "2026-12-${day}"\n`;
const explain = (text: string, name = "explain.toml") => ({
  name: `rules-pack/explanations/${name}`,
  text,
});
const map = (text: string, name = "map.toml") => ({ name: `rules-pack/bt-map/${name}`, text });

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
    ["a bad rule ID", GOOD.replace("BR-1", "br/1"), GOOD_MAP, /explain\.toml.*br\/1/s],
    [
      "small letters inside a rule ID",
      GOOD.replace("BR-1", "Br-1"),
      GOOD_MAP,
      /Invalid key.*Br-1/s,
    ],
    [
      "a small letter in the middle",
      GOOD.replace("BR-1", "BR-a-1"),
      GOOD_MAP,
      /Invalid key.*BR-a-1/s,
    ],
    [
      "two small letters at the end",
      GOOD.replace("BR-1", "BR-1-ab"),
      GOOD_MAP,
      /Invalid key.*BR-1-ab/s,
    ],
    [
      "two IDs that would share one page",
      header("1.0") + entry("BR-1-a") + entry("BR-1-A"),
      `${header("1.0")}[rule]\n"BR-1-a" = []\n"BR-1-A" = []\n`,
      /BR-1-[aA] and BR-1-[aA].*\/rules\/br-1-a\//,
    ],
    ["a CII rule set in a UBL file", GOOD.replace("-UBL", "-CII"), GOOD_MAP, /BR-1.*CEN-CII/],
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
      /copy\.toml and .*explain\.toml both describe/,
    );
  });

  it("accepts a rule ID that ends in one small letter", () => {
    const [rule] = buildRules(
      [explain(GOOD.replace("BR-1", "BR-DE-23-a"))],
      [map(GOOD_MAP.replace("BR-1", "BR-DE-23-a"))],
    );
    assert.equal(rule?.id, "BR-DE-23-a");
    assert.equal(rule?.slug, "br-de-23-a");
  });

  it("rejects a file in a folder whose XML format it does not know", () => {
    assert.throws(
      () => buildRules([explain(GOOD, "zugferd/a.toml")], [map(GOOD_MAP)]),
      /explanations\/zugferd\/a\.toml.*no XML format/,
    );
    assert.throws(
      () => buildRules([explain(GOOD, "cii/old/a.toml")], [map(GOOD_MAP)]),
      /cii\/old\/a\.toml.*no XML format/,
    );
  });

  it("shows one reason with a labelled fix for UBL and for CII", () => {
    const cii = { fix: "Fix ram:ID.", syntax: "CII", day: "22" };
    const terms = '[rule]\n"BR-1" = ["BT-1"]\n';
    const [rule, ...rest] = buildRules(
      [
        explain(header("3.0.2", "xrechnung") + entry("BR-1", cii), "cii/x.toml"),
        explain(header("3.0.2", "xrechnung") + entry("BR-1"), "x.toml"),
        explain(header("3.0.22") + entry("BR-1"), "p.toml"),
      ],
      [
        map(header("3.0.2", "xrechnung") + terms, "cii/x.toml"),
        map(header("3.0.2", "xrechnung") + terms, "x.toml"),
        map(header("3.0.22") + terms, "p.toml"),
      ],
    );
    assert.equal(rest.length, 0);
    assert.equal(rule?.explanations.length, 1);
    const [explanation] = rule!.explanations;
    assert.deepEqual(
      explanation.fixes.map((fix) => [fixLabel(fix, explanation.fixes), fix.text]),
      [
        ["In UBL", "Fix."],
        ["In CII", "Fix ram:ID."],
      ],
    );
    assert.deepEqual(targetNames(targetsOf([explanation])), [
      "Peppol BIS Billing 3.0.22 (UBL)",
      "XRechnung 3.0.2 (UBL, CII)",
    ]);
    assert.equal(
      wordingName(explanation),
      "Peppol BIS Billing 3.0.22 (UBL), XRechnung 3.0.2 (UBL, CII)",
    );
    // The page may not claim that the UBL fix was reviewed on the day of the CII fix.
    assert.equal(reviewedOn(explanation), "2026-12-15");
  });

  it("says for which format a rule can never fail", () => {
    const terms = '[rule]\n"BR-1" = ["BT-1"]\n';
    const never = (ubl: string, cii: string) =>
      neverFails(
        buildRules(
          [
            explain(header("3.0.2", "xrechnung") + entry("BR-1") + ubl, "x.toml"),
            explain(
              header("3.0.2", "xrechnung") + entry("BR-1", { syntax: "CII", fix: "C." }) + cii,
              "cii/x.toml",
            ),
          ],
          [
            map(header("3.0.2", "xrechnung") + terms, "x.toml"),
            map(header("3.0.2", "xrechnung") + terms, "cii/x.toml"),
          ],
        )[0]!.explanations[0],
      );
    assert.equal(never("", ""), "");
    assert.match(never("", "active = false\n"), /without a test in CII, so/);
    assert.match(never("active = false\n", "active = false\n"), /without a test, so/);
  });

  it("names the versions when one format has two fixes, and joins formats with the same fix", () => {
    const terms = '[rule]\n"BR-1" = ["BT-1"]\n';
    const build = (files: [string, string, string, object][]) =>
      buildRules(
        files.map(([name, version, profile, text]) =>
          explain(header(version, profile) + entry("BR-1", text), name),
        ),
        files.map(([name, version, profile]) => map(header(version, profile) + terms, name)),
      )[0]!.explanations[0].fixes;
    const two = build([
      ["a.toml", "3.0.22", "peppol", { fix: "Old." }],
      ["b.toml", "3.1.0", "peppol", { fix: "New." }],
    ]);
    assert.deepEqual(
      two.map((fix) => fixLabel(fix, two)),
      ["In Peppol BIS Billing 3.1.0 (UBL)", "In Peppol BIS Billing 3.0.22 (UBL)"],
    );
    const same = build([
      ["a.toml", "3.0.2", "xrechnung", {}],
      ["cii/a.toml", "3.0.2", "xrechnung", { syntax: "CII" }],
    ]);
    assert.deepEqual(
      same.map((fix) => fixLabel(fix, same)),
      ["In UBL and CII"],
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
        explain(header(version, profile) + entry("BR-1", { why }), `e${i}`),
      ),
      versions.map(({ version, profile }, i) =>
        map(header(version, profile) + '[rule]\n"BR-1" = ["BT-1"]\n', `m${i}`),
      ),
    );
    assert.equal(rules.length, 1);
    assert.deepEqual(
      rules[0]?.explanations.map((e) => [e.why, targetNames(targetsOf([e]))]),
      [
        ["New.", ["Peppol BIS Billing 3.1.0 (UBL)"]],
        ["Same.", ["Peppol BIS Billing 3.0.22 and 3.0.9 (UBL)", "XRechnung 3.0.2 (UBL)"]],
      ],
    );
    assert.deepEqual(rules[0]?.explanations.map(wordingName), [
      "UBL: Peppol BIS Billing 3.1.0",
      "UBL: Peppol BIS Billing 3.0.22 and 3.0.9, XRechnung 3.0.2",
    ]);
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
    assert.equal(relatedRules(rules[0]!, rules, 1).length, 1);
  });
});

describe("contract with ispan", () => {
  // rules-pack/src/explanations.rs runs the same cases.
  const contract = parse(readRepoFile("rules-pack/contract-cases.toml")) as unknown as {
    explanations: string;
    bt_map: string;
    case: { what: string; in: string; old: string; new: string }[];
  };
  const profiles = (path = "explain.toml") =>
    `[[profile]]\nid = "peppol"\nversion = "3.0.22"\n[[profile.rule_set]]\n` +
    `stylesheets = ["CEN-EN16931-UBL", "PEPPOL-EN16931-UBL"]\n` +
    `explanations = "explanations/${path}"\nbt_map = "bt-map/map.toml"\n`;
  const load = (explanations: string, terms: string, path?: string) => {
    const texts = [explain(explanations)];
    const maps = [map(terms)];
    checkProfiles(profiles(path), texts, maps);
    return buildRules(texts, maps);
  };

  it("accepts the good texts", () => {
    assert.equal(load(contract.explanations, contract.bt_map)[0]?.id, "BR-06");
    assert.ok(contract.case.length > 20);
  });

  for (const { what, in: where, old, new: other } of contract.case) {
    it(`rejects ${what}`, () => {
      const change = (text: string, name: string) => {
        if (where !== name && where !== "both") return text;
        assert.ok(text.includes(old));
        return text.replaceAll(old, other);
      };
      const explanations = change(contract.explanations, "explanations");
      const terms = change(contract.bt_map, "bt_map");
      assert.throws(() => load(explanations, terms), /(?:explain|map)\.toml/);
    });
  }

  it("rejects a file that profiles.toml does not have, or has under another name", () => {
    const { explanations, bt_map } = contract;
    assert.throws(() => load(explanations, bt_map, "other.toml"), /other\.toml is missing/);
    assert.throws(
      () =>
        checkProfiles(
          profiles(),
          [explain(explanations), explain(explanations, "x.toml")],
          [map(bt_map)],
        ),
      /x\.toml is not in profiles\.toml/,
    );
  });
});

describe("headings", () => {
  const rule = (id: string) => allRules().find((rule) => rule.id === id)!;

  it("gives one title without a label when every format has the same", () => {
    const [first, ...rest] = headings(rule("BR-CO-16"));
    assert.equal(first.label, "");
    assert.equal(rest.length, 0);
  });

  it("names the format or the version of each title when they differ", () => {
    assert.deepEqual(
      headings(rule("BR-03")).map(({ label }) => label),
      ["UBL", "CII"],
    );
    const labels = headings(rule("BR-CO-09")).map(({ label }) => label);
    assert.ok(labels.length === 2 && labels[0]!.includes("3.1.0"), labels.join(" / "));
    assert.ok(labels[1]!.includes("3.0.22") && !labels[1]!.includes("3.1.0"));
  });
});

describe("text", () => {
  it("marks XML names and never changes the words", () => {
    for (const { explanations } of allRules()) {
      for (const { why, fixes } of explanations) {
        for (const sentence of [why, ...fixes.map((fix) => fix.text)]) {
          assert.equal(
            segments(sentence)
              .map(({ text }) => text)
              .join(""),
            sentence,
          );
          // Text.astro writes code into the page as it is.
          for (const { text, code } of segments(sentence)) {
            if (code) assert.doesNotMatch(text, /[<>&"']/);
          }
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
    assert.deepEqual(
      code("Fill rsm:ExchangedDocument/ram:IssueDateTime/udt:DateTimeString, not ram:TypeCode."),
      ["rsm:ExchangedDocument/ram:IssueDateTime/udt:DateTimeString", "ram:TypeCode"],
    );
    assert.deepEqual(code("Set listVersionID, unitCode and currencyID on the myDATA platform."), [
      "listVersionID",
      "unitCode",
      "currencyID",
    ]);
    assert.deepEqual(code("Set it to urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:3.0."), [
      "urn:cen.eu:en16931:2017#compliant#urn:fdc:peppol.eu:3.0",
    ]);
    assert.deepEqual(code("Put #SKONTO#TAGE=14#PROZENT=2.00# or 01# between two # signs."), [
      "#SKONTO#TAGE=14#PROZENT=2.00#",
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
    { id: "BR-02", terms: ["BT-1"], text: "invoice number is missing" },
    { id: "BR-CO-16", terms: ["BT-115", "BT-112"], text: "amount due does not match" },
    { id: "BR-CL-14", terms: ["BT-40"], text: "country code is not a valid code" },
    { id: "BR-DE-2", terms: ["BG-6"], text: "seller contact is missing" },
    { id: "BR-DE-23-a", terms: ["BG-17"], text: "account is missing" },
    { id: "BR-DE-23-b", terms: ["BG-18"], text: "card details are not expected" },
    { id: "PEPPOL-EN16931-R120", terms: ["BT-131"], text: "line net amount does not match" },
  ];
  const ids = (query: string) => search(rules, query).map(({ id }) => id);

  it("finds an ID in any spelling, and inside a pasted report line", () => {
    for (const query of ["BR-CO-16", "br-co-16", "br co 16", "brco16", " BR-CO-16 "]) {
      assert.deepEqual(ids(query), ["BR-CO-16"], query);
    }
    assert.deepEqual(ids("FATAL  BR-CO-16  BT-115,BT-112  /Invoice"), ["BR-CO-16"]);
    assert.deepEqual(ids("r120"), ["PEPPOL-EN16931-R120"]);
  });

  it("finds an ID that ends in a small letter", () => {
    for (const query of ["BR-DE-23-a", "br-de-23-a", "BR-DE-23-A", "br de 23 a"]) {
      assert.deepEqual(ids(query), ["BR-DE-23-a"], query);
    }
    assert.deepEqual(ids("FATAL  BR-DE-23-b  BG-18"), ["BR-DE-23-b"]);
    assert.deepEqual(ids("BR-DE-23"), ["BR-DE-23-a", "BR-DE-23-b"]);
    assert.deepEqual(ids("BR-DE-2"), ["BR-DE-2"]);
  });

  it("keeps BT-1 apart from BT-115", () => {
    assert.deepEqual(ids("BT-1"), ["BR-02"]);
    assert.deepEqual(ids("bt1"), ["BR-02"]);
    assert.deepEqual(ids("BT-11"), ["BR-CO-16"]);
  });

  it("finds fields and words, and admits when there is nothing", () => {
    assert.deepEqual(ids("BT-115"), ["BR-CO-16"]);
    assert.deepEqual(ids("code country"), ["BR-CL-14"]);
    assert.deepEqual(ids("amount match"), ["BR-CO-16", "PEPPOL-EN16931-R120"]);
    assert.deepEqual(ids("BR-CO-99"), []);
    assert.equal(ids("  ").length, rules.length);
  });
});

describe("address", () => {
  const rules = [{ id: "BR-DE-23-a", terms: ["BT-115", "BG-6"], text: "" }];

  it("has a whole rule ID or field in the spelling of the list, and nothing else", () => {
    for (const query of ["BR-DE-23-a", "br de 23 a"]) {
      assert.equal(address(rules, query), "/?q=BR-DE-23-a");
    }
    assert.equal(address(rules, "bt115"), "/?q=BT-115");
    for (const query of [
      "",
      "  ",
      "ReviewCanary",
      "ReviewCanary BR-DE-23-a",
      "BR-DE-23",
      "BT-1",
      "BR-CO-99",
      "\u00fc",
    ]) {
      assert.equal(address(rules, query), "/", query);
    }
  });
});

describe("repository", () => {
  it("refuses a folder with a file it would have to ignore", () => {
    assert.throws(() => readRepoFolder("rules-pack", ".toml"), /is not a \.toml file/);
  });

  it("takes install commands from README.md", () => {
    const readme = "Text\n\n```sh\nispan check a.xml\nispan check b.xml --format json\n```\n";
    assert.equal(readmeCommand(readme, "ispan check"), "ispan check a.xml");
    assert.match(readmeCommand(readme, "ispan check", "json"), /b\.xml/);
    assert.throws(() => readmeCommand(readme, "cargo install"), /README\.md/);
  });

  it("takes the tag for links from the clone command, and every place names the same one", () => {
    assert.equal(readmeTag("```sh\ngit clone --branch 1.2.3 https://x\n```\n"), "1.2.3");
    assert.throws(() => readmeTag("```sh\ngit clone https://x\n```\n"), /no version tag/);
    const example = readRepoFile("examples/github-actions.yml").match(/--tag (\S+) /)?.[1];
    assert.equal(example, readmeTag(readRepoFile("README.md")));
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

it("calculates every worked example, and shows it where the rule and its fixes point", () => {
  const rules = allRules();
  for (const [id, example] of Object.entries(EXAMPLES)) {
    const rule = rules.find((one) => one.id === id)!;
    assert.equal(rule.explanations.length, 1, id);
    const [{ terms, fixes }] = rule.explanations;
    assert.equal(terms[0], example.result.term, id);
    assert.notEqual(right(example), example.wrong, id);
    for (const fix of fixes) {
      const [syntax, ...others] = syntaxesOf(fix.targets);
      assert.equal(others.length, 0, id);
      assert.ok(fix.text.includes(example.places[syntax!].element), `${id} ${syntax}`);
    }
  }
  const results = Object.values(EXAMPLES).map((example) => money(right(example)));
  assert.deepEqual(results, [
    ...["1,050.00", "100.00", "50.00", "1,000.00", "178.00", "1,190.00", "990.00", "190.00"],
  ]);
  const { places, wrong } = EXAMPLES["BR-CO-16"]!;
  assert.equal(
    xml(places.UBL, wrong),
    '<cbc:PayableAmount currencyID="EUR">1190.00</cbc:PayableAmount>',
  );
  assert.equal(xml(places.CII, wrong), "<ram:DuePayableAmount>1190.00</ram:DuePayableAmount>");
});
