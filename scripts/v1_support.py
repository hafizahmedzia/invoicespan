"""The support report: exact fields, no value of the invoice, and places that can be found again."""
from pathlib import Path
import json
import re
import tempfile
import xml.etree.ElementTree as ET

from p0_contracts import CII, CREDIT, GOLD, GOOD, PROFILE, READY, XRECHNUNG, run

SENTINEL = "XX00TEST"
UBL = "urn:oasis:names:specification:ubl:schema:xsd:"
SPACES = {"cac": UBL + "CommonAggregateComponents-2", "cbc": UBL + "CommonBasicComponents-2",
          "ext": UBL + "CommonExtensionComponents-2"}
UNECE = "urn:un:unece:uncefact:data:standard:"
SPACES |= {"rsm": UNECE + "CrossIndustryInvoice:100", "udt": UNECE + "UnqualifiedDataType:100",
           "ram": UNECE + "ReusableAggregateBusinessInformationEntity:100"}
RULES = {"release", "sources", "stylesheets"}
KEYS = {
    "report": {"schema_version", "report", "tool", "platform", "engine", "profile", "notices", "compare",
               "summary", "documents", "run_error"},
    "document": {"input", "kind", "document_type", "scenario", "verdict", "checks", "findings", "error", "compare"},
    "side": {"verdict", "checks", "findings", "error"},
    "finding": {"source", "rule_id", "severity", "stylesheet", "location", "line", "column", "bt", "title"},
    "profile": {"id", "version", "selected_by", "rules"},
    "compare": {"version", "rules", "fail_on_next", "summary"},
}
done = 0


def values(xml):
    """Every text and attribute of the invoice that is long enough to recognise."""
    root = ET.fromstring(xml)
    found = {part for e in root.iter() for part in [e.text or "", *e.attrib.values()]}
    return {v.strip() for v in found if len(v.strip()) > 2}


def private(report, output, xml):
    text = output.decode()
    assert SENTINEL not in text
    # The titles are ours: the same words for every invoice.
    for doc in report["documents"]:
        for f in doc["findings"] + (doc["compare"] or {"findings": []})["findings"]:
            text = text.replace(f["title"] or "\0", "")
    for value in values(xml):
        assert not re.search(rf"(?<![\w.-]){re.escape(value)}(?![\w.-])", text), value


def place(xml, finding):
    """The short path names one element or attribute of this invoice."""
    root, path = ET.fromstring(xml), finding["location"]
    assert path and path.count("[") == path.count("/") - 1 - path.count("/@"), path
    first, *steps = path[1:].split("/")
    space, name = root.tag[1:].split("}")
    assert first == ("rsm:" if space == SPACES["rsm"] else "") + name
    owner = root
    for step in steps:
        if step.startswith("@"):
            assert step[1:] in owner.attrib, path
        else:
            owner = owner.find(step, SPACES)
            assert owner is not None, path


def support(args, code, xml, gold=None, **more):
    """Both formats, compared with the full report of the same run."""
    global done
    raw = run(["check", *args, "--support-report", "--format", "json"], code, data=xml, **more)
    text = run(["check", *args, "--support-report"], code, data=xml, **more)
    full = json.loads(run(["check", *args, "--format", "json"], code, data=xml, **more).stdout)
    assert not raw.stderr and not text.stderr
    report = json.loads(raw.stdout)
    assert set(report) == KEYS["report"] and report["report"] == "SUPPORT"
    assert set(report["platform"]) == {"os", "arch"} and set(report["profile"]) == KEYS["profile"]
    assert report["summary"] == full["summary"] and report["notices"] == full["notices"]
    assert report["profile"]["rules"] == full["profile"]["rules"]
    assert report["run_error"] == full["run_error"]
    if report["compare"]:
        assert set(report["compare"]) == KEYS["compare"]
    if report["profile"]["rules"]:
        assert set(report["profile"]["rules"]) == RULES
    assert len(report["documents"]) == len(full["documents"])
    for doc, whole in zip(report["documents"], full["documents"]):
        assert set(doc) == KEYS["document"]
        assert (doc["compare"] is None) == (whole["compare"] is None)
        for side, other in [(doc, whole)] + ([(doc["compare"], whole["compare"])] if doc["compare"] else []):
            assert side is doc or set(side) == KEYS["side"]
            assert all(side[k] == other[k] for k in ("verdict", "checks", "error"))
            assert len(side["findings"]) == len(other["findings"])
            for f, g in zip(side["findings"], other["findings"]):
                assert set(f) == KEYS["finding"]
                assert all(f[k] == g[k] for k in ("source", "rule_id", "severity", "stylesheet", "line", "column", "bt"))
                assert f["title"] == (g["explanation"] or {"title": None})["title"]
                if f["source"] == "SCHEMATRON":
                    place(xml, f)
                assert (f["rule_id"] or f["source"]).encode() in text.stdout
    if gold:
        shown = text.stdout.decode()
        machine, tool = report["platform"], report["tool"]["version"]
        shown = shown.replace(f"ispan {tool} on {machine['os']} {machine['arch']}", "ispan <version> on <os> <arch>")
        assert shown == (GOLD / (gold + ".txt")).read_text(), gold
        report["platform"], report["tool"]["version"] = {"os": "<os>", "arch": "<arch>"}, "<version>"
        assert report == json.loads((GOLD / (gold + ".json")).read_text()), gold
    done += 1
    return report, raw.stdout + text.stdout


def documents():
    due = b"12.00</cbc:PayableAmount>"
    fatal = GOOD.replace(due, b"13.00</cbc:PayableAmount>")
    kvk = GOOD.replace(b'schemeID="0088">0000000000000', b'schemeID="0106">0000')
    both = [*PROFILE, "--compare", "3.1.0"]
    xrechnung = ["--profile", "xrechnung@3.0.2"]
    for args, code, xml, gold in [
        (PROFILE, 0, GOOD, None),
        (PROFILE, 1, fatal, "support"),
        (PROFILE, 1, CREDIT.replace(due, b"13.00</cbc:PayableAmount>"), None),
        (PROFILE, 1, GOOD.replace(b"<cbc:DocumentCurrencyCode>", b"<cbc:Note/><cbc:DocumentCurrencyCode>"), None),
        (PROFILE, 1, GOOD.replace(b"<Invoice ", b"<Invoice bad='XX00TESTBAD' "), None),
        (PROFILE, 3, GOOD.replace(b"10.00", b"XX00TESTBAD"), "support-incomplete"),
        (both, 0, kvk, "support-compare"),
        ([*both, "--fail-on-next"], 1, kvk, None),
        (xrechnung, 1, XRECHNUNG.replace(b"11.90</cbc:PayableAmount>", b"12.90</cbc:PayableAmount>"), None),
        (xrechnung, 1, GOOD, None),
        (["--profile", "en16931@1.3.16"], 1, fatal, None),
        (xrechnung, 1, CII.replace(b"11.90</ram:DuePayableAmount>", b"12.90</ram:DuePayableAmount>"), "support-cii"),
        (xrechnung, 1, CII.replace(b">20261215<", b">20261315<"), None),
        (["--profile", "en16931@1.3.16"], 1, CII.replace(b">Example item<", b"><"), None),
    ]:
        report, output = support(["-", *args], code, xml, gold)
        private(report, output, xml)
        profile = args[1] + (" --compare 3.1.0" if "--compare" in args else "")
        assert f"Repeat    ispan check FILE --profile {profile}".encode() in output
    # An element with a name of its own, in a namespace of its own.
    own = fatal.replace(b"<cbc:DocumentCurrencyCode>", b"<x:XX00TESTNAME xmlns:x='urn:XX00TEST'/><cbc:DocumentCurrencyCode>")
    raw = run(["check", "-", *PROFILE, "--support-report"], 1, data=own)
    line = own[:own.index(b"<x:")].count(b"\n") + 1
    assert SENTINEL.encode() not in raw.stdout + raw.stderr
    assert re.search(rf"FATAL  SCHEMA  line {line}:\d+  \*\n".encode(), raw.stdout)
    assert b"PEPPOL-EN16931-R008  /Invoice/*[1]\n" in raw.stdout


def made_up_names():
    """A name of somebody's own in a namespace of the standard, in both formats and both reports."""
    global done
    canary = b"ReviewCanary"
    for xml, end, tag, namespace in [
        (GOOD, b"</Invoice>", b"cbc:", SPACES["cbc"]), (GOOD, b"</Invoice>", b"cac:", SPACES["cac"]),
        (CII, b"</rsm:CrossIndustryInvoice>", b"ram:", SPACES["ram"]),
    ]:
        name, space = tag + canary, b" xmlns:" + tag[:-1] + b"='" + namespace.encode() + b"'"
        assert xml.count(end) == 1
        for data in (xml.replace(end, b"<" + name + space + b">x</" + name + b">" + end),
                     xml.replace(end, b"<" + name + space + b"/>" + end)):
            for args in (["--support-report"], []):
                for form in ("json", "text"):
                    p = run(["check", "-", "--profile", "en16931", *args, "--format", form], 1, data=data)
                    assert canary not in p.stdout + p.stderr and b"*" in p.stdout, (tag, args, form)
            done += 1


def refusals(root):
    """Runs that stop early, and documents that never reach the rules."""
    global done
    hidden = root / f"{SENTINEL}_PRIVATE.xml"
    hidden.write_bytes(GOOD)
    for args, code, name in [
        ([], 2, None), (["--profile", SENTINEL], 2, None), (["--profile", f"peppol@{SENTINEL}"], 2, None),
        (["--profile", "peppol@3.0.22", "--compare", SENTINEL], 2, "peppol"),
        (PROFILE, 5, "peppol"),
    ]:
        for form in ("json", "text"):
            p = run(["check", hidden, *args, "--support-report", "--format", form], code, root / "absent")
            assert not p.stderr and SENTINEL.encode() not in p.stdout
            if form == "json":
                report = json.loads(p.stdout)
                assert report["run_error"] and report["profile"]["id"] == name and not report["documents"]
            else:
                assert b"Stopped before the first document" in p.stdout
        done += 1
    for data, code in [(b"<", 2), (b"\xff", 2), (b"<!DOCTYPE XX00TEST><a/>", 2), (b"<XX00TEST/>", 4)]:
        hidden.write_bytes(data)
        for form in ("json", "text"):
            p = run(["check", hidden, *PROFILE, "--support-report", "--format", form], code)
            assert not p.stderr and SENTINEL.encode() not in p.stdout
        done += 1
    # Never together with values, and the refusal names no file.
    p = run(["check", hidden, *PROFILE, "--support-report", "--show-values"], 2)
    assert not p.stdout and p.stderr and SENTINEL.encode() not in p.stderr
    done += 1


if __name__ == "__main__":
    assert READY.is_dir()
    documents()
    made_up_names()
    with tempfile.TemporaryDirectory() as temp:
        refusals(Path(temp))
    print("Support report cases", done)
