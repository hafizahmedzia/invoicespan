import { z } from "astro/zod";
import { parse } from "smol-toml";
import { readRepoFolder, type SourceFile } from "./repo.ts";

/** Display names, in the order pages list them. A new profile in rules-pack needs a name here. */
export const PROFILES = {
  peppol: "Peppol BIS Billing",
  xrechnung: "XRechnung",
  en16931: "EN 16931 rules",
} as const;

/** The two XML formats, by the subfolder of rules-pack/explanations and rules-pack/bt-map. */
const SYNTAXES = { "": "UBL", "cii/": "CII" } as const;

type ProfileId = keyof typeof PROFILES;
type Syntax = (typeof SYNTAXES)[keyof typeof SYNTAXES];
const PROFILE_IDS = Object.keys(PROFILES) as [ProfileId, ...ProfileId[]];

export interface Target {
  profile: ProfileId;
  version: string;
  syntax: Syntax;
  stylesheet: string;
}

export interface Fix {
  text: string;
  reviewed: string;
  targets: Target[];
}

/**
 * One problem and reason, with every profile version and format that words it exactly so.
 * UBL and CII name different elements, so one reason usually has a fix for each.
 */
export interface Explanation {
  title: string;
  why: string;
  terms: string[];
  fixes: [Fix, ...Fix[]];
}

export interface Rule {
  id: string;
  slug: string;
  /** Never empty. The newest version of the first profile comes first. */
  explanations: [Explanation, ...Explanation[]];
}

// The limits of the file contract in Docs/architecture/02-data-model.md, as the Rust loader has them.
const line = (limit: number) =>
  z
    .string()
    .max(limit)
    .regex(/^[!-~](?:[ -~]*[!-~])?$/, "must be one trimmed, non-empty line of ASCII text");
// At most one small letter, as the last part: BR-DE-23-a.
const RuleId = z.string().regex(/^[A-Z0-9]+(?:-[A-Z0-9]+)*(?:-[a-z])?$/, "is not a rule ID");
const Term = z.string().regex(/^B[TG]-[1-9][0-9]*$/, "is not a BT or BG number");

const Entry = z.strictObject({
  stylesheet: line(80),
  title: line(80),
  why: line(200),
  fix: line(200),
  reviewed: z.iso.date(),
});
const Terms = z
  .array(Term)
  .refine((list) => new Set(list).size === list.length, "repeats a BT or BG number");

function syntaxOf(name: string): Syntax {
  const [, folder] = name.match(/^rules-pack\/(?:explanations|bt-map)\/(.*\/)?[^/]+$/) ?? [];
  const syntax = (SYNTAXES as Record<string, Syntax | undefined>)[folder ?? ""];
  if (!syntax) throw new Error(`${name}: no XML format is known for the folder ${folder}`);
  return syntax;
}

function parseFile<T extends z.ZodType>(file: SourceFile, value: T) {
  const File = z.strictObject({
    schema: z.literal(1),
    profile: z.enum(PROFILE_IDS),
    version: z.string().regex(/^[0-9]+(?:\.[0-9]+)*(?:-[0-9a-z.]+)?$/, "is not a version"),
    rule: z.record(RuleId, value).refine((rules) => Object.keys(rules).length > 0, "is empty"),
  });
  let data: unknown;
  try {
    data = parse(file.text);
  } catch (error) {
    throw new Error(`${file.name}: ${error instanceof Error ? error.message : error}`);
  }
  const result = File.safeParse(data);
  if (!result.success) throw new Error(`${file.name}:\n${z.prettifyError(result.error)}`);
  return { ...result.data, name: file.name, syntax: syntaxOf(file.name) };
}

function byRuleSet<T extends { name: string; profile: string; version: string; syntax: Syntax }>(
  files: T[],
): Map<string, T> {
  const found = new Map<string, T>();
  for (const file of files) {
    const key = `${file.profile} ${file.version} ${file.syntax}`;
    const other = found.get(key);
    if (other) throw new Error(`${file.name} and ${other.name} both describe ${key}`);
    found.set(key, file);
  }
  return found;
}

const natural = new Intl.Collator("en", { numeric: true }).compare;

/** Profiles in the order above, then the newest version, then UBL before CII. */
function byTarget(a: Target, b: Target): number {
  const profile = PROFILE_IDS.indexOf(a.profile) - PROFILE_IDS.indexOf(b.profile);
  return profile || natural(b.version, a.version) || natural(b.syntax, a.syntax);
}

export function targetsOf(explanations: Explanation[]): Target[] {
  return explanations
    .flatMap(({ fixes }) => fixes.flatMap(({ targets }) => targets))
    .sort(byTarget);
}

/** Joins explanation and BT map files. Throws, naming the file, on anything broken or incomplete. */
export function buildRules(explanationFiles: SourceFile[], mapFiles: SourceFile[]): Rule[] {
  const explanations = byRuleSet(explanationFiles.map((file) => parseFile(file, Entry)));
  const maps = byRuleSet(mapFiles.map((file) => parseFile(file, Terms)));
  if (explanations.size === 0) throw new Error("no explanation files found");
  for (const [key, map] of maps) {
    if (!explanations.has(key)) throw new Error(`${map.name}: no explanations for ${key}`);
  }

  const wordings = new Map<string, Map<string, Explanation>>();
  for (const [key, file] of explanations) {
    const { profile, version, syntax } = file;
    const map = maps.get(key);
    if (!map) throw new Error(`${file.name}: no BT map for ${key}`);
    const extra = Object.keys(map.rule).find((id) => !(id in file.rule));
    if (extra) throw new Error(`${map.name}: ${extra} has no explanation in ${file.name}`);

    for (const [id, { stylesheet, title, why, fix, reviewed }] of Object.entries(file.rule)) {
      const terms = map.rule[id];
      if (!terms) throw new Error(`${file.name}: ${id} is missing from ${map.name}`);
      // Stops a CII file in the UBL folder, whose fixes would get the wrong label.
      if (!stylesheet.endsWith(`-${syntax}`)) {
        throw new Error(
          `${file.name}: ${id} has the rule set ${stylesheet}, but this is ${syntax}`,
        );
      }
      const target = { profile, version, syntax, stylesheet };
      const sameId = wordings.get(id) ?? new Map<string, Explanation>();
      wordings.set(id, sameId);
      const wording = JSON.stringify([title, why, terms]);
      const known = sameId.get(wording);
      const sameFix = known?.fixes.find(({ text }) => text === fix);
      if (sameFix) {
        sameFix.targets.push(target);
        if (reviewed > sameFix.reviewed) sameFix.reviewed = reviewed;
      } else if (known) {
        known.fixes.push({ text: fix, reviewed, targets: [target] });
      } else {
        const fixes: Explanation["fixes"] = [{ text: fix, reviewed, targets: [target] }];
        sameId.set(wording, { title, why, terms, fixes });
      }
    }
  }

  const slugs = new Map<string, string>();
  return [...wordings]
    .sort(([a], [b]) => natural(a, b))
    .map(([id, sameId]) => {
      const slug = id.toLowerCase();
      const other = slugs.get(slug);
      if (other) throw new Error(`${id} and ${other} would share the page /rules/${slug}/`);
      slugs.set(slug, id);

      const list = [...sameId.values()];
      for (const { fixes } of list) {
        for (const { targets } of fixes) targets.sort(byTarget);
        fixes.sort((a, b) => byTarget(a.targets[0]!, b.targets[0]!));
      }
      list.sort((a, b) => byTarget(a.fixes[0].targets[0]!, b.fixes[0].targets[0]!));
      return { id, slug, explanations: list as Rule["explanations"] };
    });
}

let cached: Rule[] | undefined;

export function allRules(): Rule[] {
  cached ??= buildRules(
    readRepoFolder("rules-pack/explanations", ".toml"),
    readRepoFolder("rules-pack/bt-map", ".toml"),
  );
  return cached;
}

const and = new Intl.ListFormat("en");

export function syntaxesOf(targets: Target[]): Syntax[] {
  return Object.values(SYNTAXES).filter((syntax) => targets.some((t) => t.syntax === syntax));
}

/** The versions of each profile, apart when they are in different formats. */
function byProfile(targets: Target[]): { name: string; syntaxes: Syntax[] }[] {
  const found = new Map<string, { profile: ProfileId; versions: string[]; syntaxes: Syntax[] }>();
  const same = Map.groupBy(targets, ({ profile, version }) => `${profile} ${version}`);
  for (const group of same.values()) {
    const { profile, version } = group[0]!;
    const syntaxes = syntaxesOf(group);
    const key = `${profile} ${syntaxes}`;
    const known = found.get(key) ?? { profile, versions: [], syntaxes };
    found.set(key, known);
    known.versions.push(version);
  }
  return [...found.values()].map(({ profile, versions, syntaxes }) => ({
    name: `${PROFILES[profile]} ${and.format(versions)}`,
    syntaxes,
  }));
}

/** One entry for each profile, such as "Peppol BIS Billing 3.1.0 and 3.0.22 (UBL)". */
export function targetNames(targets: Target[]): string[] {
  return byProfile(targets).map(({ name, syntaxes }) => `${name} (${syntaxes.join(", ")})`);
}

/** Tells the wordings of one rule apart: "CII: XRechnung 3.0.2, EN 16931 rules 1.3.16". */
export function wordingName(explanation: Explanation): string {
  const targets = targetsOf([explanation]);
  const profiles = byProfile(targets);
  const syntaxes = syntaxesOf(targets);
  return profiles.every((profile) => profile.syntaxes.length === syntaxes.length)
    ? `${and.format(syntaxes)}: ${profiles.map(({ name }) => name).join(", ")}`
    : targetNames(targets).join(", ");
}

/** Which invoices a fix is for: "In UBL". Names the profiles too when the format has two fixes. */
export function fixLabel(fix: Fix, fixes: Fix[]): string {
  const syntaxes = syntaxesOf(fix.targets);
  const alone = fixes.every(
    (other) => other === fix || !syntaxesOf(other.targets).some((s) => syntaxes.includes(s)),
  );
  return `In ${alone ? and.format(syntaxes) : targetNames(fix.targets).join(", ")}`;
}

/** The oldest review among the fixes, so the page never claims a newer one than all of it had. */
export function reviewedOn({ fixes }: Explanation): string {
  return fixes.map(({ reviewed }) => reviewed).sort()[0]!;
}

function ruleTerms(rule: Rule): Set<string> {
  return new Set(rule.explanations.flatMap((explanation) => explanation.terms));
}

/** The rules whose business terms are most like this rule's, closest first. */
export function relatedRules(rule: Rule, rules: Rule[], limit = 8): Rule[] {
  const own = ruleTerms(rule);
  return rules
    .filter((other) => other.id !== rule.id)
    .map((other) => {
      const terms = ruleTerms(other);
      return { other, likeness: own.intersection(terms).size / own.union(terms).size };
    })
    .filter(({ likeness }) => likeness > 0)
    .sort((a, b) => b.likeness - a.likeness)
    .slice(0, limit)
    .map(({ other }) => other);
}
