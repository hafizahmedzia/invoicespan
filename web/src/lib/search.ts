export interface Searchable {
  id: string;
  terms: string[];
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

  const pasted = new Set(query.toUpperCase().split(/[^A-Z0-9-]+/));
  const exact = rules.filter((rule) => pasted.has(rule.id));
  if (exact.length > 0) return exact;

  const byCode = rules.filter(
    (rule) =>
      compact(rule.id).includes(needle) ||
      rule.terms.some((term) => compact(term).startsWith(needle)),
  );
  if (byCode.length > 0) return byCode;

  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  return rules.filter((rule) => words.every((word) => rule.text.toLowerCase().includes(word)));
}
