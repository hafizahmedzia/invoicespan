// Worked examples for the rules that are a calculation. The numbers are invented, and the right
// result is always calculated here, so an example cannot be wrong by a typing mistake.
import { readRepoFile } from "./repo.ts";
import type { Syntax } from "./rules.ts";

/** Cents, so that nothing is lost in rounding. */
interface Row {
  label: string;
  term: string;
  cents: number;
  sign?: "-" | "+";
}

interface Place {
  parent: string;
  element: string;
  currency: boolean;
}

export interface Example {
  rows: Row[];
  /** A VAT rate in percent, for the one rule that multiplies. */
  rate?: { label: string; term: string; percent: number };
  result: { label: string; term: string };
  wrong: number;
  places: Record<Syntax, Place>;
}

// The amounts are in a file of their own, so that scripts/v1_fixes.py can put the same wrong and
// right ones into real invoices and ask the official rules.
export const EXAMPLES = JSON.parse(readRepoFile("rules-pack/examples.json")) as Record<
  string,
  Example
>;

export function right({ rows, rate }: Example): number {
  const sum = rows.reduce((all, { cents, sign }) => all + (sign === "-" ? -cents : cents), 0);
  return rate ? Math.round((sum * rate.percent) / 100) : sum;
}

/** 1,190.00 for people. */
export function money(cents: number): string {
  return (cents / 100).toLocaleString("en", { minimumFractionDigits: 2 });
}

/** The element with an amount, as it stands in the XML file. */
export function xml({ element, currency }: Place, cents: number): string {
  const attribute = currency ? ' currencyID="EUR"' : "";
  return `<${element}${attribute}>${(cents / 100).toFixed(2)}</${element}>`;
}
