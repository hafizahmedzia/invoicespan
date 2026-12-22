export interface Segment {
  text: string;
  code: boolean;
}

// UBL element paths, the two attributes the explanations name, and URN values.
const CODE =
  /((?:cac|cbc):[A-Za-z]+(?:\/(?:cac|cbc):[A-Za-z]+)*|\b(?:currencyID|schemeID)\b|\burn:[\w:.-]*\w)/;

/** Splits a sentence so XML names can be set as code. The joined text is always unchanged. */
export function segments(sentence: string): Segment[] {
  return sentence
    .split(CODE)
    .map((text, index) => ({ text, code: index % 2 === 1 }))
    .filter(({ text }) => text !== "");
}

/** True when the title itself names the business term, for example "(BT-115)". */
export function names(title: string, term: string): boolean {
  return new RegExp(`\\b${term}\\b`).test(title);
}

export function longDate(iso: string): string {
  return new Intl.DateTimeFormat("en-GB", { dateStyle: "long", timeZone: "UTC" }).format(
    new Date(iso),
  );
}
