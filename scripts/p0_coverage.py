"""Independently check the explanations and BT maps against the pinned official sources.

python3 scripts/p0_coverage.py BASE, with ISPAN_RULES_DIR holding every pack and BASE:
  peppol-3.0.22/, peppol-3.1.0/              rules/sch and structure/syntax of each release
  xrechnung-config/, xrechnung-schematron/   from scripts/v1_sources.py

For every profile and syntax: the fatal rules of the sources and of the installed pack are the
same set, with the CEN warnings that XRechnung raises to errors, every one of them has an
explanation, each business term is one that the official binding or the rule itself names, each
element path exists, and no official text is copied. CEN publishes no binding for CII that a
program can read; `by_field` says what counts as evidence there.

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
NAME = r"(?:c[ab]c|rsm|ram|udt|qdt):[A-Za-z]+"
PATHS = re.compile(rf"{NAME}(?:/{NAME})*")
XSD = "{http://www.w3.org/2001/XMLSchema}"
XSL = "{http://www.w3.org/1999/XSL/Transform}"
PACK = Path("rules-pack")
PACKAGE = "rules/xrechnung-3.0.2"
# All that a rule message may take from an invoice. Only @mimeCode is a value of it, and not
# a private one; anything else needs a look at what core/src/mask.rs hides.
SCENARIO = "{http://www.xoev.de/de/validator/framework/1/scenarios}"
# Another profile's name in a text is no help, so such a text is not shared.
FOREIGN = {"xrechnung": ("Peppol",), "en16931": ("Peppol", "XRechnung")}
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


def cii_schema(folder):
    """Every parent/child pair of elements that the official CII schema allows."""
    types, pairs, todo = {}, set(), []
    for path in folder.glob("*.xsd"):
        root = ET.parse(path).getroot()
        ours = {"CrossIndustryInvoice:100": "rsm", "ReusableAggregateBusinessInformationEntity:100": "ram",
                "UnqualifiedDataType:100": "udt", "QualifiedDataType:100": "qdt"}[root.get("targetNamespace").split("standard:")[1]]
        for kind in root.iterfind(XSD + "complexType"):
            types[f"{ours}:{kind.get('name')}"] = [(f"{ours}:{e.get('name')}", e.get("type")) for e in kind.iter(XSD + "element")]
        todo += [("", f"{ours}:{e.get('name')}", e.get("type")) for e in root.iterfind(XSD + "element")]
    seen = set()
    while todo:
        parent, name, kind = todo.pop()
        pairs.add((parent, name))
        if (name, kind) not in seen:
            seen.add((name, kind))
            todo += [(name, child, its) for child, its in types.get(kind, [])]
    return pairs


def by_field(rules, named):
    """Rule -> business terms, for CII: what official rules with this ID name, and what another
    official CII rule names that looks at the same element in the same parent."""
    every, last, direct = {}, {}, {}
    for (_, rid), rule in rules.items():
        read = []
        for part in ("context", "test", "lets"):
            text = rule[part]
            while (bare := re.sub(r"\[[^][]*\]", "", text)) != text:
                text = bare
            read.append([path.split("/") for path in PATHS.findall(text)])
        ends = {path[-1] for path in read[0]}
        tests = [[end, *path] if len(path) == 1 else path for path in read[1] + read[2] for end in ends or {""}]
        from_context = [(end, path[0]) for path in read[1] + read[2] for end in ends]
        last[rid] = {tuple(path[-2:]) for path in tests or read[0]}
        every[rid] = {pair for path in read[0] + tests for pair in zip(path, path[1:])} | set(from_context)
        direct[rid] = named[rid] | set(TERM.findall(rule["message"]))
    return {rid: direct[rid].union(*(direct[o] for o in direct if last[rid] & every[o])) for rid in direct}


def raised(scenarios, names):
    """Rules that one of the named scenarios makes an error, whatever flag they have."""
    found = [s for s in ET.parse(scenarios).getroot() if flat(s.findtext(SCENARIO + "name")) in names]
    require(len(found) == len(names), "scenario names")
    return {rid for s in found for n in s.iter(SCENARIO + "customLevel") if n.get("level") == "error"
            for rid in (n.text or "").split()}


def evidence(base, cache, profiles):
    """(profile, schema) -> rules, business terms and known element pairs."""
    result, shared, named = {}, defaultdict(set), defaultdict(set)
    known = {"ubl-2.1": set(), "cii-d16b": cii_schema(base / "xrechnung-config/resources/cii/16b/xsd")}
    for version in ("3.0.22", "3.1.0"):
        root = base / f"peppol-{version}"
        rules = compiled(cache / f"rules/peppol-bis-billing-ubl-{version}")
        official = {}
        for sheet in ("CEN-EN16931-UBL", "PEPPOL-EN16931-UBL"):
            official.update(schematron(root / "rules/sch" / (sheet + ".sch")))
        require({k: r["flag"] for k, r in rules.items()} == official, f"{version}: pack and release differ")
        terms, pairs = syntax(root)
        known["ubl-2.1"] |= pairs
        for rule, found in terms.items():
            shared[rule] |= found
        result[f"peppol@{version}", "ubl-2.1"] = rules, terms
    package, config = compiled(cache / PACKAGE), base / "xrechnung-config/resources"
    bindings = {"ubl-2.1": shared}
    for schema, kind, folder in (("ubl-2.1", "UBL", "ubl/2.1/xsl"), ("cii-d16b", "CII", "cii/16b/xsl")):
        names = f"EN16931-{kind}", f"XRechnung-{kind}"
        rules = {k: r for k, r in package.items() if k[0] in names}
        official = compiled(config / folder) | compiled(config / "xrechnung/3.0.2/xsl")
        require(rules == {k: r for k, r in official.items() if k[0] in names}, "xrechnung: pack and release differ")
        source = next((base / "xrechnung-schematron").rglob(names[1] + "-validation.sch"))
        own = schematron(source)
        require(own and own == {k: rules[k]["flag"] for k in own}, "xrechnung: Schematron and release differ")
        # The CEN rules are the same rules, so the Peppol binding of their fields holds here too.
        if kind == "UBL":
            for (_, rid), rule in rules.items():
                named[rid] |= shared[rid] | set(TERM.findall(rule["message"]))
        else:
            bindings[schema] = by_field(rules, named)
        result["en16931@1.3.16", schema] = {k: r for k, r in rules.items() if k[0] == names[0]}, bindings[schema]
        scenarios = next(s["scenarios"] for p, s in profiles if (p["id"], s["schema"]) == ("xrechnung", schema))
        errors = raised(base / "xrechnung-config/scenarios.xml", scenarios)
        require(errors and errors <= {rid for _, rid in rules}, "raised rules")
        result["xrechnung@3.0.2", schema] = {
            k: dict(r, flag="fatal") if k[1] in errors else r for k, r in rules.items()}, bindings[schema]
    return result, known


def normalized(text):
    return " ".join(re.findall(r"[a-z0-9]+", text.casefold()))


# A test that is always true, and one that asks for exactly one of something.
ALWAYS = re.compile(r"\(*(?:true\(\)|1 ?= ?1)\)*")
EXACTLY_ONE = re.compile(r"\(*count\([^()]+\)\s*=\s*1\)*")
ONE = re.compile(r"exactly one|repeated|more than one")


def verify(entries, mapping, rules, bindings, known):
    require(entries and entries.keys() == mapping.keys(), "different keys")
    for rid, entry in entries.items():
        key = entry["stylesheet"], rid
        require(key in rules, f"{rid}: unknown ID or stylesheet")
        rule = rules[key]
        require(rule["flag"] == "fatal", f"{rid}: not fatal")
        require((entry.get("active") is False) == bool(ALWAYS.fullmatch(rule["test"])), f"{rid}: active or not")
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
        if EXACTLY_ONE.fullmatch(rule["test"]):
            require(ONE.search(entry["title"]) and "exactly one" in entry["fix"].lower(), f"{rid}: zero or several, but the text says one of them")
    return len(entries), sum(map(len, mapping.values()))


def negative_tests(schema, rules, bindings, known):
    # Self-authored entries. The copy control substitutes a message in memory only.
    sheet, rid = next(k for k, r in rules.items() if r["flag"] == "fatal")
    warning = next(k for k, r in rules.items() if r["flag"] == "warning")
    invoice = next((k for k, r in rules.items() if r["flag"] == "fatal"
                    and set(re.findall(r":(Invoice|CreditNote)\b", r["context"])) == {"Invoice"}), None)
    single = next(k for k, r in rules.items() if r["flag"] == "fatal" and EXACTLY_ONE.fullmatch(r["test"]))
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
        ((sheet, rid), [], {"active": False}, "active or not"),
        (single, [], {"title": "Example is missing"}, "zero or several"),
    ]
    if schema == "cii-d16b":
        name = "EN16931-CII", "CII-SR-009"
        controls = controls[:7] + [
            (name, ["BT-23"], {}, "unbound"),
            ((sheet, rid), [], {"fix": "Fill cbc:ID"}, "no such path"),
            ((sheet, rid), [], {"fix": "Fill ram:SellerTradeParty/ram:IBANID"}, "no such path"),
        ] + controls[-2:]
    for (style, rule), terms, changes, error in controls:
        try:
            verify({rule: dict(entry, stylesheet=style, **changes)}, {rule: terms}, rules, bindings, known)
        except ValueError as exc:
            require(error in str(exc), f"unexpected control failure: {exc}")
        else:
            raise AssertionError(f"negative control accepted: {error}")
    print(f"{schema}: {len(controls)}/{len(controls)} negative controls rejected")


def same_text(texts, sources):
    """One rule with one test in one context has one explanation, whatever the profile.

    A text that speaks of Peppol is no help in an XRechnung, so there it has its own.
    """
    first, compared = {}, 0
    for spec, entries in texts.items():
        for rid, entry in entries.items():
            rule = sources[spec][0][entry["stylesheet"], rid]
            key = rid, rule["test"], rule["context"]
            text = [entry[k] for k in ("title", "why", "fix")]
            foreign = FOREIGN.get(spec[0].split("@")[0], ())
            for name in foreign:
                require(name not in " ".join(text), f"{rid}: speaks of {name} in {spec}")
            if any(name in " ".join(first.get(key, [])) for name in foreign):
                continue
            compared += key in first
            require(first.setdefault(key, text) == text, f"{rid}: different text in {spec}")
    return compared


def rule_sets():
    """Every profile with each of its rule sets."""
    return [(p, s) for p in tomllib.loads((PACK / "profiles.toml").read_text())["profile"] for s in p["rule_set"]]


def show(name, pattern, sources):
    """For a reviewer: the official rule above our text. On screen only, never for the repository."""
    for profile, rules in rule_sets():
        if f"{profile['id']}@{profile['version']}" == name:
            show_set((name, rules["schema"]), rules, pattern, sources)


def show_set(spec, rules, pattern, sources):
    entries, terms = (tomllib.loads((PACK / rules[k]).read_text())["rule"] for k in ("explanations", "bt_map"))
    for rid, entry in entries.items():
        if re.search(pattern, rid):
            rule = sources[spec][0][entry["stylesheet"], rid]
            print(f"\n== {rid}  {','.join(terms[rid])}")
            print(*(f"  {k:8}{rule[k]}" for k in ("message", "context", "test", "lets") if rule[k]), sep="\n")
            print(*(f"  {k.upper():8}{entry[k]}" for k in ("title", "why", "fix")), sep="\n")


if __name__ == "__main__":
    sources, known_pairs = evidence(Path(sys.argv[1]), Path(os.environ["ISPAN_RULES_DIR"]), rule_sets())
    if sys.argv[2:3] == ["--show"]:
        sys.exit(show(sys.argv[3], sys.argv[4], sources))
    texts = {}
    for profile, rules in rule_sets():
        spec = f"{profile['id']}@{profile['version']}", rules["schema"]
        files = [tomllib.loads((PACK / rules[key]).read_text()) for key in ("explanations", "bt_map")]
        for data in files:
            require((data["schema"], data["profile"], data["version"]) == (1, profile["id"], profile["version"]), "metadata")
        official, bound = sources[spec]
        known = known_pairs[rules["schema"]]
        if all(schema != rules["schema"] for _, schema in texts):
            negative_tests(rules["schema"], official, bound, known)
        texts[spec] = files[0]["rule"]
        count, linked = verify(texts[spec], files[1]["rule"], official, bound, known)
        fatal = {rid for (_, rid), rule in official.items() if rule["flag"] == "fatal"}
        missing = sorted(fatal - texts[spec].keys())
        require(not missing, f"{spec}: no explanation for {missing}")
        idle = sum("active" in e for e in texts[spec].values())
        print(f"{' '.join(spec)}: {count} of {len(fatal)} fatal rules explained ({idle} of them have no test and never fail), {linked} BT/BG links, {len(official)} rules")
    print(f"{same_text(texts, sources)} entries checked for one text per rule and test")
