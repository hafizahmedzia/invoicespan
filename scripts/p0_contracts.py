"""Offline CLI contracts with independent expected results and full JSON snapshots."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import os
import shutil
import subprocess
import tempfile

BIN = Path("target/debug/ispan").resolve()
READY = Path(os.environ["ISPAN_RULES_DIR"]).resolve()
GOLD = Path("cli/tests/golden")
GOOD = Path("core/tests/fixtures/example.xml").read_bytes()
XRECHNUNG = Path("core/tests/fixtures/xrechnung.xml").read_bytes()
CREDIT = Path("core/tests/fixtures/credit-note.xml").read_bytes()
CII = Path("core/tests/fixtures/cii.xml").read_bytes()
PROFILE = ["--profile", "peppol@3.0.22"]
JSON = ["--format", "json"]
SENTINEL = "XX00TEST_PRIVATE"
totals = Counter()


def run(args, code, cache=READY, data=b""):
    env = dict(os.environ, ISPAN_RULES_DIR=str(cache))
    if cache is None:
        for name in ("ISPAN_RULES_DIR", "EINVOICE_VALIDATOR_CACHE", "HOME", "XDG_CACHE_HOME", "LOCALAPPDATA"):
            env.pop(name, None)
    result = subprocess.run([BIN, *args], env=env, input=data, capture_output=True, timeout=90)
    assert result.returncode == code, (args, result.returncode, result.stderr[:150])
    assert SENTINEL.encode() not in result.stderr + result.stdout
    return result


def snapshot(name, report):
    if not name:
        return
    path = GOLD / (name + ".json")
    assert report == json.loads(path.read_text()), name


def check(args, code, cache=READY, data=b"", gold=None, run_error=None, release="3.0.22"):
    p = run(["check", *args, *JSON], code, cache, data)
    assert not p.stderr
    report = json.loads(p.stdout)
    assert report["masked"] is True and report["schema_version"] == "1"
    assert report["tool"]["version"] == json.loads(Path("versions.lock.json").read_text())["workspace"]
    report["tool"]["version"] = "<version>"
    docs = report["documents"]
    summary = Counter(d["verdict"].lower() for d in docs)
    expected = {k: summary[k] for k in ("pass","fail","input_error","incomplete","unsupported")}
    expected.update(entries=len(docs), findings=sum(len(d["findings"]) for d in docs),
                    info=sum(f["severity"] == "INFO" for d in docs for f in d["findings"]),
                    explained_findings=sum(f['explanation'] is not None for d in docs for f in d['findings']),
                    exit_code=code)
    assert report["summary"] == expected
    assert [d["input"] for d in docs] == list(range(1,len(docs)+1))
    assert all(d["path"] == ("<stdin>" if d["kind"]=="STDIN" else None) for d in docs)
    if run_error:
        assert report["run_error"]["code"] == run_error and not docs
        assert report["profile"]["rules"] is None
    else:
        assert report["run_error"] is None and docs
        assert report["profile"]["rules"]["release"] == release
        assert all(f["explanation"] for d in docs for f in d["findings"]
                   if f["severity"] == "FATAL" and f["source"] == "SCHEMATRON"), gold
    snapshot(gold, report)
    return docs


def listing(cache, states, name=None):
    p = run(["rules", "list", *JSON], 5 if cache is None else 0, cache)
    assert not p.stderr
    result = json.loads(p.stdout)
    result["tool"]["version"] = "<version>"
    if cache is None:
        assert result["cache_dir"] is None and not result["profiles"]
    else:
        assert Path(result["cache_dir"]).resolve() == cache.resolve()
        result["cache_dir"] = "<cache>"
        assert [p["status"] for p in result["profiles"]] == [*states, "UNSUPPORTED"]
    snapshot(name, result)


def explanation_cases():
    profile = next(line for line in GOOD.splitlines(keepends=True) if b"<cbc:ProfileID>" in line)
    return [
        ("r001", GOOD.replace(profile, b""), 1, "PEPPOL-EN16931-R001", ["BT-23"]),
        ("multi-bt", GOOD.replace(b"12.00</cbc:TaxInclusiveAmount>", b"13.00</cbc:TaxInclusiveAmount>")
                        .replace(b"12.00</cbc:PayableAmount>", b"13.00</cbc:PayableAmount>"),
         1, "BR-CO-15", ["BT-112", "BT-109", "BT-110"]),
        ("empty-bt", GOOD.replace(b"<cbc:DocumentCurrencyCode>", b"<cbc:Note/><cbc:DocumentCurrencyCode>"),
         1, "PEPPOL-EN16931-R008", []),
        ("warning", GOOD.replace(b"<cbc:CustomizationID>", b"<cbc:UBLVersionID>2.0</cbc:UBLVersionID><cbc:CustomizationID>"),
         0, "UBL-CR-002", []),
        ("xsd", GOOD.replace(b"<Invoice ", b"<Invoice bad='XX00TESTBAD' "), 1, None, []),
    ]


def explanations():
    for name, xml, code, rid, terms in explanation_cases():
        doc = check(["-", *PROFILE], code, data=xml, gold=name)[0]
        finding, = (f for f in doc["findings"] if f["rule_id"] == rid)
        assert finding["rule_id"] == rid and finding["bt"] == terms
        text = run(["check", "-", *PROFILE, "--no-color"], code, data=xml)
        assert not text.stderr and b"XX00TEST" not in text.stdout
        assert text.stdout.decode() == (GOLD / (name + ".txt")).read_text()
        if name in ("xsd", "warning"):
            assert finding["explanation"] is None and b"(no explanation yet)" in text.stdout
        else:
            assert set(finding["explanation"]) == {"title", "why", "fix"}
            count = len(doc["findings"])  # every one is fatal, so every one is explained
            assert f"{count} of {count} findings explained".encode() in text.stdout
        totals["explanation"] += 1


def credit_notes():
    """The same rules, in the element names of a credit note."""
    amount = b"12.00</cbc:PayableAmount>"
    line = b'<cbc:LineExtensionAmount currencyID="EUR">10.00</cbc:LineExtensionAmount>\n    <cac:Item>'
    assert CREDIT.count(amount) == CREDIT.count(line) == 1
    for name, xml, code, rid in [
        ("credit-note", CREDIT, 0, None),
        ("credit-note-fatal", CREDIT.replace(amount, b"13.00</cbc:PayableAmount>"), 1, "BR-CO-16"),
        (None, CREDIT.replace(line, line.replace(b"10.00", b"11.00")), 1, "PEPPOL-EN16931-R120"),
        (None, CREDIT.replace(line, line.replace(b"10.00", b"11.00")), 1, "BR-CO-10"),
        (None, CREDIT.replace(b"<CreditNote ", b"<CreditNote bad='XX00TESTBAD' "), 1, None),
    ]:
        doc = check(["-", *PROFILE], code, data=xml, gold=name)[0]
        assert doc["document_type"] == "UBL_CREDIT_NOTE" and all(c["status"] == "RAN" for c in doc["checks"])
        if rid:
            finding, = (f for f in doc["findings"] if f["rule_id"] == rid)
            assert finding["bt"] and finding["severity"] == "FATAL"
            assert ("credit note" in finding["explanation"]["fix"]) == (rid != "BR-CO-16")
        totals["credit-note"] += 1


def xrechnung():
    """Documents of the profile, of its extensions and of other profiles (V1-C)."""
    start = b"urn:cen.eu:en16931:2017"
    own = start + b"#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0"
    extension = own + b"#conformant#urn:xeinkauf.de:kosit:extension:xrechnung_3.0"
    assert XRECHNUNG.count(own) == XRECHNUNG.count(b"</cac:InvoiceLine>") == 1
    line = XRECHNUNG[XRECHNUNG.index(b"<cac:InvoiceLine>"):XRECHNUNG.index(b"</cac:InvoiceLine>")]
    sub_line = line.replace(b"<cac:InvoiceLine>", b"<cac:SubInvoiceLine>") + b"</cac:SubInvoiceLine>"
    wrong_total = XRECHNUNG.replace(b"11.90</cbc:PayableAmount>", b"12.90</cbc:PayableAmount>")
    for name, xml, code, error, rules in [
        ("xr-info", XRECHNUNG, 0, None, {"BR-DE-TMP-32": "INFO"}),
        ("xr-fatal", wrong_total, 1, None, {"BR-DE-TMP-32": "INFO", "BR-CO-16": "FATAL"}),
        # For the extension KoSIT lowers the CEN rule and checks the total with its own.
        ("xr-extension", wrong_total.replace(own, extension), 1, None,
         {"BR-DE-TMP-32": "INFO", "BR-CO-16": "INFO", "BR-DEX-09": "FATAL"}),
        # A warning of CEN that KoSIT raises to an error.
        ("xr-raised", XRECHNUNG.replace(b"</cac:InvoiceLine>", sub_line + b"</cac:InvoiceLine>"), 1, None,
         {"BR-DE-TMP-32": "INFO", "UBL-CR-646": "FATAL"}),
        ("xr-plain", XRECHNUNG.replace(own, start), 1, "PROFILE_MISMATCH", {}),
        (None, XRECHNUNG.replace(own, start + b"#compliant#XX00TEST"), 1, "PROFILE_MISMATCH", {}),
        (None, XRECHNUNG.replace(own, b""), 1, "PROFILE_MISMATCH", {}),
        (None, GOOD, 1, "PROFILE_MISMATCH", {}),
        (None, CREDIT, 1, "PROFILE_MISMATCH", {}),
    ]:
        doc = check(["-", "--profile", "xrechnung@3.0.2"], code, data=xml, gold=name, release="3.0.2")[0]
        assert (doc["error"] or {}).get("code") == error
        assert {f["rule_id"]: f["severity"] for f in doc["findings"]} == rules
        assert (doc["scenario"] is None) == (error is not None) == (not doc["checks"])
        text = run(["check", "-", "--profile", "xrechnung@3.0.2", "--no-color"], code, data=xml).stdout.decode()
        assert "configuration 2026-08-31" in text and (error is None or "(BT-24)" in text)
        if name:
            assert text == (GOLD / (name + ".txt")).read_text(), name
        totals["xrechnung"] += 1
    # The Peppol rules reject an XRechnung identifier themselves.
    doc = check(["-", *PROFILE], 1, data=XRECHNUNG)[0]
    assert "PEPPOL-EN16931-R004" in {f["rule_id"] for f in doc["findings"]}
    totals["xrechnung"] += 1


def en16931():
    """The CEN rules alone. Every EN 16931 invoice may be checked, whatever BT-24 says."""
    profile = ["--profile", "en16931@1.3.16"]
    start = b"urn:cen.eu:en16931:2017"
    own = start + b"#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0"
    line = next(line for line in GOOD.splitlines(keepends=True) if b"<cbc:ProfileID>" in line)
    wrong_total = XRECHNUNG.replace(b"11.90</cbc:PayableAmount>", b"12.90</cbc:PayableAmount>")
    for name, xml, code, rules in [
        ("en-pass", XRECHNUNG.replace(own, start), 0, {}),
        ("en-fatal", wrong_total, 1, {"BR-CO-16": "FATAL"}),
        (None, XRECHNUNG, 0, {}), (None, GOOD, 0, {}), (None, CREDIT, 0, {}),
        # Peppol asks for this field, EN 16931 does not.
        (None, GOOD.replace(line, b""), 0, {}),
        # The extension lowers this rule in an XRechnung check only.
        (None, wrong_total.replace(own, own + b"#conformant#urn:xeinkauf.de:kosit:extension:xrechnung_3.0"), 1,
         {"BR-CO-16": "FATAL"}),
        (None, XRECHNUNG.replace(b"<cbc:CustomizationID>" + own, b"<cbc:CustomizationID>"), 1, {"BR-01": "FATAL"}),
        (None, GOOD.replace(b"<Invoice ", b"<Invoice bad='XX00TESTBAD' "), 1, {None: "FATAL"}),
    ]:
        doc = check(["-", *profile], code, data=xml, gold=name, release="1.3.16")[0]
        assert {f["rule_id"]: f["severity"] for f in doc["findings"]} == rules
        assert doc["scenario"] is None and doc["error"] is None
        assert [(c["name"], c["status"]) for c in doc["checks"]] == [("ubl-2.1", "RAN"), ("EN16931-UBL", "RAN")]
        text = run(["check", "-", *profile, "--no-color"], code, data=xml).stdout.decode()
        assert "XRechnung-UBL" not in text
        if name:
            assert text == (GOLD / (name + ".txt")).read_text(), name
        totals["en16931"] += 1


def cii():
    """The other syntax, under both profiles that have it."""
    start = b"urn:cen.eu:en16931:2017"
    own = start + b"#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0"
    person = b"<ram:PersonName>Example Billing</ram:PersonName>"
    assert CII.count(own) == CII.count(person) == 1
    wrong_total = CII.replace(b"11.90</ram:DuePayableAmount>", b"12.90</ram:DuePayableAmount>")
    two_names = CII.replace(person, person + b"<ram:DepartmentName>XX00TEST</ram:DepartmentName>")
    extension = own + b"#conformant#urn:xeinkauf.de:kosit:extension:xrechnung_3.0"
    note = {"BR-DE-TMP-32": "INFO"}
    german, plain = ("xrechnung", "3.0.2"), ("en16931", "1.3.16")
    for (profile, release), name, xml, code, error, rules in [
        (german, "cii-info", CII, 0, None, note),
        (german, "cii-fatal", wrong_total, 1, None, note | {"BR-CO-16": "FATAL"}),
        (german, None, CII.replace(own, extension), 0, None, note),
        # KoSIT raises this warning of CEN to an error.
        (german, "cii-raised", two_names, 1, None, note | {"CII-SR-465": "FATAL"}),
        (german, "cii-plain", CII.replace(own, start), 1, "PROFILE_MISMATCH", {}),
        (german, "cii-xsd", CII.replace(b">380<", b" bad='XX00TESTBAD'>380<"), 1, None, note | {None: "FATAL"}),
        (plain, "cii-en", two_names, 0, None, {"CII-SR-465": "WARNING"}),
        (plain, None, CII.replace(own, start), 0, None, {}),
        (plain, None, wrong_total, 1, None, {"BR-CO-16": "FATAL"}),
    ]:
        args = ["-", "--profile", f"{profile}@{release}"]
        doc = check(args, code, data=xml, gold=name, release=release)[0]
        assert doc["document_type"] == "CII" and (doc["error"] or {}).get("code") == error
        assert {f["rule_id"]: f["severity"] for f in doc["findings"]} == rules
        sheets = ["cii-d16b", "EN16931-CII"] + ["XRechnung-CII"] * (profile == "xrechnung")
        assert [(c["name"], c["status"]) for c in doc["checks"]] == [(s, "RAN") for s in sheets if not error]
        text = run(["check", *args, "--no-color"], code, data=xml).stdout.decode()
        assert "XX00TEST" not in text and not any(ubl in text for ubl in ("cbc:", "cac:"))
        if name:
            assert text == (GOLD / (name + ".txt")).read_text(), name
        totals["cii"] += 1
    # Every element that may hold private text is in one of the blocks core/src/mask.rs knows.
    secrets = [b"Example GmbH", b"Example Billing", b"+49 000", b"billing@", b"Example City", b"0000000000000", b"XX00TEST"]
    message = CII.replace(b"Example GmbH", b"Amount  due\nfor payment").replace(b"11.90</ram:Due", b"12.90</ram:Due")
    out = run(["check", "-", "--profile", "xrechnung@3.0.2", *JSON], 1, data=message).stdout
    assert b"***" in out and b"Amount due for payment" not in out and not any(s in out for s in secrets)
    totals["cii"] += 1


def next_release():
    """The same documents under Peppol 3.1.0."""
    kvk = GOOD.replace(b'schemeID="0088">0000000000000', b'schemeID="0106">0000')
    profile = next(line for line in GOOD.splitlines(keepends=True) if b"<cbc:ProfileID>" in line)
    for version, xml, code, rules in [
        ("3.1.0", GOOD, 0, {}), ("3.1.0", CREDIT, 0, {}),
        ("3.0.22", kvk, 0, {"PEPPOL-COMMON-R054": "WARNING"}), ("3.1.0", kvk, 1, {"PEPPOL-COMMON-R054": "FATAL"}),
        ("3.0.22", GOOD.replace(profile, b""), 1, {"PEPPOL-EN16931-R001": "FATAL", "PEPPOL-EN16931-R007": "FATAL"}),
        ("3.1.0", GOOD.replace(profile, b""), 1,
         {"PEPPOL-EN16931-R001": "FATAL", "PEPPOL-EN16931-R007": "FATAL", "PEPPOL-EN16931-R276": "FATAL"}),
    ]:
        doc = check(["-", "--profile", "peppol@" + version], code, data=xml, release=version)[0]
        assert {f["rule_id"]: f["severity"] for f in doc["findings"]} == rules
        assert len(doc["checks"]) == 3 and all(c["status"] == "RAN" for c in doc["checks"])
        totals["next-release"] += 1


def both(data, versions, code, change, gold=None, extra=()):
    """One document under two versions: JSON, text and exit code agree."""
    args = ["-", "--profile", "peppol@3.0.22", "--compare", "3.1.0", *extra]
    doc = check(args, code, data=data, gold=gold)[0]
    report = json.loads(run(["check", *args, *JSON], code, data=data).stdout)
    info, side = report["compare"], doc["compare"]
    assert (info["version"], info["mandatory_from"]) == ("3.1.0", "2027-02-22")
    assert info["rules"]["release"] == "3.1.0" and info["fail_on_next"] == ("--fail-on-next" in extra)
    if side:
        assert (doc["verdict"], side["verdict"]) == versions
        assert info["summary"]["findings"] == len(side["findings"])
        assert all(f["explanation"] for f in side["findings"]
                   if f["severity"] == "FATAL" and f["source"] == "SCHEMATRON"), gold
        if change is None:
            assert side["changes"] is None
        else:
            assert Counter((c["change"], c["rule_id"]) for c in side["changes"]) == Counter(change)
            for c in side["changes"]:
                assert (c["base_severity"] is None) == (c["change"] == "NEW")
                assert (c["next_severity"] is None) == (c["change"] == "GONE")
    else:
        assert versions == (doc["verdict"],) * 2 and not doc["checks"]
    assert info["summary"][versions[1].lower()] == 1
    text = run(["check", *args, "--no-color"], code, data=data).stdout.decode()
    if gold:
        assert text == (GOLD / (gold + ".txt")).read_text(), gold
    totals["compare"] += 1


def comparisons():
    kvk = GOOD.replace(b'schemeID="0088">0000000000000', b'schemeID="0106">0000')
    canary = (GOOD.replace(b"<cbc:ID>S<", b"<cbc:ID>L<")
              .replace(b"10.00</cbc:TaxableAmount>", b"11.00</cbc:TaxableAmount>"))
    profile = next(line for line in GOOD.splitlines(keepends=True) if b"<cbc:ProfileID>" in line)
    for data, versions, code, worse, change, gold in [
        (GOOD, ("PASS", "PASS"), 0, 0, [], None),
        (CREDIT, ("PASS", "PASS"), 0, 0, [], None),
        (kvk, ("PASS", "FAIL"), 0, 1, [("STRICTER", "PEPPOL-COMMON-R054")], "compare-stricter"),
        (canary, ("FAIL", "FAIL"), 1, 1, [("NEW", "BR-IG-08"), ("GONE", "BR-AF-08")], "compare-family"),
        (GOOD.replace(profile, b""), ("FAIL", "FAIL"), 1, 1, [("NEW", "PEPPOL-EN16931-R276")], None),
        (GOOD.replace(b"10.00", b"XX00TESTBAD"), ("INCOMPLETE", "INCOMPLETE"), 3, 3, None, None),
        (b"<", ("INPUT_ERROR", "INPUT_ERROR"), 2, 2, None, None),
    ]:
        both(data, versions, code, change, gold)
        both(data, versions, worse, change, extra=["--fail-on-next"])


def compare_rules(root):
    """The later pack is missing: say which one, and check nothing."""
    only_base = root / "only-base"
    shutil.copytree(READY, only_base, ignore=lambda _, names: [n for n in names if n.endswith("-3.1.0")])
    args = ["-", *PROFILE, "--compare", "3.1.0"]
    check(args, 5, only_base, data=GOOD, run_error="RULES_MISSING", gold="compare-missing")
    report = json.loads(run(["check", *args, *JSON], 5, only_base, GOOD).stdout)
    assert report["run_error"]["message"].endswith("ispan rules fetch peppol@3.1.0")
    for extra in (["--fail-on-next"], ["--compare", "3.0.22"], ["--compare", "9.9"], ["--compare", ""]):
        check(["-", *PROFILE, *extra], 2, data=GOOD, run_error="BAD_ARGUMENT")
    check(["-", "--profile", "xrechnung@3.0.2", "--compare", "next"], 2, data=GOOD, run_error="BAD_ARGUMENT")
    totals["compare"] += 7


def suite(root):
    missing = root / "none"
    hidden = root / (SENTINEL + ".xml")
    broken = root / "broken"
    shutil.copytree(READY/"rules",broken/"rules")
    next(broken.glob("rules/peppol-*-3.0.22/xslt/*.xslt")).write_bytes(b"invalid")
    for args in [["--show-values=yes"],["--unknown"],["--format","bad"],["--profile"]]:
        p = run(["check",hidden,*JSON,*args],2,missing)
        assert not p.stdout and p.stderr
        totals["R1"]+=1
    for args,code,error,name,cache in [
        ([hidden],2,"BAD_ARGUMENT","r2-missing",missing),
        ([hidden,"--profile","xyz"],2,"BAD_ARGUMENT","r2-unknown",missing),
        ([hidden,"--profile","peppol@9.9"],2,"BAD_ARGUMENT","r2-version",missing),
        ([hidden,"--profile","zugferd"],4,"NOT_SUPPORTED","r3",missing),
        ([hidden,"--profile","zugferd@2.5"],4,"NOT_SUPPORTED","r3-version",missing),
        (["-","-","--profile","zugferd"],4,"NOT_SUPPORTED",None,missing),
        (["-","-",*PROFILE],2,"BAD_ARGUMENT","r5",missing),
        ([hidden,*PROFILE],5,"RULES_MISSING","r6-missing",missing),
        ([hidden,*PROFILE],5,"RULES_CORRUPT","r6-corrupt",broken),
    ]:
        check(args,code,cache,gold=name,run_error=error)
        totals["R2-R6"]+=1
    # No system cache root is available and arguments still take precedence.
    check([hidden, *PROFILE], 5, None, run_error="RULES_MISSING")
    for cache in [missing, broken]:
        result = run(["check", hidden, *PROFILE], 5, cache)
        assert not result.stdout and len(result.stderr.splitlines()) == 2
        assert result.stderr.count(b'ispan rules fetch peppol@3.0.22') == 1
        obj = json.loads(run(["check", hidden, *PROFILE, *JSON], 5, cache).stdout)
        assert "ispan rules fetch peppol@3.0.22" in obj["run_error"]["message"]
    totals["cache-errors"] += 5
    assert not missing.exists()
    listing(missing,["MISSING"] * 4,"list-missing")
    listing(READY,["READY"] * 4,"list-ready")
    listing(broken,["INVALID", "READY", "READY", "READY"],"list-invalid")
    listing(None,None,"list-no-cache")
    totals["list"]+=4
    assert run(["rules","list"],0).stdout.count(b"unsupported")==1
    for profile,code in [("xyz",2),("zugferd",4)]:
        run(["rules","fetch",profile],code,missing)
        totals["fetch-profile"]+=1
    other = b'<CrossIndustryInvoice xmlns="urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100"/>'
    warning = GOOD.replace(b"<cbc:CustomizationID>",b"<cbc:UBLVersionID>2.0</cbc:UBLVersionID><cbc:CustomizationID>")
    fatal = GOOD.replace(b"12.00</cbc:PayableAmount>",b"13.00</cbc:PayableAmount>")
    xsd = GOOD.replace(b"<Invoice ",b"<Invoice bad='XX00TESTBAD' ")
    partial = GOOD.replace(b"10.00",b"XX00TESTBAD")
    for name,data,exit_code,sources in [
        ("pass",GOOD,0,[]),("warning",warning,0,["SCHEMATRON"]),("fatal",fatal,1,["SCHEMATRON"]),
        ("xsd",xsd,1,["SCHEMA"]),("d7",partial,3,["SCHEMA"]*5)
    ]:
        d=check(["-",*PROFILE],exit_code,data=data,gold=name)[0]
        assert [f["source"] for f in d["findings"]]==sources
        assert len(d["checks"])==3
        assert (all(c["status"]=="RAN" for c in d["checks"]))==(exit_code!=3)
        assert "XX00TEST" not in json.dumps(d)
        if name=="warning":
            assert d["findings"][0]["severity"]=="WARNING"
        if name=="d7":
            assert d["error"]["code"]=="INCOMPLETE"
        totals["whole"]+=1

    # Each group only reads the verified cache.
    with ThreadPoolExecutor(4) as pool:
        for job in [pool.submit(group) for group in (explanations, credit_notes, xrechnung, en16931, cii, next_release,
                                                       comparisons, lambda: compare_rules(root))]:
            job.result()

    def depth(n):
        return (b'<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2">'
                + b"<a>"*(n-1)+b"</a>"*(n-1)+b"</Invoice>")

    limit = GOOD.ljust(20*1024*1024,b" ")
    for data,code,err in [
        (b"\xef\xbb\xbf"+GOOD,0,None),(GOOD.decode().encode("utf-16"),2,"UNSUPPORTED_ENCODING"),
        (GOOD.replace(b"UTF-8",b"ISO-8859-1"),2,"UNSUPPORTED_ENCODING"),(b"\xff",2,"UNSUPPORTED_ENCODING"),
        (b"<!DOCTYPE a><a/>",2,"DOCTYPE_NOT_ALLOWED"),
        (b'<!DOCTYPE a [<!ENTITY x SYSTEM "file:///nonexistent">]><a>&x;</a>',2,"DOCTYPE_NOT_ALLOWED"),
        (b'<!DOCTYPE a [<!ENTITY x "XX">]><a>&x;</a>',2,"DOCTYPE_NOT_ALLOWED"),
        (depth(256),1,None),(depth(257),2,"TOO_DEEP"),(depth(300),2,"TOO_DEEP"),
        (other,4,"NOT_SUPPORTED"),(CII,4,"NOT_SUPPORTED"),(b'<Invoice xmlns="wrong"/>',4,"NOT_SUPPORTED"),
        (b"<Other/>",4,"NOT_SUPPORTED"),(limit,0,None),(limit+b" ",2,"TOO_LARGE"),
        # The same text where it declares nothing.
        (GOOD.replace(b"<Invoice ",b"<!-- <!DOCTYPE a> --><Invoice "),0,None),
        (GOOD.replace(b"</cbc:ID>",b"<![CDATA[<!DOCTYPE a>]]></cbc:ID>",1),0,None),
        (b"\xff<!DOCTYPE a>",2,"UNSUPPORTED_ENCODING"),(b"<!DOCTYPE a><",2,"DOCTYPE_NOT_ALLOWED"),
    ]:
        d=check(["-",*PROFILE],code,data=data)[0]
        assert (d["error"] or {}).get("code")==err
        totals["input"]+=1
    for data,code,err,name in [
        (None,2,"READ_FAILED","missing-file"),(b"<",2,"NOT_XML","bad-xml"),
        (limit,0,None,None),(limit+b" ",2,"TOO_LARGE","large"),(GOOD,0,None,"valid-file"),
        (xsd,1,None,None)
    ]:
        if data is not None:
            hidden.write_bytes(data)
        d=check([hidden,*PROFILE],code,gold=name)[0]
        assert (d["error"] or {}).get("code")==err
        text=run(["check",hidden,*PROFILE,"--no-color"],code)
        assert b"#1" in text.stdout and not text.stderr and b"XX00TEST" not in text.stdout
        totals["masked-file"]+=1

    hidden.write_bytes(GOOD)
    folder=root/"folder"
    folder.mkdir()
    (folder/"Z.Xml").write_bytes(CII)
    (folder/"a.xml").write_bytes(b"<")
    (folder/"skip.txt").write_bytes(GOOD)
    (folder/"loop.xml").symlink_to(folder)
    (folder/"link.xml").symlink_to(hidden)
    (folder/"subfolder").mkdir()
    (folder/"subfolder"/"ignored.xml").write_bytes(GOOD)
    docs=check([folder,*PROFILE],4)
    assert [d["verdict"] for d in docs]==["UNSUPPORTED","INPUT_ERROR"]
    check([folder/"link.xml","--profile","peppol@3.0.22"],0)
    check([folder/"Z.Xml",*PROFILE],5,missing,run_error="RULES_MISSING")
    empty=root/"empty"
    empty.mkdir()
    d=check([empty,*PROFILE],2,gold="empty")[0]
    assert d["error"]["code"]=="EMPTY_INPUT"
    docs=check([empty,hidden,*PROFILE],2)
    assert [d["verdict"] for d in docs]==["INPUT_ERROR","PASS"]
    empty.chmod(0)
    try:
        d=check([empty,*PROFILE],2)[0]
        assert d["kind"]=="FOLDER" and d["error"]["code"]=="READ_FAILED"
    finally:
        empty.chmod(0o700)
    totals["folder"]+=6
    for order in [[folder/"a.xml",hidden,folder/"Z.Xml"],[folder/"Z.Xml",folder/"a.xml",hidden]]:
        docs=check([*order,*PROFILE],4,gold="batch" if order[1]==hidden else None)
        assert sorted(d["verdict"] for d in docs)==["INPUT_ERROR","PASS","UNSUPPORTED"]
        totals["batch"]+=1
    # Exercise the complete document priority chain with the same inputs in reverse.
    batch = []
    for idx, data in enumerate([GOOD, fatal, b"<", partial, CII]):
        path = root / f"mixed-{idx}.xml"
        path.write_bytes(data)
        batch.append(path)
        for paths in [batch, batch[::-1]]:
            mixed = check([*paths, *PROFILE], idx)
            assert sorted(d["verdict"] for d in mixed) == sorted(
                ["PASS", "FAIL", "INPUT_ERROR", "INCOMPLETE", "UNSUPPORTED"][:idx + 1])
            totals["priority"] += 1
    for paths in [batch, batch[::-1]]:
        check([*paths, *PROFILE], 5, missing, run_error="RULES_MISSING")
        totals["priority"] += 1
    # Nobody writes to this pipe: opening it would wait for ever.
    if hasattr(os,"mkfifo"):
        pipe=root/"pipe.xml"
        os.mkfifo(pipe)
        d=check([pipe,*PROFILE],2)[0]
        assert d["error"]["code"]=="READ_FAILED" and "use -" in d["error"]["message"]
        totals["pipe"]+=1
    # stdin blocks the first entry until the second file has disappeared.
    victim=root/"victim.xml"
    victim.write_bytes(GOOD)
    with subprocess.Popen([BIN,"check","-",victim,hidden,*PROFILE,*JSON],stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE,stderr=subprocess.PIPE) as proc:
        # Feed more than the pipe can buffer. The reader must have started D1.
        proc.stdin.write(GOOD + b" " * (2*1024*1024))
        proc.stdin.flush()
        victim.unlink()
        out,err=proc.communicate(timeout=45)
        assert proc.returncode==2 and not err
        docs=json.loads(out)["documents"]
        assert [d["verdict"] for d in docs]==["PASS","INPUT_ERROR","PASS"]
        assert docs[1]["error"]["code"]=="READ_FAILED"
        totals["deleted"]+=1


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        suite(Path(temp))
    print("Offline CLI cases",sum(totals.values()),dict(totals))
