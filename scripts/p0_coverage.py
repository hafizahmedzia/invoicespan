"""Independently check the explanations and BT maps against the pinned official sources.

python3 scripts/p0_coverage.py BASE, with ISPAN_RULES_DIR holding every pack and BASE:
  peppol-3.0.22/, peppol-3.1.0/              rules/sch and structure/syntax of each release
  xrechnung-config/, xrechnung-schematron/   from scripts/v1_sources.py

For every profile: the fatal rules of the sources and of the installed pack are the same
set, every one of them has an explanation, each business term is one that the official
binding or the rule itself names, each element path exists, and no official text is copied.

For a reviewer, ... BASE --show PROFILE@VERSION REGEX prints the official rules with our text.
"""
from collections import defaultdict
from pathlib import Path
import os
import re
import sys
import tomllib
import xml.etree.ElementTree as ET

TERM = re.compile(r"\bB[TG]-[0-9]+\b")
NAME = r"c[ab]c:[A-Za-z]+"
PATHS = re.compile(rf"{NAME}(?:/{NAME})*")
XSL = "{http://www.w3.org/1999/XSL/Transform}"
PACK = Path("rules-pack")
# All that a rule message may take from an invoice. Only @mimeCode is a value of it, and not
# a private one; anything else needs a look at what core/src/mask.rs hides.
INSERTED = {"name()", "$XR-SKONTO-REGEX", "@mimeCode"}
# An element of one document type, and what a text that names it must also name.
COUNTERPART = {"cac:InvoiceLine": "cac:CreditNoteLine", "cbc:InvoicedQuantity": "cbc:CreditedQuantity",
               "cbc:InvoiceTypeCode": "cbc:CreditNoteTypeCode"}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def flat(text):
    return " ".join((text or "").split())


def compiled(folder):
    """(stylesheet, ID) -> flag, message, test and context, from compiled Schematron."""
    rules = {}
    for path in sorted(folder.rglob("*.xsl*")):
        for template in ET.parse(path).iter(XSL + "template"):
            lets = {v.get("name"): flat(v.get("select")) for v in template.iter(XSL + "variable")}
            for node in template.iterfind(".//{*}failed-assert"):
                attrs = dict(node.attrib)
                attrs.update((a.get("name"), flat("".join(a.itertext()))) for a in node.findall(XSL + "attribute"))
                if "id" in attrs:
                    text = node.find("{*}text")
                    for part in text.iter():
                        plain = part is text or part.tag == XSL + "text"
                        require(plain or part.get("select") in INSERTED, f"{attrs['id']}: message shows {part.attrib}")
                    rules[path.stem.removesuffix("-validation"), attrs["id"]] = {
                        "flag": attrs.get("flag") or "fatal", "message": flat("".join(text.itertext())),
                        "test": flat(attrs.get("test")), "context": flat(template.get("match")),
                        "lets": " ".join(v for k, v in lets.items() if re.search(rf"\${k}\b", attrs.get("test") or ""))}
    return rules


def schematron(path):
    rules = {}
    for node in ET.parse(path).iterfind(".//{*}assert"):
        if node.get("id"):
            rules[path.stem.removesuffix("-validation"), node.get("id")] = node.get("flag") or "fatal"
    return rules


def syntax(root):
    """Rule -> business terms, and every parent/child pair of the official UBL syntax binding."""
    folder = root / "structure/syntax"
    terms, pairs = defaultdict(set), set()

    def walk(node, parent):
        name = flat(node.findtext("{*}Term"))
        pairs.add((parent, name))
        refs = node.findall("{*}Reference")
        found = {part.strip() for ref in refs if ref.get("type") == "BUSINESS_TERM" for part in (ref.text or "").split(",")}
        for ref in refs:
            if ref.get("type") == "RULE":
                terms[flat(ref.text)].update(found)
        children(node, name)

    def children(node, name):
        for child in node:
            kind = child.tag.rsplit("}", 1)[-1]
            if kind in ("Element", "Document"):
                walk(child, name)
            elif kind == "Include":
                included = ET.parse(folder / flat(child.text)).getroot()
                if included.tag.endswith("}Element"):
                    walk(included, name)
                else:
                    children(included, name)

    for document in ("ubl-invoice.xml", "ubl-creditnote.xml"):
        children(ET.parse(folder / document).getroot(), "")
    # payment.xml is an official part that neither document includes; its links count too.
    for part in sorted((folder / "part").glob("*.xml")):
        walk(ET.parse(part).getroot(), "")
    return terms, pairs


def evidence(base, cache):
    """Profile -> rules, business terms and known element pairs."""
    result, shared = {}, defaultdict(set)
    known = set()
    for version in ("3.0.22", "3.1.0"):
        root = base / f"peppol-{version}"
        rules = compiled(cache / f"rules/peppol-bis-billing-ubl-{version}")
        official = {}
        for sheet in ("CEN-EN16931-UBL", "PEPPOL-EN16931-UBL"):
            official.update(schematron(root / "rules/sch" / (sheet + ".sch")))
        require({k: r["flag"] for k, r in rules.items()} == official, f"{version}: pack and release differ")
        terms, pairs = syntax(root)
        known |= pairs
        for rule, found in terms.items():
            shared[rule] |= found
        result[f"peppol@{version}"] = rules, terms
    names = "EN16931-UBL", "XRechnung-UBL"
    rules = {k: r for k, r in compiled(cache / "rules/xrechnung-3.0.2").items() if k[0] in names}
    config = base / "xrechnung-config/resources"
    official = compiled(config / "ubl/2.1/xsl") | compiled(config / "xrechnung/3.0.2/xsl")
    require(rules == {k: r for k, r in official.items() if k[0] in names}, "xrechnung: pack and release differ")
    source = next((base / "xrechnung-schematron").rglob("XRechnung-UBL-validation.sch"))
    own = {k: v for k, v in schematron(source).items()}
    require(own and own == {k: rules[k]["flag"] for k in own}, "xrechnung: Schematron and release differ")
    # The CEN rules are the same rules, so the Peppol binding of their fields holds here too.
    result["xrechnung@3.0.2"] = rules, shared
    return result, known


def normalized(text):
    return " ".join(re.findall(r"[a-z0-9]+", text.casefold()))


def verify(entries, mapping, rules, bindings, known):
    require(entries and entries.keys() == mapping.keys(), "different keys")
    for rid, entry in entries.items():
        key = entry["stylesheet"], rid
        require(key in rules, f"{rid}: unknown ID or stylesheet")
        rule = rules[key]
        require(rule["flag"] == "fatal", f"{rid}: not fatal")
        message, terms = rule["message"], set(mapping[rid])
        require(terms <= bindings.get(rid, set()) | set(TERM.findall(message)), f"{rid}: unbound BT/BG")
        text = " ".join(entry[k] for k in ("title", "why", "fix"))
        # Remove an optional [rule-id] prefix, so dropping it cannot hide a copied message.
        body = re.sub(r"^\s*\[[^]]+\]\s*-?\s*", "", message)
        require(normalized(body) and normalized(body) not in normalized(text), f"{rid}: copied message")
        require(set(TERM.findall(text)) <= terms, f"{rid}: unmapped BT/BG in text")
        own = set()
        for path in PATHS.findall(re.sub(r"\[[^]]*\]", "", " ".join(rule[k] for k in ("test", "lets", "context", "message")))):
            steps = path.split("/")
            own |= set(zip(steps, steps[1:])) | {("", step) for step in steps}
        for path in PATHS.findall(text):
            steps = path.split("/")
            require(all((a, b) in known or (a, b) in own for a, b in zip(steps, steps[1:]))
                    and all(any(b == step for _, b in known | own) for step in steps), f"{rid}: no such path {path}")
        kinds = set(re.findall(r":(Invoice|CreditNote)\b", rule["context"]))
        for one, other in COUNTERPART.items():
            if len(kinds) == 1:  # the rule never sees the other kind of document
                wrong = other if kinds == {"Invoice"} else one
                require(wrong not in text, f"{rid}: {wrong} is of the other document")
            else:
                require(one not in text or other in text, f"{rid}: {one} without {other}")
    return len(entries), sum(map(len, mapping.values()))


def negative_tests(rules, bindings, known):
    # Self-authored entries. The copy control substitutes a message in memory only.
    sheet, rid = next(k for k, r in rules.items() if r["flag"] == "fatal")
    warning = next(k for k, r in rules.items() if r["flag"] == "warning")
    invoice = next(k for k, r in rules.items() if r["flag"] == "fatal"
                   and set(re.findall(r":(Invoice|CreditNote)\b", r["context"])) == {"Invoice"})
    entry = {"title": "Example", "why": "Example reason", "fix": "Example suggestion"}
    controls = [
        ((sheet, "XX-FAKE"), [], {}, "unknown ID"),
        (warning, [], {}, "not fatal"),
        ((next(s for s, _ in rules if s != sheet), rid), [], {}, "stylesheet"),
        ((sheet, rid), ["BT-999999"], {}, "unbound"),
        ((sheet, rid), [], {"why": rules[sheet, rid]["message"]}, "copied message"),
        ((sheet, rid), [], {"fix": "See BT-999999"}, "unmapped"),
        ((sheet, rid), [], {"fix": "Fill cbc:NoSuchName"}, "no such path"),
        ((sheet, rid), [], {"fix": "Fill cac:PaymentMeans/cbc:RegistrationName"}, "no such path"),
        ((sheet, rid), [], {"fix": "Fill cac:InvoiceLine/cbc:ID"}, "without cac:CreditNoteLine"),
        (invoice, [], {"fix": "Fill cac:CreditNoteLine/cbc:ID"}, "of the other document"),
    ]
    for (style, rule), terms, changes, error in controls:
        try:
            verify({rule: dict(entry, stylesheet=style, **changes)}, {rule: terms}, rules, bindings, known)
        except ValueError as exc:
            require(error in str(exc), f"unexpected control failure: {exc}")
        else:
            raise AssertionError(f"negative control accepted: {error}")
    print(f"{len(controls)}/{len(controls)} negative controls rejected")


def same_text(texts, sources):
    """One rule with one test in one context has one explanation, whatever the profile.

    A text that speaks of Peppol is no help in an XRechnung, so that profile has its own.
    """
    first, compared = {}, 0
    for spec, entries in texts.items():
        for rid, entry in entries.items():
            rule = sources[spec][0][entry["stylesheet"], rid]
            key = rid, rule["test"], rule["context"]
            text = [entry[k] for k in ("title", "why", "fix")]
            if spec.startswith("xrechnung"):
                require("Peppol" not in " ".join(text), f"{rid}: speaks of Peppol in {spec}")
                if "Peppol" in " ".join(first.get(key, [])):
                    continue
            compared += key in first
            require(first.setdefault(key, text) == text, f"{rid}: different text in {spec}")
    return compared


def show(spec, pattern, sources):
    """For a reviewer: the official rule above our text. On screen only, never for the repository."""
    profile = next(p for p in tomllib.loads((PACK / "profiles.toml").read_text())["profile"]
                   if f"{p['id']}@{p['version']}" == spec)
    entries, terms = (tomllib.loads((PACK / profile[k]).read_text())["rule"] for k in ("explanations", "bt_map"))
    for rid, entry in entries.items():
        if re.search(pattern, rid):
            rule = sources[spec][0][entry["stylesheet"], rid]
            print(f"\n== {rid}  {','.join(terms[rid])}")
            print(*(f"  {k:8}{rule[k]}" for k in ("message", "context", "test", "lets") if rule[k]), sep="\n")
            print(*(f"  {k.upper():8}{entry[k]}" for k in ("title", "why", "fix")), sep="\n")


if __name__ == "__main__":
    sources, known_pairs = evidence(Path(sys.argv[1]), Path(os.environ["ISPAN_RULES_DIR"]))
    if sys.argv[2:3] == ["--show"]:
        sys.exit(show(sys.argv[3], sys.argv[4], sources))
    texts = {}
    for profile in tomllib.loads((PACK / "profiles.toml").read_text())["profile"]:
        spec = f"{profile['id']}@{profile['version']}"
        files = [tomllib.loads((PACK / profile[key]).read_text()) for key in ("explanations", "bt_map")]
        for data in files:
            require((data["schema"], data["profile"], data["version"]) == (1, profile["id"], profile["version"]), "metadata")
        official, bound = sources[spec]
        if not texts:
            negative_tests(official, bound, known_pairs)
        texts[spec] = files[0]["rule"]
        count, linked = verify(texts[spec], files[1]["rule"], official, bound, known_pairs)
        fatal = {rid for (_, rid), rule in official.items() if rule["flag"] == "fatal"}
        missing = sorted(fatal - texts[spec].keys())
        require(not missing, f"{spec}: no explanation for {missing}")
        print(f"{spec}: {count} of {len(fatal)} fatal rules explained, {linked} BT/BG links, {len(official)} rules")
    print(f"{same_text(texts, sources)} entries checked for one text per rule and test")
