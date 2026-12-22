export interface Searchable {
  id: string;
  terms: string[];
  /** In small letters. */
  text: string;
}

const compact = (value: string) => value.toLowerCase().replace(/[^a-z0-9]/g, "");

/**
 * Finds rules for whatever a developer pastes: a whole report line, part of a rule ID in any
 * spelling, a BT or BG number, or plain words. The most exact kind of match wins.
 */
export function search<T extends Searchable>(rules: T[], query: string): T[] {
  const needle = compact(query);
  if (!needle) return rules;

  // Whole codes, as pasted or without their hyphens. An ID counts more than a field.
  const pasted = new Set([needle, ...query.split(/[^A-Za-z0-9-]+/).map(compact)]);
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const kinds: ((rule: T) => boolean)[] = [
    (rule) => pasted.has(compact(rule.id)),
    (rule) => rule.terms.some((term) => pasted.has(compact(term))),
    (rule) =>
      compact(rule.id).includes(needle) ||
      rule.terms.some((term) => compact(term).startsWith(needle)),
    (rule) => words.every((word) => rule.text.includes(word)),
  ];
  for (const kind of kinds) {
    const found = rules.filter(kind);
    if (found.length > 0) return found;
  }
  return [];
}

/** The address of a search: only for exactly one rule ID or field that the list has. */
export function address(rules: Searchable[], query: string): string {
  const code = compact(query);
  const known = rules
    .flatMap(({ id, terms }) => [id, ...terms])
    .find((name) => compact(name) === code);
  return code && known ? `/?q=${known}` : "/";
}
