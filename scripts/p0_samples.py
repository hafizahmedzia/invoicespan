"""Verify every shipped Peppol example against the source tables of the version that ran."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import subprocess
import sys
import tomllib

ROOT = Path("examples/invoices")
PASS = {"pass-cross-border", "pass-de-to-de"}
PACK = Path("rules-pack")
VERSIONS = ("3.0.22", "3.1.0")


def tables(version):
    profile = next(p for p in tomllib.loads((PACK / "profiles.toml").read_text())["profile"]
                   if (p["id"], p["version"]) == ("peppol", version))
    rules = next(s for s in profile["rule_set"] if "UBL_INVOICE" in s["documents"])
    return [tomllib.loads((PACK / rules[k]).read_text())["rule"] for k in ("explanations", "bt_map")]


SOURCES = {version: tables(version) for version in VERSIONS}
files = sorted(ROOT.glob("*.xml"))
targets = {p.stem.removeprefix("fail-") for p in files} - PASS
assert len(files) == 24 and len(targets) == 22
assert all(targets <= entries.keys() for entries, _ in SOURCES.values())


def verify(path, doc, entries, terms):
    assert len(doc["checks"]) == 3 and all(c["status"] == "RAN" for c in doc["checks"])
    assert doc["path"] is None
    if path.stem in PASS:
        assert doc["verdict"] == "PASS" and not doc["findings"], path.name
        return
    target = path.stem.removeprefix("fail-")
    assert doc["verdict"] == "FAIL"
    assert any(f["rule_id"] == target and f["severity"] == "FATAL" for f in doc["findings"]), target
    for f in doc["findings"]:
        rid = f["rule_id"]
        assert f["bt"] == terms.get(rid, [])
        assert f["explanation"] == ({k: entries[rid][k] for k in ("title", "why", "fix")}
                                     if rid in entries else None)


def validate(raw, paths):
    assert b"XX00TEST" not in raw and b"Example GmbH" not in raw
    report = json.loads(raw)
    assert report["masked"] and report["run_error"] is None
    entries, terms = SOURCES[report["profile"]["version"]]
    for path, doc in zip(paths, report["documents"], strict=True):
        verify(path, doc, entries, terms)
    summary = report["summary"]
    assert summary["entries"] == len(paths)
    assert summary["explained_findings"] == sum(
        f["rule_id"] in entries for d in report["documents"] for f in d["findings"])
    return summary


def sample(case):
    version, path = case
    result = subprocess.run(["target/debug/ispan", "check", path, "--profile", "peppol@" + version,
                             "--format", "json"], capture_output=True, timeout=60)
    expected = 0 if path.stem in PASS else 1
    assert result.returncode == expected and not result.stderr, path.name
    assert validate(result.stdout, [path])["exit_code"] == expected


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    if len(sys.argv) == 2:
        summary = validate(Path(sys.argv[1]).read_bytes(), files)
        assert summary["pass"] == 2 and summary["fail"] == 22 and summary["exit_code"] == 1
        print("Example workflow folder verified", summary)
    else:
        cases = [(version, path) for version in VERSIONS for path in files]
        with ThreadPoolExecutor(4) as pool:
            print(sum(1 for _ in pool.map(sample, cases)), "of 48 samples: 2 clean passes and 22 target "
                  "fatal rules, with ordered terms and explanations, in", *VERSIONS)
