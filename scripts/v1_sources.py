"""Download the pinned official test files named in versions.lock.json, and nothing else.

python3 scripts/v1_sources.py DIR NAME...   -> DIR/NAME.<ext>, archives also unpacked in DIR/NAME/
A file that is already there with the pinned hash is not downloaded again.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path, PurePosixPath
import hashlib
import io
import json
import sys
import tarfile
import time
import urllib.request
import zipfile

PINS = json.loads(Path("versions.lock.json").read_text())["test_sources"]


def download(url):
    for attempt in range(4):
        try:
            with urllib.request.urlopen(url, timeout=60) as response:
                return response.read()
        except OSError:
            if attempt == 3:
                raise
            time.sleep(2 ** attempt)


def inside(name):
    path = PurePosixPath(name)
    if path.is_absolute() or ".." in path.parts:
        raise SystemExit("unsafe archive path")
    return path


def unpack(raw, kind, target):
    if kind == "zip":
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            for entry in archive.infolist():
                inside(entry.filename)
            archive.extractall(target)
    else:
        with tarfile.open(fileobj=io.BytesIO(raw), mode="r:gz") as archive:
            for member in archive:
                parts = inside(member.name).parts[1:]
                if member.isfile() and parts:
                    path = target.joinpath(*parts)
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(archive.extractfile(member).read())


def fetch(root, name):
    pin = PINS[name]
    kind = "tar.gz" if "/tar.gz/" in pin["url"] else pin["url"].rsplit(".", 1)[1]
    path = root / f"{name}.{kind}"
    raw = path.read_bytes() if path.exists() else download(pin["url"])
    digest = hashlib.sha256(raw).hexdigest()
    if digest != pin["sha256"]:
        raise SystemExit(f"{name}: SHA-256 {digest} is not the pinned one")
    path.write_bytes(raw)
    if kind != "jar" and not (root / name).exists():
        unpack(raw, kind, root / name)
    return f"{name} verified"


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(4) as pool:
        for line in pool.map(lambda n: fetch(folder, n), sys.argv[2:]):
            print(line)
