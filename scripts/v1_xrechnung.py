"""Compare ispan with the official KoSIT validator, document by document.

python3 scripts/v1_xrechnung.py DIR   (DIR filled by v1_sources.py; needs java)

Documents, in UBL and in CII: the KoSIT test suite, the Schematron's own tests and the
official mutants of those, a few of our own that belong to another profile, and the CII
examples of CEN. For each one the verdict, the scenario and every (rule ID, severity) must agree.

xrechnung runs with the published configuration. en16931 runs with one made here from it:
the CEN stylesheet alone, for every document; the unit tests of CEN come on top, and what
they expect of each rule must hold too.
"""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

ISPAN = Path("target/debug/ispan").resolve()
UBL = "{urn:oasis:names:specification:ubl:schema:xsd:"
CII = "{urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100}CrossIndustryInvoice"
SCENARIOS = "{http://www.xoev.de/de/validator/framework/1/scenarios}"
LEVELS = {"error": "FATAL", "warning": "WARNING", "information": "INFO"}
WORKERS = 4


def local(node):
    return node.tag.rpartition("}")[2]


def syntax(path):
    root = ET.parse(path).getroot().tag
    if root in (UBL + "Invoice-2}Invoice", UBL + "CreditNote-2}CreditNote"):
        return "UBL"
    return "CII" if root == CII else None


def cen_tests(root, target):
    """The unit tests of CEN: a file for each document, and what they expect of it."""
    target.mkdir()
    expected = {}
    paths = [*root.glob("cen-tests/test/*-unit-UBL/*.xml"), *root.glob("cen-tests/test/cii/*.xml")]
    for path in sorted(paths):
        for i, test in enumerate(n for n in ET.parse(path).getroot() if local(n) == "test"):
            wanted = [(local(n), n.text.strip(), n.get("number")) for part in test if local(part) == "assert"
                      for n in part if local(n) in ("success", "warning", "error", "fatal")]
            document, = (n for n in test if local(n) != "assert")
            name = f"{path.parent.name}-{path.stem}-{i:03}.xml"
            assert name not in expected
            ET.ElementTree(document).write(target / name, encoding="UTF-8", xml_declaration=True)
            expected[name] = wanted
    return sorted(target.iterdir()), expected


def as_expected(document, wanted):
    for kind, rule, number in wanted:
        found = [f["severity"] for f in document["findings"] if f["rule_id"] == rule]
        level = "WARNING" if kind == "warning" else "FATAL"
        if kind == "success" and found:
            return False
        if kind != "success" and (set(found) != {level} or number and len(found) != int(number)):
            return False
    return True


def java(*args):
    return subprocess.run(["java", "-Xmx1200m", "-jar", *map(str, args)], capture_output=True)


def mutants(root, files, target):
    sheets = [f"xr{k.lower()}={next(root.glob(f'xrechnung-config/**/XRechnung-{k}-validation.xsl'))}"
              for k in ("UBL", "CII")]
    def part(i):
        folder = target / str(i)
        folder.mkdir(parents=True)
        java(root / "xml-mutate.jar", "--mode", "MUTATE", "--target", folder,
             "--schematron", sheets[0], "--schematron", sheets[1], *files[i::WORKERS])

    with ThreadPoolExecutor(WORKERS) as pool:
        list(pool.map(part, range(WORKERS)))
    return sorted(p for p in target.rglob("*") if p.is_file())


def own(target):
    """Synthetic documents of other profiles, and one that names no profile."""
    target.mkdir()
    peppol = Path("core/tests/fixtures/example.xml").read_text()
    start = peppol.index("<cbc:CustomizationID>")
    end = peppol.index("</cbc:CustomizationID>") + len("</cbc:CustomizationID>")
    identifier = "<cbc:CustomizationID>{}</cbc:CustomizationID>"
    cases = {"peppol": peppol, "credit-note": Path("core/tests/fixtures/credit-note.xml").read_text(),
             "plain": peppol[:start] + identifier.format("urn:cen.eu:en16931:2017") + peppol[end:],
             "empty": peppol[:start] + identifier.format("") + peppol[end:],
             "none": peppol[:start] + peppol[end:]}
    cii = Path("core/tests/fixtures/cii.xml").read_text()
    german = "#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0"
    assert cii.count(german) == 1
    cases |= {"cii-plain": cii.replace(german, ""), "cii-other": cii.replace(german, "#compliant#urn:example.invalid")}
    for name, text in cases.items():
        (target / f"own-{name}.xml").write_text(text)
    return sorted(target.iterdir())


def custom_levels(scenarios):
    return {node.findtext(SCENARIOS + "name").strip():
            {rule: LEVELS[level.get("level")] for level in node.iter(SCENARIOS + "customLevel")
             for rule in (level.text or "").split()}
            for node in ET.parse(scenarios).getroot().iter(SCENARIOS + "scenario")}


def cen_only(root, target):
    """The published scenarios for plain EN 16931 documents, made to match every document."""
    ET.register_namespace("", SCENARIOS[1:-1])
    tree = ET.parse(root / "xrechnung-config/scenarios.xml")
    kept = 0
    for node in tree.getroot().findall(SCENARIOS + "scenario"):
        name = node.findtext(SCENARIOS + "name").strip()
        if name not in ("EN16931 (UBL Invoice)", "EN16931 (UBL CreditNote)", "EN16931 (CII)"):
            tree.getroot().remove(node)
            continue
        match = node.find(SCENARIOS + "match")
        match.text = "exists(%s)" % re.fullmatch(r"\s*exists\((/\w+:\w+)\[.*\]\)\s*", match.text, re.S)[1]
        sheets = [n.text for v in node.iter(SCENARIOS + "validateWithSchematron") for n in v.iter(SCENARIOS + "location")]
        assert len(sheets) == 1 and "/EN16931-" in sheets[0] and node.find(f".//{SCENARIOS}customLevel") is None
        kept += 1
    assert kept == 3
    tree.write(target, encoding="UTF-8", xml_declaration=True)
    return target


def kosit(root, files, out, scenarios):
    out.mkdir()
    levels = custom_levels(scenarios)
    java(root / "kosit-validator.jar", "-s", scenarios, "-r", root / "xrechnung-config", "-o", out, *files)
    result = {}
    for path in files:
        report = out / f"{path.stem}-report.xml"
        tree = ET.parse(report).getroot()
        nodes = {local(n): n for n in tree.iter()}
        scenario = None
        if "scenarioMatched" in nodes:
            scenario = nodes["scenarioMatched"].find(f".//{SCENARIOS}name").text.strip()
        messages = [n for n in tree.iter() if local(n) == "message"]
        if any(m.get("id").startswith("val-xml") for m in messages):
            result[path.name] = None  # not well-formed XML
            continue
        rules = [m for m in messages if m.get("id").startswith("val-sch") and m.get("code")]
        result[path.name] = {
            "accept": "accept" in nodes, "scenario": scenario,
            "schema": any(not m.get("id").startswith("val-sch") for m in messages),
            "rules": Counter((m.get("code"), levels.get(scenario, {}).get(m.get("code"), LEVELS[m.get("level")]))
                             for m in rules)}
        assert ("accept" in nodes) != ("reject" in nodes)
    return result


def ispan(files, profile):
    raw = subprocess.run([ISPAN, "check", *files, "--profile", profile, "--format", "json"],
                         capture_output=True)
    assert not raw.stderr and raw.returncode in (0, 1, 2, 3), raw.returncode
    return {p.name: d for p, d in zip(files, json.loads(raw.stdout)["documents"], strict=True)}


def verdict(theirs, profile):
    """What ispan must say, given KoSIT's report."""
    if theirs is None:
        return "INPUT_ERROR", "NOT_XML"
    if profile == "en16931":
        assert theirs["scenario"]
    elif theirs["scenario"] is None or "XRechnung" not in theirs["scenario"]:
        return "FAIL", "PROFILE_MISMATCH"
    return ("PASS" if theirs["accept"] else "FAIL"), None


def compare(ours, theirs, profile):
    expected, code = verdict(theirs, profile)
    actual = ours["verdict"], (ours["error"] or {}).get("code")
    if theirs and theirs["schema"] and actual == ("INCOMPLETE", "INCOMPLETE"):
        # KoSIT runs no rule on a document its schema rejects; ours stopped part-way.
        return "incomplete after schema error"
    if actual != (expected, code):
        return f"WRONG VERDICT {actual} instead of {(expected, code)}"
    if code:
        assert not ours["checks"] and not ours["findings"] and ours["scenario"] is None
        return code.lower()
    if ours["scenario"] != (None if profile == "en16931" else theirs["scenario"]):
        return "WRONG SCENARIO"
    if any(f["source"] == "SCHEMA" for f in ours["findings"]) != theirs["schema"]:
        return "WRONG SCHEMA RESULT"
    if theirs["schema"]:
        return "same schema rejection"
    if Counter((f["rule_id"], f["severity"]) for f in ours["findings"]) != theirs["rules"]:
        return "WRONG RULES"
    if any(f["severity"] == "FATAL" and not f["explanation"] for f in ours["findings"]):
        return "WRONG, NOT EXPLAINED"
    levels = {level for _, level in theirs["rules"]}
    return "same, passes with INFO" if theirs["accept"] and "INFO" in levels else f"same, {expected.lower()}"


def run(root, work, profile, groups, scenarios, wanted):
    """Every document of `groups` through both tools. The outcomes of each group."""
    # Both tools name a document by its file name, so give each a unique one.
    work.mkdir()
    (work / "in").mkdir()
    files, group_of = [], {}
    for group, paths in groups.items():
        for path in paths:
            target = work / "in" / f"{len(files):05}.xml"
            target.write_bytes(path.read_bytes())
            files.append(target)
            group_of[target.name] = group, path.name
    parts = [files[i::WORKERS * 2] for i in range(WORKERS * 2)]
    ours, theirs = {}, {}
    with ThreadPoolExecutor(WORKERS) as pool:
        for part in pool.map(lambda files: ispan(files, profile), parts):
            ours.update(part)
        for part in pool.map(lambda i: kosit(root, parts[i], work / f"out{i}", scenarios), range(len(parts))):
            theirs.update(part)
    totals = {group: Counter() for group in groups}
    wrong = []
    for name, (group, source) in group_of.items():
        outcome = compare(ours[name], theirs[name], profile)
        if not as_expected(ours[name], wanted.get(source, [])):
            outcome = "WRONG FOR THE UNIT TEST"
        totals[group][outcome] += 1
        if "WRONG" in outcome:
            wrong.append((group, source, outcome))
    for group, counts in totals.items():
        print(f"{profile}, {group}: {sum(counts.values())} {dict(counts)}")
    for line in wrong[:20]:
        print("  ", *line)
    assert not wrong, f"{len(wrong)} differences"
    counts = {group: len(paths) for group, paths in groups.items()}
    assert counts == {group: EXPECTED[group] for group in groups}, counts
    return totals


def main(root, work):
    suite = {p: syntax(p) for p in sorted(root.glob("xrechnung-testsuite/**/instances/**/*.xml"))}
    groups = {}
    for kind, folders in (("UBL", ("ubl-inv", "ubl-cn")), ("CII", ("cii",))):
        own_tests = [p for folder in folders
                     for p in sorted(root.glob(f"xrechnung-schematron/**/test/instances/{folder}/**/*.xml"))]
        groups[f"{kind} test suite"] = [p for p, its in suite.items() if its == kind]
        groups[f"{kind} Schematron tests"] = own_tests
        groups[f"official {kind} mutants"] = mutants(root, own_tests, work / f"mutants-{kind}")
    groups["CII examples of CEN"] = sorted(root.glob("cen-tests/cii/examples/*.xml"))
    groups["other profiles"] = own(work / "own")
    totals = run(root, work / "xrechnung", "xrechnung", groups, root / "xrechnung-config/scenarios.xml", {})
    assert totals["other profiles"] == {"profile_mismatch": 7}
    # Without the INFO level these valid documents would be rejected.
    assert sum(c["same, passes with INFO"] for c in totals.values()) > 0
    groups["CEN unit tests"], wanted = cen_tests(root, work / "cen")
    run(root, work / "en16931", "en16931", groups, cen_only(root, work / "cen-only.xml"), wanted)
    print(sum(map(len, wanted.values())), "expectations of the CEN unit tests met")


EXPECTED = {"UBL test suite": 45, "UBL Schematron tests": 226, "official UBL mutants": 1119,
            "CII test suite": 41, "CII Schematron tests": 128, "official CII mutants": 635,
            "CII examples of CEN": 15, "other profiles": 7, "CEN unit tests": 1140}

if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with tempfile.TemporaryDirectory() as temp:
        main(Path(sys.argv[1]).resolve(), Path(temp))
