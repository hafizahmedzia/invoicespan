// Worked examples for the rules that are a calculation. The numbers are invented, and the right
// result is always calculated here, so an example cannot be wrong by a typing mistake.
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

const total = (ubl: string, cii: string, ciiCurrency = false): Record<Syntax, Place> => ({
  UBL: { parent: "cac:LegalMonetaryTotal", element: ubl, currency: true },
  CII: {
    parent: "ram:SpecifiedTradeSettlementHeaderMonetarySummation",
    element: cii,
    currency: ciiCurrency,
  },
});

export const EXAMPLES: Record<string, Example> = {
  "BR-CO-10": {
    rows: [
      { label: "Line 1", term: "BT-131", cents: 600_00 },
      { label: "Line 2", term: "BT-131", cents: 450_00, sign: "+" },
    ],
    result: { label: "Sum of lines", term: "BT-106" },
    wrong: 600_00,
    places: total("cbc:LineExtensionAmount", "ram:LineTotalAmount"),
  },
  "BR-CO-11": {
    rows: [
      { label: "Allowance 1", term: "BT-92", cents: 60_00 },
      { label: "Allowance 2", term: "BT-92", cents: 40_00, sign: "+" },
    ],
    result: { label: "Sum of allowances", term: "BT-107" },
    wrong: 60_00,
    places: total("cbc:AllowanceTotalAmount", "ram:AllowanceTotalAmount"),
  },
  "BR-CO-12": {
    rows: [
      { label: "Charge 1", term: "BT-99", cents: 30_00 },
      { label: "Charge 2", term: "BT-99", cents: 20_00, sign: "+" },
    ],
    result: { label: "Sum of charges", term: "BT-108" },
    wrong: 30_00,
    places: total("cbc:ChargeTotalAmount", "ram:ChargeTotalAmount"),
  },
  "BR-CO-13": {
    rows: [
      { label: "Sum of lines", term: "BT-106", cents: 1050_00 },
      { label: "Allowances", term: "BT-107", cents: 100_00, sign: "-" },
      { label: "Charges", term: "BT-108", cents: 50_00, sign: "+" },
    ],
    result: { label: "Total without VAT", term: "BT-109" },
    wrong: 1050_00,
    places: total("cbc:TaxExclusiveAmount", "ram:TaxBasisTotalAmount"),
  },
  "BR-CO-14": {
    rows: [
      { label: "VAT at 19%", term: "BT-117", cents: 171_00 },
      { label: "VAT at 7%", term: "BT-117", cents: 7_00, sign: "+" },
    ],
    result: { label: "Total VAT", term: "BT-110" },
    wrong: 171_00,
    places: {
      ...total("", "ram:TaxTotalAmount", true),
      UBL: { parent: "cac:TaxTotal", element: "cbc:TaxAmount", currency: true },
    },
  },
  "BR-CO-15": {
    rows: [
      { label: "Total without VAT", term: "BT-109", cents: 1000_00 },
      { label: "Total VAT", term: "BT-110", cents: 190_00, sign: "+" },
    ],
    result: { label: "Total with VAT", term: "BT-112" },
    wrong: 1000_00,
    places: total("cbc:TaxInclusiveAmount", "ram:GrandTotalAmount"),
  },
  "BR-CO-16": {
    rows: [
      { label: "Total with VAT", term: "BT-112", cents: 1190_00 },
      { label: "Already paid", term: "BT-113", cents: 200_00, sign: "-" },
      { label: "Rounding", term: "BT-114", cents: 0, sign: "+" },
    ],
    result: { label: "Amount due", term: "BT-115" },
    wrong: 1190_00,
    places: total("cbc:PayableAmount", "ram:DuePayableAmount"),
  },
  "BR-CO-17": {
    rows: [{ label: "Taxable amount", term: "BT-116", cents: 1000_00 }],
    rate: { label: "VAT rate", term: "BT-119", percent: 19 },
    result: { label: "VAT amount", term: "BT-117" },
    wrong: 19_00,
    places: {
      UBL: { parent: "cac:TaxSubtotal", element: "cbc:TaxAmount", currency: true },
      CII: { parent: "ram:ApplicableTradeTax", element: "ram:CalculatedAmount", currency: false },
    },
  },
};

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
