"""Do what the explanation says to a broken synthetic invoice, and see that the rule is gone.

python3 scripts/v1_fixes.py, with ISPAN_RULES_DIR holding every pack and target/debug/ispan built.

Each case breaks a good invoice, so that its rule fails, and then takes the steps of the fix. The
rule must be gone and no other fatal rule may be new. The case names our fix word for word: who
changes that text has to look at the steps again.

The worked examples of the website (rules-pack/examples.json) get the same treatment, in UBL and in
CII: an invoice with these amounts passes, and with the wrong one that very rule fails.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import copy
import json
import os
import subprocess
import tempfile
import tomllib
import xml.etree.ElementTree as ET

ISPAN = Path("target/debug/ispan").resolve()
INVOICES = Path("core/tests/fixtures")
UBL = "urn:oasis:names:specification:ubl:schema:xsd:"
UNECE = "urn:un:unece:uncefact:data:standard:"
NAMES = {"cac": UBL + "CommonAggregateComponents-2", "cbc": UBL + "CommonBasicComponents-2",
         "rsm": UNECE + "CrossIndustryInvoice:100", "udt": UNECE + "UnqualifiedDataType:100",
         "ram": UNECE + "ReusableAggregateBusinessInformationEntity:100"}
for prefix, name in NAMES.items():
    ET.register_namespace(prefix, name)


class Invoice:
    """One invoice with the few changes that the cases need. A path starts anywhere below the root."""

    def __init__(self, name):
        self.root = ET.parse(INVOICES / name).getroot()

    def all(self, path):
        found = self.root.findall(".//" + path, NAMES)
        assert found, f"no {path}"
        return found

    def parent(self, node):
        return next(p for p in self.root.iter() if node in list(p))

    def cut(self, path):
        """Remove the last one."""
        node = self.all(path)[-1]
        self.parent(node).remove(node)

    def double(self, path):
        node = self.all(path)[-1]
        parent = self.parent(node)
        parent.insert(list(parent).index(node), copy.deepcopy(node))

    def set(self, path, value):
        for node in self.all(path):
            node.text = value

    def attribute(self, path, name, value):
        self.all(path)[0].set(name, value)

    def put(self, path, xml, inside=False):
        """New elements after the first match, or as its first children."""
        spaces = " ".join(f'xmlns:{p}="{n}"' for p, n in NAMES.items())
        node = self.all(path)[0]
        parent = node if inside else self.parent(node)
        place = 0 if inside else list(parent).index(node) + 1
        for new in reversed(ET.fromstring(f"<x {spaces}>{xml}</x>")):
            parent.insert(place, new)


P, OLD, X, E = "peppol@3.1.0", "peppol@3.0.22", "xrechnung@3.0.2", "en16931@1.3.16"
UBL_IN, XR_IN, CII_IN = "example.xml", "xrechnung.xml", "cii.xml"
BUYER = "cac:AccountingCustomerParty/cac:Party"
SELLER = "cac:AccountingSupplierParty/cac:Party"
TOTALS = "ram:SpecifiedTradeSettlementHeaderMonetarySummation"
LINE_TAX = "ram:SpecifiedLineTradeSettlement/ram:ApplicableTradeTax"
PARTY = ('<cac:Party><cbc:EndpointID schemeID="0088">0000000000017</cbc:EndpointID><cac:PostalAddress><cac:Country>'
         "<cbc:IdentificationCode>AT</cbc:IdentificationCode></cac:Country></cac:PostalAddress><cac:PartyLegalEntity>"
         "<cbc:RegistrationName>XX00TEST Party 2</cbc:RegistrationName></cac:PartyLegalEntity></cac:Party>")


def allowance(kind, code, rate):
    return (f"<ram:SpecifiedTradeAllowanceCharge><ram:ChargeIndicator><udt:Indicator>{kind}</udt:Indicator></ram:ChargeIndicator>"
            "<ram:ActualAmount>0.00</ram:ActualAmount><ram:Reason>Example</ram:Reason><ram:CategoryTradeTax><ram:TypeCode>VAT</ram:TypeCode>"
            f"<ram:CategoryCode>{code}</ram:CategoryCode>{rate}</ram:CategoryTradeTax></ram:SpecifiedTradeAllowanceCharge>")


def no_vat(i):
    """The CII invoice, not subject to VAT, with a document-level allowance of 0 in category S."""
    for path in (LINE_TAX, "ram:ApplicableHeaderTradeSettlement/ram:ApplicableTradeTax"):
        i.set(path + "/ram:CategoryCode", "O")
        i.cut(path + "/ram:RateApplicablePercent")
    i.set("ram:CalculatedAmount", "0.00")
    i.put("ram:ApplicableHeaderTradeSettlement/ram:ApplicableTradeTax/ram:TypeCode", "<ram:ExemptionReason>Example</ram:ExemptionReason>")
    i.put("ram:ApplicableHeaderTradeSettlement/ram:ApplicableTradeTax", allowance("false", "S", "<ram:RateApplicablePercent>19</ram:RateApplicablePercent>"))
    i.put(TOTALS + "/ram:LineTotalAmount", "<ram:AllowanceTotalAmount>0.00</ram:AllowanceTotalAmount>")
    i.set("ram:TaxTotalAmount", "0.00")
    for path in ("ram:GrandTotalAmount", "ram:DuePayableAmount"):
        i.set(path, "10.00")
    for party in ("ram:SellerTradeParty", "ram:BuyerTradeParty"):
        i.cut(party + "/ram:SpecifiedTaxRegistration")
    i.put("ram:SellerTradeParty/ram:Name", "<ram:SpecifiedLegalOrganization><ram:ID>XX00TEST</ram:ID></ram:SpecifiedLegalOrganization>")


def category_o(i):
    i.set("ram:CategoryTradeTax/ram:CategoryCode", "O")
    i.cut("ram:CategoryTradeTax/ram:RateApplicablePercent")


def ten_for_ten(quantity, amount, price, base):
    """Ten pieces, at a price of 10.00 for ten: the line is worth 10.00, not 100.00."""
    def damage(i):
        i.set(quantity, "10")
        i.put(price, base)
        i.cut(amount)
    return damage


UBL_TEN = ten_for_ten("cbc:CreditedQuantity", "cac:CreditNoteLine/cbc:LineExtensionAmount", "cac:Price/cbc:PriceAmount",
                      '<cbc:BaseQuantity unitCode="C62">10</cbc:BaseQuantity>')
CII_TEN = ten_for_ten("ram:BilledQuantity", "ram:SpecifiedTradeSettlementLineMonetarySummation/ram:LineTotalAmount",
                      "ram:NetPriceProductTradePrice/ram:ChargeAmount", '<ram:BasisQuantity unitCode="C62">10</ram:BasisQuantity>')


def line_amount(i):
    i.put("cbc:CreditedQuantity", f'<cbc:LineExtensionAmount currencyID="EUR">{10 * 10 / 10:.2f}</cbc:LineExtensionAmount>')


# (profile, invoice, rule, our fix, how to break the invoice, the steps of the fix)
CASES = [
    (P, UBL_IN, "PEPPOL-EN16931-R210", "Give exactly one cac:Party with the details of the buyer in cac:AccountingCustomerParty.",
     lambda i: i.cut(BUYER), lambda i: i.put("cac:AccountingCustomerParty", PARTY, inside=True)),
    (P, "credit-note.xml", "PEPPOL-EN16931-R141", "Give exactly one cac:Party with the details of the buyer in cac:AccountingCustomerParty.",
     lambda i: i.cut(BUYER), lambda i: i.put("cac:AccountingCustomerParty", PARTY, inside=True)),
    (P, UBL_IN, "PEPPOL-EN16931-R229", "Give exactly one cac:AccountingSupplierParty/cac:Party/cbc:EndpointID with the seller's Peppol ID, and its schemeID from the EAS code list.",
     lambda i: i.cut(SELLER + "/cbc:EndpointID"),
     lambda i: i.put(SELLER, '<cbc:EndpointID schemeID="0088">0000000000000</cbc:EndpointID>', inside=True)),
    (P, UBL_IN, "PEPPOL-EN16931-R242", "Keep exactly one cac:Item/cac:ClassifiedTaxCategory on the line; split the line if its parts are taxed differently.",
     lambda i: i.double("cac:Item/cac:ClassifiedTaxCategory"),
     lambda i: i.cut("cac:Item/cac:ClassifiedTaxCategory")),
    (P, UBL_IN, "PEPPOL-EN16931-R274", "Give exactly one cbc:DocumentCurrencyCode, with the three-letter ISO 4217 code, for example EUR.",
     lambda i: i.cut("cbc:DocumentCurrencyCode"), lambda i: i.put("cbc:InvoiceTypeCode", "<cbc:DocumentCurrencyCode>EUR</cbc:DocumentCurrencyCode>")),
    (P, UBL_IN, "PEPPOL-EN16931-R227", "Give exactly one cac:Country, with the two-letter code in cbc:IdentificationCode, in cac:AccountingSupplierParty/cac:Party/cac:PostalAddress.",
     lambda i: i.cut(SELLER + "/cac:PostalAddress/cac:Country"),
     lambda i: i.put(SELLER + "/cac:PostalAddress/cbc:CityName", "<cac:Country><cbc:IdentificationCode>AT</cbc:IdentificationCode></cac:Country>")),
    (P, UBL_IN, "PEPPOL-EN16931-R248", "Give exactly one cac:Item/cbc:Name of the line, with a short name of the item or service.",
     lambda i: i.cut("cac:Item/cbc:Name"), lambda i: i.put("cac:Item", "<cbc:Name>Example item</cbc:Name>", inside=True)),
    (OLD, UBL_IN, "BR-06", "Fill cac:AccountingSupplierParty/cac:Party/cac:PartyLegalEntity/cbc:RegistrationName with the seller's legal name.",
     lambda i: i.cut(SELLER + "/cac:PartyLegalEntity/cbc:RegistrationName"),
     lambda i: i.put(SELLER + "/cac:PartyLegalEntity", "<cbc:RegistrationName>XX00TEST Party 1</cbc:RegistrationName>", inside=True)),
    (OLD, UBL_IN, "BR-CO-13", "Recalculate cbc:TaxExclusiveAmount from cbc:LineExtensionAmount, cbc:AllowanceTotalAmount and cbc:ChargeTotalAmount.",
     lambda i: i.set("cbc:TaxExclusiveAmount", "11.00"), lambda i: i.set("cbc:TaxExclusiveAmount", "10.00")),
    (OLD, UBL_IN, "BR-CO-15", "Set cbc:TaxInclusiveAmount to cbc:TaxExclusiveAmount plus the cac:TaxTotal/cbc:TaxAmount in the invoice currency, rounded to two decimals.",
     lambda i: i.set("cbc:TaxInclusiveAmount", "13.00"), lambda i: i.set("cbc:TaxInclusiveAmount", "12.00")),
    (OLD, UBL_IN, "PEPPOL-EN16931-R002", "Put the text together in one document-level cbc:Note.",
     lambda i: i.put("cbc:InvoiceTypeCode", "<cbc:Note>One</cbc:Note><cbc:Note>Two</cbc:Note>"),
     lambda i: (i.cut("cbc:Note"), i.set("cbc:Note", "One Two"))),
    (OLD, UBL_IN, "UBL-SR-48", "Keep exactly one cac:Item/cac:ClassifiedTaxCategory on the line; split the line if its parts are taxed differently.",
     lambda i: i.double("cac:Item/cac:ClassifiedTaxCategory"),
     lambda i: i.cut("cac:Item/cac:ClassifiedTaxCategory")),
    (X, XR_IN, "BR-DE-15", "Fill cbc:BuyerReference with the Leitweg-ID or the other reference that you got from the buyer.",
     lambda i: i.cut("cbc:BuyerReference"),
     lambda i: i.put("cbc:DocumentCurrencyCode", "<cbc:BuyerReference>EXAMPLE</cbc:BuyerReference>")),
    (X, CII_IN, "BR-DE-15", "Fill ram:BuyerReference with the Leitweg-ID or the other reference that you got from the buyer.",
     lambda i: i.cut("ram:BuyerReference"),
     lambda i: i.put("ram:ApplicableHeaderTradeAgreement", "<ram:BuyerReference>EXAMPLE</ram:BuyerReference>", inside=True)),
    (E, CII_IN, "BR-O-13", "Set ram:CategoryTradeTax/ram:CategoryCode to O in every ram:SpecifiedTradeAllowanceCharge, or bill the other items in a separate invoice.",
     no_vat, category_o),
    (E, CII_IN, "BR-O-14", "Set ram:CategoryTradeTax/ram:CategoryCode to O in every ram:SpecifiedTradeAllowanceCharge, or bill the other items in a separate invoice.",
     no_vat, category_o),
    (E, CII_IN, "BR-53", "Give a ram:TaxTotalAmount with currencyID equal to ram:TaxCurrencyCode, or remove ram:TaxCurrencyCode if it is the same as ram:InvoiceCurrencyCode.",
     lambda i: i.put("ram:ApplicableHeaderTradeSettlement", "<ram:TaxCurrencyCode>SEK</ram:TaxCurrencyCode>", inside=True),
     lambda i: i.put("ram:TaxTotalAmount", '<ram:TaxTotalAmount currencyID="SEK">20.00</ram:TaxTotalAmount>')),
    (E, CII_IN, "BR-53", "Give a ram:TaxTotalAmount with currencyID equal to ram:TaxCurrencyCode, or remove ram:TaxCurrencyCode if it is the same as ram:InvoiceCurrencyCode.",
     lambda i: i.put("ram:ApplicableHeaderTradeSettlement", "<ram:TaxCurrencyCode>EUR</ram:TaxCurrencyCode>", inside=True),
     lambda i: i.cut("ram:TaxCurrencyCode")),
    (E, CII_IN, "BR-CO-15", "Set ram:GrandTotalAmount to ram:TaxBasisTotalAmount plus the ram:TaxTotalAmount in the invoice currency, rounded to two decimals.",
     lambda i: i.set("ram:GrandTotalAmount", "12.90"), lambda i: i.set("ram:GrandTotalAmount", "11.90")),
    (P, "credit-note.xml", "PEPPOL-EN16931-R179", "Give exactly one cbc:LineExtensionAmount in the line, with quantity x (net price / price base quantity, 1 if absent), plus charges and minus allowances of the line.",
     UBL_TEN, line_amount),
    (OLD, "credit-note.xml", "BR-24", "Add cbc:LineExtensionAmount to the line, with quantity x (net price / price base quantity, 1 if absent), plus charges and minus allowances of the line.",
     UBL_TEN, line_amount),
    (E, CII_IN, "BR-24", "Add ram:SpecifiedTradeSettlementLineMonetarySummation/ram:LineTotalAmount to the line, with quantity x (net price / price base quantity, 1 if absent), plus charges and minus allowances of the line.",
     CII_TEN, lambda i: i.put("ram:SpecifiedTradeSettlementLineMonetarySummation", f"<ram:LineTotalAmount>{10 * 10 / 10:.2f}</ram:LineTotalAmount>", inside=True)),
    (E, UBL_IN, "BR-CO-10", "Set cac:LegalMonetaryTotal/cbc:LineExtensionAmount to the sum of all cac:InvoiceLine/cbc:LineExtensionAmount values (cac:CreditNoteLine in a credit note).",
     lambda i: i.set("cac:LegalMonetaryTotal/cbc:LineExtensionAmount", "9.00"),
     lambda i: i.set("cac:LegalMonetaryTotal/cbc:LineExtensionAmount", "10.00")),
]


def fatal(invoice, profile, folder, name):
    path = folder / name
    path.write_bytes(ET.tostring(invoice.root, encoding="utf-8", xml_declaration=True))
    done = subprocess.run([ISPAN, "check", path, "--profile", profile, "--format", "json"], capture_output=True, timeout=60)
    (document,) = json.loads(done.stdout)["documents"]
    assert document["error"] is None, (name, document["error"])
    return {f["rule_id"] or f["source"]: f for f in document["findings"] if f["severity"] == "FATAL"}


def explanation(profile, invoice, rule):
    kind, version = profile.split("@")
    folder = "cii/" if invoice == CII_IN else ""
    return tomllib.loads(Path(f"rules-pack/explanations/{folder}{kind}-{version}.toml").read_text())["rule"][rule]["fix"]


def run(folder, number, case):
    profile, name, rule, text, damage, fix = case
    ours = explanation(profile, name, rule)
    assert text == ours, f"{rule}: the fix is now {ours!r}; look at the steps of its case"
    invoice = Invoice(name)
    before = fatal(invoice, profile, folder, f"{number}-good.xml")
    damage(invoice)
    broken = fatal(invoice, profile, folder, f"{number}-broken.xml")
    assert rule in broken and rule not in before, f"{rule}: not broken, only {sorted(broken)}"
    fix(invoice)
    after = fatal(invoice, profile, folder, f"{number}-fixed.xml")
    assert after.keys() <= before.keys(), f"{rule} in {profile}: after the fix still {sorted(after.keys() - before.keys())}"
    return f"{profile} {rule}: fixed"


# What the invoice of each example holds: lines with their VAT rate, allowances, charges, paid before.
EXAMPLES = {
    "BR-CO-10": ([(600, 19), (450, 19)], [], [], 0),
    "BR-CO-11": ([(1000, 19)], [60, 40], [], 0),
    "BR-CO-12": ([(1000, 19)], [], [30, 20], 0),
    "BR-CO-13": ([(1050, 19)], [100], [50], 0),
    "BR-CO-14": ([(900, 19), (100, 7)], [], [], 0),
    "BR-CO-15": ([(1000, 19)], [], [], 0),
    "BR-CO-16": ([(1000, 19)], [], [], 200),
    "BR-CO-17": ([(1000, 19)], [], [], 0),
}


def example_invoice(syntax, lines, allowances, charges, paid):
    """One of our invoices with other lines and totals that fit together."""
    ubl = syntax == "UBL"
    text = (INVOICES / (UBL_IN if ubl else CII_IN)).read_text()

    def money(name, amount):
        return f'<{name} currencyID="EUR">{amount:.2f}</{name}>' if ubl or "TaxTotal" in name else f"<{name}>{amount:.2f}</{name}>"

    def between(start, end, new):
        nonlocal text
        a, b = text.index(start), text.rindex(end) + len(end)
        text = text[:a] + new + text[b:]

    def vat(rate):
        return f"<cbc:ID>S</cbc:ID><cbc:Percent>{rate}</cbc:Percent><cac:TaxScheme><cbc:ID>VAT</cbc:ID></cac:TaxScheme>"

    basis = {}
    for amount, rate in [*lines, *((-a, 19) for a in allowances), *((c, 19) for c in charges)]:
        basis[rate] = basis.get(rate, 0) + amount
    net = sum(basis.values())
    tax = sum(b * r / 100 for r, b in basis.items())
    lines_sum, less, more = sum(a for a, _ in lines), sum(allowances), sum(charges)
    extras = [("false", a) for a in allowances] + [("true", c) for c in charges]
    if ubl:
        a = text.index("  <cac:InvoiceLine>")
        line = text[a:text.index("</Invoice>")]
        between("  <cac:InvoiceLine>", "</cac:InvoiceLine>", "".join(
            line.replace("<cbc:ID>1<", f"<cbc:ID>{n}<").replace(">10.00<", f">{amount:.2f}<").replace("<cbc:Percent>20<", f"<cbc:Percent>{rate}<")
            for n, (amount, rate) in enumerate(lines, 1)))
        between("<cac:TaxTotal>", "</cac:LegalMonetaryTotal>", "".join(
            f"<cac:AllowanceCharge><cbc:ChargeIndicator>{kind}</cbc:ChargeIndicator><cbc:AllowanceChargeReason>Example</cbc:AllowanceChargeReason>"
            f"{money('cbc:Amount', amount)}<cac:TaxCategory>{vat(19)}</cac:TaxCategory></cac:AllowanceCharge>" for kind, amount in extras)
            + "<cac:TaxTotal>" + money("cbc:TaxAmount", tax) + "".join(
                f"<cac:TaxSubtotal>{money('cbc:TaxableAmount', b)}{money('cbc:TaxAmount', b * r / 100)}<cac:TaxCategory>{vat(r)}</cac:TaxCategory></cac:TaxSubtotal>"
                for r, b in basis.items())
            + "</cac:TaxTotal><cac:LegalMonetaryTotal>" + "".join(money("cbc:" + n, a) for n, a in (
                ("LineExtensionAmount", lines_sum), ("TaxExclusiveAmount", net), ("TaxInclusiveAmount", net + tax), ("AllowanceTotalAmount", less),
                ("ChargeTotalAmount", more), ("PrepaidAmount", paid), ("PayableAmount", net + tax - paid)))
            + "</cac:LegalMonetaryTotal>")
    else:
        start, end = "<ram:IncludedSupplyChainTradeLineItem>", "</ram:IncludedSupplyChainTradeLineItem>"
        line = text[text.index(start):text.index(end) + len(end)]
        between(start, end, "".join(
            line.replace("<ram:LineID>1<", f"<ram:LineID>{n}<").replace(">10.00<", f">{amount:.2f}<").replace(">19<", f">{rate}<")
            for n, (amount, rate) in enumerate(lines, 1)))
        a = text.index("<ram:ApplicableTradeTax>", text.index("<ram:ApplicableHeaderTradeSettlement>"))
        header = text[a:]
        text = text[:a] + "".join(
            f"<ram:ApplicableTradeTax>{money('ram:CalculatedAmount', b * r / 100)}<ram:TypeCode>VAT</ram:TypeCode>{money('ram:BasisAmount', b)}"
            f"<ram:CategoryCode>S</ram:CategoryCode><ram:RateApplicablePercent>{r}</ram:RateApplicablePercent></ram:ApplicableTradeTax>"
            for r, b in basis.items()) + "".join(
            allowance(kind, "S", "<ram:RateApplicablePercent>19</ram:RateApplicablePercent>").replace(">0.00<", f">{amount:.2f}<") for kind, amount in extras
            ) + header[header.index("<ram:SpecifiedTradePaymentTerms>"):]
        between(f"<{TOTALS}>", f"</{TOTALS}>", f"<{TOTALS}>" + "".join(money("ram:" + n, a) for n, a in (
            ("LineTotalAmount", lines_sum), ("ChargeTotalAmount", more), ("AllowanceTotalAmount", less), ("TaxBasisTotalAmount", net),
            ("TaxTotalAmount", tax), ("GrandTotalAmount", net + tax), ("TotalPrepaidAmount", paid), ("DuePayableAmount", net + tax - paid))) + f"</{TOTALS}>")
    invoice = Invoice(UBL_IN)
    invoice.root = ET.fromstring(text.encode())
    return invoice


def run_example(folder, rule, syntax):
    example = SITE[rule]
    right = sum(-r["cents"] if r.get("sign") == "-" else r["cents"] for r in example["rows"])
    right = right * example.get("rate", {"percent": 100})["percent"] / 100
    place = example["places"][syntax]
    path = f"{place['parent']}/{place['element']}"
    invoice = example_invoice(syntax, *EXAMPLES[rule])
    name = f"{rule}-{syntax}"
    found = {n.text for n in invoice.all(path)}
    assert found == {f"{right / 100:.2f}"}, f"{name}: the page says {right / 100:.2f}, the invoice has {found}"
    good = fatal(invoice, E, folder, name + "-good.xml")
    assert not good, f"{name}: the right amounts fail {sorted(good)}"
    wrong = f"{example['wrong'] / 100:.2f}"
    invoice.set(path, wrong)
    broken = fatal(invoice, E, folder, name + "-wrong.xml")
    assert rule in broken, f"{name}: {wrong} does not fail the rule, only {sorted(broken)}"
    if rule == "BR-CO-15":
        # Somebody who makes this mistake asks for the wrong total too. Nothing else shows it then.
        invoice.set("cbc:PayableAmount" if syntax == "UBL" else "ram:DuePayableAmount", wrong)
        broken = fatal(invoice, E, folder, name + "-due.xml")
        assert broken.keys() == {rule}, f"{name}: with the same amount due {sorted(broken)}"
    return f"example {rule} in {syntax}: wrong fails, right passes"


SITE = json.loads(Path("rules-pack/examples.json").read_text())


if __name__ == "__main__":
    assert SITE.keys() == EXAMPLES.keys(), "an example of the website has no invoice here"
    with tempfile.TemporaryDirectory() as temp, ThreadPoolExecutor(min(4, os.cpu_count() or 1)) as pool:
        jobs = [pool.submit(run, Path(temp), n, case) for n, case in enumerate(CASES)]
        jobs += [pool.submit(run_example, Path(temp), rule, syntax) for rule in EXAMPLES for syntax in ("UBL", "CII")]
        failed = 0
        for job in jobs:
            try:
                print(job.result())
            except AssertionError as problem:
                failed += 1
                print("FAILED", problem)
    print(f"{len(jobs) - failed} of {len(jobs)} hold: {len(CASES)} fixes, {len(jobs) - len(CASES)} examples")
    raise SystemExit(bool(failed))
