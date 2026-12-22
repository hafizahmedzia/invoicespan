"""The element and attribute names of the invoice schemas, for core/src/names.txt.

A name that is not in this list may be somebody's own, so reports show * for it. The names come
from the schemas inside the engine (einvoice-xsd), found through Cargo.

usage: v1_names.py          compare names.txt with the schemas
       v1_names.py --write  write it
"""
from pathlib import Path
import json
import subprocess
import sys
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parent.parent
FILE = ROOT / "core/src/names.txt"
XSD = "{http://www.w3.org/2001/XMLSchema}"
UBL = "urn:oasis:names:specification:ubl:schema:xsd:"
CII = "urn:un:unece:uncefact:data:standard:"
# The prefixes of core/src/location.rs. The document elements of UBL have none.
PREFIXES = {
    UBL + "Invoice-2": "-", UBL + "CreditNote-2": "-",
    UBL + "CommonAggregateComponents-2": "cac", UBL + "CommonBasicComponents-2": "cbc",
    UBL + "CommonExtensionComponents-2": "ext",
    UBL + "CommonSignatureComponents-2": "sig", UBL + "SignatureAggregateComponents-2": "sac",
    UBL + "SignatureBasicComponents-2": "sbc", "http://www.w3.org/2000/09/xmldsig#": "ds",
    CII + "CrossIndustryInvoice:100": "rsm",
    CII + "ReusableAggregateBusinessInformationEntity:100": "ram",
    CII + "UnqualifiedDataType:100": "udt", CII + "QualifiedDataType:100": "qdt",
}


def schemas():
    data = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT))
    found = [p for p in data["packages"] if p["name"] == "einvoice-xsd"]
    assert len(found) == 1, found
    return sorted(Path(found[0]["manifest_path"]).parent.glob("schemas/**/*.xsd"))


def names():
    found = {p: set() for p in [*dict.fromkeys(PREFIXES.values()), "@"]}
    for file in schemas():
        root = ET.parse(file).getroot()
        prefix = PREFIXES.get(root.get("targetNamespace"))
        if prefix:
            found[prefix] |= {e.get("name") for e in root.iter(XSD + "element") if e.get("name")}
        # Only what an invoice can hold, not the attributes of other schemas in the folder.
        if prefix or "xmldsig" not in file.name:
            found["@"] |= {a.get("name") for a in root.iter(XSD + "attribute") if a.get("name")}
    assert all(found.values()), found
    return "".join(f"{prefix} {' '.join(sorted(words))}\n" for prefix, words in found.items())


if __name__ == "__main__":
    expected = names()
    if sys.argv[1:] == ["--write"]:
        FILE.write_text(expected)
    elif FILE.read_text() != expected:
        raise SystemExit("core/src/names.txt differs from the schemas; run scripts/v1_names.py --write")
    print(len(expected.split()) - len(expected.splitlines()), "schema names")
