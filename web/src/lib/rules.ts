import { z } from "astro/zod";
import { parse } from "smol-toml";
import { readRepoFolder, type SourceFile } from "./repo.ts";

/** Display names, in the order pages list them. A new profile in rules-pack needs a name here. */
export const PROFILES = {
  peppol: "Peppol BIS Billing",
  xrechnung: "XRechnung",
  en16931: "EN 16931",
} as const;

type ProfileId = keyof typeof PROFILES;
const PROFILE_IDS = Object.keys(PROFILES) as [ProfileId, ...ProfileId[]];

export interface Target {
  profile: ProfileId;
  version: string;
  stylesheet: string;
}

/** One wording of a rule, with every profile version that uses exactly this wording. */
export interface Explanation {
  title: string;
  why: string;
  fix: string;
  terms: string[];
  reviewed: string;
  targets: Target[];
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
const RuleId = z.string().regex(/^[A-Z0-9]+(?:-[A-Z0-9]+)*$/, "is not a rule ID");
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
  return { ...result.data, name: file.name };
}

function byProfileVersion<T extends { name: string; profile: string; version: string }>(
  files: T[],
): Map<string, T> {
  const found = new Map<string, T>();
  for (const file of files) {
    const key = `${file.profile} ${file.version}`;
    const other = found.get(key);
    if (other) throw new Error(`${file.name} and ${other.name} both describe ${key}`);
    found.set(key, file);
  }
  return found;
}

const natural = new Intl.Collator("en", { numeric: true }).compare;

function newestFirst(a: Target, b: Target): number {
  const profile = PROFILE_IDS.indexOf(a.profile) - PROFILE_IDS.indexOf(b.profile);
  return profile || natural(b.version, a.version);
}

/** Joins explanation and BT map files. Throws, naming the file, on anything broken or incomplete. */
export function buildRules(explanationFiles: SourceFile[], mapFiles: SourceFile[]): Rule[] {
  const explanations = byProfileVersion(explanationFiles.map((file) => parseFile(file, Entry)));
  const maps = byProfileVersion(mapFiles.map((file) => parseFile(file, Terms)));
  if (explanations.size === 0) throw new Error("no explanation files found");
  for (const [key, map] of maps) {
    if (!explanations.has(key)) throw new Error(`${map.name}: no explanations for ${key}`);
  }

  const wordings = new Map<string, Map<string, Explanation>>();
  for (const [key, file] of explanations) {
    const map = maps.get(key);
    if (!map) throw new Error(`${file.name}: no BT map for ${key}`);
    const extra = Object.keys(map.rule).find((id) => !(id in file.rule));
    if (extra) throw new Error(`${map.name}: ${extra} has no explanation in ${file.name}`);

    for (const [id, { stylesheet, reviewed, ...text }] of Object.entries(file.rule)) {
      const terms = map.rule[id];
      if (!terms) throw new Error(`${file.name}: ${id} is missing from ${map.name}`);
      const sameId = wordings.get(id) ?? new Map<string, Explanation>();
      wordings.set(id, sameId);
      const wording = JSON.stringify([text.title, text.why, text.fix, terms]);
      const known = sameId.get(wording) ?? { ...text, terms, reviewed, targets: [] };
      sameId.set(wording, known);
      known.targets.push({ profile: file.profile, version: file.version, stylesheet });
      if (reviewed > known.reviewed) known.reviewed = reviewed;
    }
  }

  return [...wordings]
    .sort(([a], [b]) => natural(a, b))
    .map(([id, sameId]) => {
      const list = [...sameId.values()];
      for (const explanation of list) explanation.targets.sort(newestFirst);
      list.sort((a, b) => newestFirst(a.targets[0]!, b.targets[0]!));
      return { id, slug: id.toLowerCase(), explanations: list as Rule["explanations"] };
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

export function targetName({ profile, version }: Target): string {
  return `${PROFILES[profile]} ${version}`;
}

function ruleTerms(rule: Rule): Set<string> {
  return new Set(rule.explanations.flatMap((explanation) => explanation.terms));
}

/** Rules that share a business term with this one, closest first. */
export function relatedRules(rule: Rule, rules: Rule[]): Rule[] {
  const own = ruleTerms(rule);
  return rules
    .filter((other) => other.id !== rule.id)
    .map((other) => ({ other, shared: own.intersection(ruleTerms(other)).size }))
    .filter(({ shared }) => shared > 0)
    .sort((a, b) => b.shared - a.shared)
    .map(({ other }) => other);
}
