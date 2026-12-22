"""Verify every shipped example against the two source tables, including CLI status."""
from pathlib import Path
import json
import subprocess
import sys
import tomllib

ROOT = Path("examples/invoices")
PASS = {"pass-cross-border", "pass-de-to-de"}
PACK = Path("rules-pack")
profile = next(p for p in tomllib.loads((PACK / "profiles.toml").read_text())["profile"]
               if (p["id"], p["version"]) == ("peppol", "3.0.22"))
entries, terms = [tomllib.loads((PACK / profile[k]).read_text())["rule"] for k in ("explanations", "bt_map")]
files = sorted(ROOT.glob("*.xml"))
assert len(entries) == 22 and {p.stem for p in files} == PASS | {"fail-" + rid for rid in entries}


def verify(path, doc):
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
    for path, doc in zip(paths, report["documents"], strict=True):
        verify(path, doc)
    summary = report["summary"]
    assert summary["entries"] == len(paths)
    assert summary["explained_findings"] == sum(
        f["rule_id"] in entries for d in report["documents"] for f in d["findings"])
    return summary


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    if len(sys.argv) == 2:
        summary = validate(Path(sys.argv[1]).read_bytes(), files)
        assert summary["pass"] == 2 and summary["fail"] == 22 and summary["exit_code"] == 1
        print("Example workflow folder verified", summary)
    else:
        for path in files:
            result = subprocess.run(["target/debug/ispan", "check", path, "--profile", "peppol@3.0.22",
                                     "--format", "json"], capture_output=True, timeout=60)
            expected = 0 if path.stem in PASS else 1
            assert result.returncode == expected and not result.stderr, path.name
            assert validate(result.stdout, [path])["exit_code"] == expected
        print("24/24 samples: 2 clean passes, 22 target fatal rules with ordered terms and explanations")
