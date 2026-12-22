export interface Segment {
  text: string;
  code: boolean;
}

// What a reader copies exactly as written. None of these patterns allows an HTML character.
const ELEMENT = /(?:cac|cbc|ram|rsm|udt|qdt):[A-Za-z]+/.source;
const CODE = new RegExp(
  `(${[
    `${ELEMENT}(?:/${ELEMENT})*`,
    /\b[a-z]+(?:[A-Z][a-z]+)*(?:ID|URI|Code|Name)\b/.source, // attributes, such as schemeID
    /\burn:[\w:.#-]*\w/.source,
    /#+[A-Z][A-Z0-9.=|#]*#/.source, // fixed texts, such as #AAI#
  ].join("|")})`,
);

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
