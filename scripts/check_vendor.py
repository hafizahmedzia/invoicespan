"""Prove that vendor/ is the published crates plus our one reviewed patch.

Downloads both packages from crates.io, checks their SHA-256 against
versions.lock.json, drops the directories we do not ship, applies the patch and
compares every file. `--write` rebuilds vendor/ the same way.
"""
import hashlib
import io
import json
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VENDOR = ROOT / "vendor"
PATCH = VENDOR / "peppol-3.1.0.patch"
# bundles/ holds compiled CEN rules (EUPL): never in this repository (ADR-003).
DROP = {"bundles", "tests", "examples", "Cargo.lock", "Cargo.toml.orig", ".cargo_vcs_info.json"}
RULES = {".sch", ".xsl", ".xslt", ".xsd", ".xml", ".jar", ".zip", ".gz"}


def fail(message):
    raise SystemExit(f"vendor check failed: {message}")


def download(name, version, digest):
    url = f"https://static.crates.io/crates/{name}/{name}-{version}.crate"
    request = urllib.request.Request(url, headers={"User-Agent": "vendor-check"})
    for wait in (0, 5, 20):
        time.sleep(wait)
        try:
            data = urllib.request.urlopen(request, timeout=60).read()
            break
        except (urllib.error.URLError, TimeoutError):
            continue
    else:
        fail(f"could not download {name}")
    if hashlib.sha256(data).hexdigest() != digest:
        fail(f"{name} does not have the pinned SHA-256")
    return data


def build(target):
    pins = json.loads((ROOT / "versions.lock.json").read_text())
    version = pins["engine"]["version"]
    if pins["vendor"][pins["engine"]["name"]] != pins["engine"]["checksum"]:
        fail("engine checksum differs in versions.lock.json")
    for name, digest in pins["vendor"].items():
        prefix = f"{name}-{version}/"
        with tarfile.open(fileobj=io.BytesIO(download(name, version, digest))) as archive:
            for member in archive:
                path = member.name.removeprefix(prefix)
                if member.isdir():
                    continue
                if not member.isfile() or path == member.name or ".." in Path(path).parts:
                    fail(f"unexpected entry in {name}")
                if Path(path).parts[0] in DROP:
                    continue
                out = target / name / path
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(archive.extractfile(member).read())
    done = subprocess.run(["patch", "-p1", "--fuzz=0", "--no-backup-if-mismatch", "-i", PATCH],
                          cwd=target, capture_output=True, text=True)
    if done.returncode:
        fail(f"patch does not apply\n{done.stdout}{done.stderr}")
    return list(pins["vendor"])


def files(root, names):
    return {p.relative_to(root).as_posix(): p.read_bytes()
            for name in names for p in (root / name).rglob("*") if p.is_file()}


with tempfile.TemporaryDirectory() as temp:
    names = build(Path(temp))
    if "--write" in sys.argv[1:]:
        for name in names:
            shutil.rmtree(VENDOR / name, ignore_errors=True)
            shutil.copytree(Path(temp) / name, VENDOR / name)
    want, have = files(Path(temp), names), files(VENDOR, names)
    if want != have:
        fail("differs: " + ", ".join(sorted(k for k in want.keys() | have.keys()
                                             if want.get(k) != have.get(k))))
    extra = {p.name for p in VENDOR.iterdir()} - {*names, PATCH.name, "README.md"}
    if extra:
        fail("unexpected files: " + ", ".join(sorted(extra)))
    rules = [k for k in have if Path(k).suffix in RULES]
    if rules:
        fail("rule or archive files present: " + ", ".join(rules))
print(f"Verified {len(have)} vendored files: published {' and '.join(names)} plus {PATCH.name}.")
