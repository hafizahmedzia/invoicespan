"""Pack one release binary with its licenses, and print the SHA-256 of the archive.

usage: v1_package.py BINARY TARGET OUT
Nothing is uploaded. The same binary always gives the same archive, byte for byte: a second
packing must match, or the script stops. A crate without a license text, or an engine without its schema
notices, stops the build.
"""
import gzip
import hashlib
import io
import json
import re
import subprocess
import sys
import tarfile
import time
import zipfile
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEXT = re.compile(r"(?i)(un)?licen[cs]e|copying|copyright|notice")
# Text of the schemas inside the engine (ADR-003).
NOTICES = {"LicenseRef-OASIS-Copyright-Notice.txt", "LicenseRef-UN-CEFACT-Copyright-Notice.txt",
           "W3C-19980720.txt"}
HEAD = """Licenses of the software inside this ispan binary
================================================

ispan itself: Apache-2.0, see the file LICENSE.
The Rust standard library, with musl on Linux: see COPYRIGHT-RUST.html.
einvoice-validator and einvoice-xpath-eval are changed: vendor/peppol-3.1.0.patch in
https://github.com/hafizahmedzia/invoicespan
No validation rules are inside: "ispan rules fetch" downloads them from their publishers.

"""


def linked(target):
    """Every crate that the binary is built from, without build and test tools."""
    data = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target], cwd=ROOT))
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    todo, seen = [i for i, p in packages.items() if p["name"] == "invoicespan"], set()
    while todo:
        crate = todo.pop()
        if crate not in seen:
            seen.add(crate)
            todo += [d["pkg"] for d in nodes[crate]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    return sorted((packages[i] for i in seen - set(data["workspace_members"])),
                  key=lambda p: (p["name"], p["version"]))


def licenses(crates):
    texts, names = defaultdict(list), set()
    for crate in crates:
        folder = Path(crate["manifest_path"]).parent
        found = [f for f in sorted(folder.iterdir()) if f.is_file() and TEXT.match(f.name)]
        found += [f for f in sorted(folder.glob("LICENSES/*")) if f.is_file()]
        if not found:
            raise SystemExit(f"{crate['name']} {crate['version']}: no license text")
        for file in found:
            text = file.read_text(encoding="utf-8").replace("\r\n", "\n").strip()
            texts[text].append(f"{crate['name']} {crate['version']} ({file.name})")
            if crate["name"] == "einvoice-validator":
                names.add(file.name)
    if not NOTICES <= names:
        raise SystemExit("einvoice-validator: schema notices are missing")
    out = [HEAD, "Crates\n------\n"]
    out += [f"{c['name']} {c['version']}: {c['license']}\n" for c in crates]
    for text, users in texts.items():
        out.append("\n" + "=" * 80 + "\n" + "\n".join(users) + "\n" + "-" * 80 + "\n" + text + "\n")
    return "".join(out).encode()


def packed(name, files, windows):
    """The archive as bytes, without a clock, a user or a file system in it."""
    raw = io.BytesIO()
    if windows:
        with zipfile.ZipFile(raw, "w") as pack:
            for file, data in files.items():
                info = zipfile.ZipInfo(f"{name}/{file}", (1980, 1, 1, 0, 0, 0))
                info.create_system, info.external_attr = 0, 0
                pack.writestr(info, data, zipfile.ZIP_DEFLATED, 9)
        return raw.getvalue()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as pack:
        for file, data in files.items():
            info = tarfile.TarInfo(f"{name}/{file}")
            info.size, info.mode = len(data), 0o755 if file == "ispan" else 0o644
            pack.addfile(info, io.BytesIO(data))
    return gzip.compress(raw.getvalue(), 9, mtime=0)


def main(binary, target, out):
    version = json.loads((ROOT / "versions.lock.json").read_text())["workspace"]
    crates = linked(target)
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], cwd=ROOT, text=True).strip()
    windows = "windows" in target
    name = f"ispan-{version}-{target}"
    files = {
        "ispan.exe" if windows else "ispan": Path(binary).read_bytes(),
        "LICENSE": (ROOT / "LICENSE").read_bytes(),
        "LICENSES.txt": licenses(crates),
        "COPYRIGHT-RUST.html": Path(sysroot, "share/doc/rust/COPYRIGHT-library.html").read_bytes(),
    }
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    archive = out / (name + (".zip" if windows else ".tar.gz"))
    first = packed(name, files, windows)
    time.sleep(1.1)  # gzip counts in seconds
    if packed(name, files, windows) != first:
        raise SystemExit("the same files gave two different archives")
    archive.write_bytes(first)
    digest = hashlib.sha256(first).hexdigest()
    (out / (archive.name + ".sha256")).write_bytes(f"{digest}  {archive.name}\n".encode())
    size = len(files["ispan.exe" if windows else "ispan"])
    print(f"{digest}  {archive.name}  ({len(crates)} crates, binary {size / 1e6:.1f} MB)")


if __name__ == "__main__":
    main(*sys.argv[1:])
