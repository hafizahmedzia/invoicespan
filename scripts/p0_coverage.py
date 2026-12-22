"""Independently check the P0 annotations against the pinned release and compiled rules."""
from collections import defaultdict
from pathlib import Path
import argparse
import os
import re
import tomllib
import xml.etree.ElementTree as ET

SHEETS = ("CEN-EN16931-UBL", "PEPPOL-EN16931-UBL")
TERM = re.compile(r"\bB[TG]-[0-9]+\b")
PACK = Path("rules-pack")


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def annotation(paths, key):
    data = tomllib.loads((PACK / paths[key]).read_text())
    require(data["schema"] == 1 and data["profile"] == paths["id"]
            and data["version"] == paths["version"], "metadata")
    return data["rule"]


def evidence(root, cache):
    bindings = defaultdict(set)
    syntax = root / "structure/syntax"
    for path in [syntax / "ubl-invoice.xml", *sorted((syntax / "part").glob("*.xml"))]:
        for node in ET.parse(path).iter():
            refs = node.findall("{*}Reference")
            terms = {part.strip() for ref in refs if ref.get("type") == "BUSINESS_TERM"
                     for part in (ref.text or "").split(",")}
            for ref in refs:
                if ref.get("type") == "RULE":
                    bindings[ref.text.strip()].update(terms)
    official, compiled = {}, {}
    for sheet in SHEETS:
        doc = ET.parse(root / "rules/sch" / (sheet + ".sch"))
        for node in doc.iterfind(".//{*}assert"):
            if node.get("id"):
                official[sheet, node.get("id")] = node.get("flag"), "".join(node.itertext())
        xslt = cache / "rules/peppol-bis-billing-ubl-3.0.22/xslt" / (sheet + ".xslt")
        for node in ET.parse(xslt).iterfind(".//{*}failed-assert"):
            attrs = {a.get("name"): a.text for a in node.findall("{http://www.w3.org/1999/XSL/Transform}attribute")}
            if "id" in attrs:
                compiled[sheet, attrs["id"]] = attrs.get("flag")
    return official, compiled, bindings


def normalized(text):
    return " ".join(re.findall(r"[a-z0-9]+", text.casefold()))


def verify(entries, mapping, official, compiled, bindings):
    require(entries and entries.keys() == mapping.keys(), "different keys")
    for rid, entry in entries.items():
        key = entry["stylesheet"], rid
        require(key in official, f"{rid}: unknown ID or stylesheet")
        flag, message = official[key]
        require(flag == "fatal", f"{rid}: not fatal")
        require(compiled.get(key) == "fatal", f"{rid}: compiled flag")
        terms = set(mapping[rid])
        require(terms <= bindings.get(rid, set()) | set(TERM.findall(message)), f"{rid}: unbound BT/BG")
        text = " ".join(entry[k] for k in ("title", "why", "fix"))
        # Remove an optional [rule-id] prefix, so dropping it cannot hide a copied message.
        body = re.sub(r"^\s*\[[^]]+\]\s*-?\s*", "", message)
        require(normalized(body) and normalized(body) not in normalized(text), f"{rid}: copied message")
        require(set(TERM.findall(text)) <= terms, f"{rid}: unmapped BT/BG in text")
    return len(entries), sum(map(len, mapping.values()))


def negative_tests(official, compiled, bindings):
    # Self-authored TOML. The copy control substitutes a message in memory only.
    sheet, rid = next(k for k, (flag, _) in official.items()
                      if flag == "fatal" and compiled.get(k) == flag)
    warning = next(k for k, (flag, _) in official.items() if flag == "warning")
    entry = tomllib.loads("""title="Example"
why="Example reason"
fix="Example suggestion"
reviewed="2026-12-15" """)
    for (style, rule), terms, changes, error in [
        ((sheet, "XX-FAKE"), [], {}, "unknown ID"),
        (warning, [], {}, "not fatal"),
        ((next(s for s in SHEETS if s != sheet), rid), [], {}, "stylesheet"),
        ((sheet, rid), ["BT-999999"], {}, "unbound"),
        ((sheet, rid), [], {"why": official[sheet, rid][1]}, "copied message"),
        ((sheet, rid), [], {"fix": "See BT-999999"}, "unmapped"),
        ((sheet, rid), [], {}, "compiled flag"),
    ]:
        try:
            verify({rule: dict(entry, stylesheet=style, **changes)}, {rule: terms},
                   official, {} if error == "compiled flag" else compiled, bindings)
        except ValueError as exc:
            require(error in str(exc), f"unexpected control failure: {exc}")
        else:
            raise AssertionError(f"negative control accepted: {error}")
    print("7/7 negative controls rejected")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("release", type=Path)
    args = parser.parse_args()
    profile = next(p for p in tomllib.loads((PACK / "profiles.toml").read_text())["profile"]
                   if (p["id"], p["version"]) == ("peppol", "3.0.22"))
    sources = evidence(args.release, Path(os.environ["ISPAN_RULES_DIR"]))
    negative_tests(*sources)
    count, terms = verify(annotation(profile, "explanations"), annotation(profile, "bt_map"), *sources)
    require(count == 22, "P0 annotation count changed")
    print(f"Verified {count} fatal IDs and {terms} BT/BG bindings in {len(sources[0])} official rules")
