"""Compare ispan with the official KoSIT validator, document by document.

python3 scripts/v1_xrechnung.py DIR   (DIR filled by v1_sources.py; needs java)

Documents: the UBL files of the KoSIT test suite and of the Schematron's own tests, the
official mutants of the latter, and a few of our own that belong to another profile.
For each one the verdict, the scenario and every (rule ID, severity) must agree.
"""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

ISPAN = Path("target/debug/ispan").resolve()
UBL = "{urn:oasis:names:specification:ubl:schema:xsd:"
SCENARIOS = "{http://www.xoev.de/de/validator/framework/1/scenarios}"
LEVELS = {"error": "FATAL", "warning": "WARNING", "information": "INFO"}
WORKERS = 4


def local(node):
    return node.tag.rpartition("}")[2]


def is_ubl(path):
    root = ET.parse(path).getroot().tag
    return root in (UBL + "Invoice-2}Invoice", UBL + "CreditNote-2}CreditNote")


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
    for name, text in cases.items():
        (target / f"own-{name}.xml").write_text(text)
    return sorted(target.iterdir())


def custom_levels(scenarios):
    return {node.findtext(SCENARIOS + "name").strip():
            {rule: LEVELS[level.get("level")] for level in node.iter(SCENARIOS + "customLevel")
             for rule in (level.text or "").split()}
            for node in ET.parse(scenarios).getroot().iter(SCENARIOS + "scenario")}


def kosit(root, files, out, levels):
    out.mkdir()
    config = root / "xrechnung-config"
    java(root / "kosit-validator.jar", "-s", config / "scenarios.xml", "-r", config, "-o", out, *files)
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


def ispan(files):
    raw = subprocess.run([ISPAN, "check", *files, "--profile", "xrechnung", "--format", "json"],
                         capture_output=True)
    assert not raw.stderr and raw.returncode in (0, 1, 2, 3), raw.returncode
    return {p.name: d for p, d in zip(files, json.loads(raw.stdout)["documents"], strict=True)}


def verdict(theirs):
    """What ispan must say, given KoSIT's report."""
    if theirs is None:
        return "INPUT_ERROR", "NOT_XML"
    if theirs["scenario"] is None or "XRechnung" not in theirs["scenario"]:
        return "FAIL", "PROFILE_MISMATCH"
    return ("PASS" if theirs["accept"] else "FAIL"), None


def compare(ours, theirs):
    expected, code = verdict(theirs)
    actual = ours["verdict"], (ours["error"] or {}).get("code")
    if theirs and theirs["schema"] and actual == ("INCOMPLETE", "INCOMPLETE"):
        # KoSIT runs no rule on a document its schema rejects; ours stopped part-way.
        return "incomplete after schema error"
    if actual != (expected, code):
        return f"WRONG VERDICT {actual} instead of {(expected, code)}"
    if code:
        assert not ours["checks"] and not ours["findings"] and ours["scenario"] is None
        return code.lower()
    if ours["scenario"] != theirs["scenario"]:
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


def main(root, work):
    own_tests = [p for kind in ("ubl-inv", "ubl-cn")
                 for p in sorted(root.glob(f"xrechnung-schematron/**/test/instances/{kind}/**/*.xml"))]
    suite = sorted(p for p in root.glob("xrechnung-testsuite/**/instances/**/*.xml") if is_ubl(p))
    groups = {"test suite": suite, "Schematron tests": own_tests,
              "official mutants": mutants(root, own_tests, work / "mutants"), "other profiles": own(work / "own")}
    # Both tools name a document by its file name, so give each a unique one.
    (work / "in").mkdir()
    files, group_of = [], {}
    for group, paths in groups.items():
        for path in paths:
            target = work / "in" / f"{len(files):05}.xml"
            target.write_bytes(path.read_bytes())
            files.append(target)
            group_of[target.name] = group, path.name
    levels = custom_levels(root / "xrechnung-config/scenarios.xml")
    parts = [files[i::WORKERS * 2] for i in range(WORKERS * 2)]
    ours, theirs = {}, {}
    with ThreadPoolExecutor(WORKERS) as pool:
        for part in pool.map(ispan, parts):
            ours.update(part)
        for part in pool.map(lambda i: kosit(root, parts[i], work / f"out{i}", levels), range(len(parts))):
            theirs.update(part)
    totals = {group: Counter() for group in groups}
    wrong = []
    for name, (group, source) in group_of.items():
        outcome = compare(ours[name], theirs[name])
        totals[group][outcome] += 1
        if "WRONG" in outcome:
            wrong.append((group, source, outcome))
    for group, counts in totals.items():
        print(f"{group}: {sum(counts.values())} {dict(counts)}")
    for line in wrong[:20]:
        print("  ", *line)
    assert not wrong, f"{len(wrong)} differences"
    counts = {group: len(paths) for group, paths in groups.items()}
    assert counts == EXPECTED, counts
    assert totals["other profiles"] == {"profile_mismatch": 5}
    # Without the INFO level these valid documents would be rejected.
    assert sum(c["same, passes with INFO"] for c in totals.values()) > 0


EXPECTED = {"test suite": 45, "Schematron tests": 226, "official mutants": 1119, "other profiles": 5}

if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with tempfile.TemporaryDirectory() as temp:
        main(Path(sys.argv[1]).resolve(), Path(temp))
