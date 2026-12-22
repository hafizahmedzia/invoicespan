"""Cross-check the workspace, lockfile and resolved engine before running CI."""
import json
import subprocess
import tomllib
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def toml(path):
    return tomllib.loads(Path(path).read_text())


pins = json.loads(Path("versions.lock.json").read_text())
workspace = toml("Cargo.toml")["workspace"]
package = workspace["package"]
require(package["edition"] == pins["edition"], "edition drift")
require(package["version"] == pins["workspace"], "workspace version drift")
require(toml("rust-toolchain.toml")["toolchain"]["channel"] ==
        package["rust-version"] == pins["rust"], "toolchain drift")

engine = pins["engine"]
name = engine["name"]
require(workspace["dependencies"][name] == {
    "version": "=" + engine["version"],
    "default-features": False,
    "features": ["fetch"],
}, "ADR-004 requires the exact engine with fetch only")
require(engine["features"] == ["fetch"] and engine["default_features"] is False,
        "unexpected engine configuration")
direct = {**pins["dependencies"], name: engine["version"]}
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1"]))
packages = {p["id"]: p for p in metadata["packages"]}
nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
seen = set()
for member in metadata["workspace_members"]:
    for edge in nodes[member]["deps"]:
        dep = packages[edge["pkg"]]
        if dep["id"] in metadata["workspace_members"]:
            continue
        key = dep["name"]
        require(key in direct and dep["version"] == direct[key],
                f"unexpected direct dependency or version: {key} {dep['version']}")
        seen.add(key)
require(seen == set(direct), "direct dependency inventory drift")
resolved = [p for p in packages.values() if p["name"] == name]
require(len(resolved) == 1 and nodes[resolved[0]["id"]]["features"] == ["fetch"],
        "engine feature unification enabled an unexpected feature")
# A path crate has no checksum in Cargo.lock; check_vendor.py compares its contents.
require(pins["vendor"].get(name) == engine["checksum"], "engine checksum drift")
require(toml("Cargo.toml")["patch"] == {"crates-io": {
    crate: {"path": f"vendor/{crate}"} for crate in pins["vendor"]}}, "unexpected patch")
for crate in pins["vendor"]:
    locked = [p for p in toml("Cargo.lock")["package"] if p["name"] == crate]
    require(len(locked) == 1 and locked[0]["version"] == engine["version"]
            and "source" not in locked[0], f"{crate} is not the vendored copy")
print(f"Verified {len(seen)} direct dependencies and fetch-only engine.")
