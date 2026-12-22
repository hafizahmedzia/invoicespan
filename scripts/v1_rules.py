"""`rules update`, `rules use` and what `check` makes of them.

"online": update of every version in one command.
Otherwise in an OS network sandbox and not as root (one case needs a folder that cannot be
written): ISPAN_RULES_DIR has every pack, ISPAN_SMOKE_SOURCES the official source files.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time

ISPAN = Path("target/debug/ispan").resolve()
SOURCES = Path(os.environ.get("ISPAN_SMOKE_SOURCES", "none"))
GOOD = Path("core/tests/fixtures/example.xml").read_bytes()
# The last two come from one package.
PACKS = ("peppol@3.0.22", "peppol@3.1.0", "xrechnung@3.0.2", "en16931@1.3.16")
CHOICE = "ispan-selection.toml"
LOCK = "ispan-selection.lock"
STEP = 0.04  # seconds between two moments at which an update is killed


def run(cache, *args, code=0, data=b""):
    result = subprocess.run([ISPAN, *args], env=dict(os.environ, ISPAN_RULES_DIR=str(cache)),
                            input=data, capture_output=True, timeout=120)
    assert result.returncode == code, (args, result.returncode, result.stderr)
    return result


def listing(cache, code=0):
    return json.loads(run(cache, "rules", "list", "--format", "json", code=code).stdout)


def states(cache):
    return {f"{r['id']}@{r['version']}": r["status"] for r in listing(cache)["profiles"] if r["version"] != "*"}


def check(cache, *args, code=0):
    report = json.loads(run(cache, "check", "-", *args, "--format", "json", code=code, data=GOOD).stdout)
    return report["profile"]["version"], report["profile"]["selected_by"], (report["run_error"] or {}).get("code")


def seeded(cache, without=""):
    """A cache that has the downloads, so that update needs no network."""
    (cache / "downloads").mkdir(parents=True, exist_ok=True)
    for source in SOURCES.iterdir():
        if source.suffix in (".gz", ".jar", ".zip") and not (without and without in source.name):
            shutil.copy(source, cache / "downloads")
    return cache


def files(folder):
    return {p: (p.stat().st_mtime_ns, p.stat().st_ino) for p in folder.rglob("*") if p.is_file()}


def pack(cache, version):
    return next(p for p in (cache / "rules").iterdir() if p.name.endswith("-" + version))


def update(root):
    """With network: every version in one command, then nothing left to do."""
    cache = root / "all"
    out = run(cache, "rules", "update").stdout.decode().splitlines()
    assert out == [p.replace("@", " ") + (" ready" if p != PACKS[-1] else " already ready") for p in PACKS]
    before = files(cache / "rules")
    out = run(cache, "rules", "update").stdout.decode().splitlines()
    assert out == [p.replace("@", " ") + " already ready" for p in PACKS]
    assert files(cache / "rules") == before
    return 2


def one_profile(root):
    one = seeded(root / "one")
    run(one, "rules", "update", "en16931")
    assert states(one) == dict(zip(PACKS, ("MISSING", "MISSING", "READY", "READY")))
    for name, code in (("peppol@3.1.0", 2), ("other", 2), ("zugferd", 4)):
        run(root / "none", "rules", "update", name, code=code)
    assert not (root / "none").exists()
    return 4


def one_fails(cache, root):
    """No source and no network for one version: the others still work."""
    copy = root / "partial"
    shutil.copytree(cache, copy)
    shutil.rmtree(pack(copy, "3.1.0"))
    shutil.rmtree(pack(copy, "3.0.2"))
    seeded(copy, without="3.1.0")
    before = files(pack(copy, "3.0.22"))
    result = run(copy, "rules", "update", code=5)
    assert result.stdout.decode().splitlines() == ["peppol 3.0.22 already ready", "peppol 3.1.0 failed",
                                                   "xrechnung 3.0.2 ready", "en16931 1.3.16 already ready"]
    assert b"peppol 3.1.0: error: " in result.stderr and result.stderr.count(b"cause: network") == 1
    assert states(copy) == dict(zip(PACKS, ("READY", "MISSING", "READY", "READY")))
    assert files(pack(copy, "3.0.22")) == before
    assert check(copy, "--profile", "peppol@3.0.22") == ("3.0.22", "ARGUMENT", None)
    return 1


def killed(cache, root):
    """Stop an update at many moments: the ready pack never changes, and update recovers."""
    def attempt(i):
        copy = root / f"killed-{i}"
        shutil.copytree(cache, copy)
        shutil.rmtree(pack(copy, "3.1.0"))
        seeded(copy)
        before = files(pack(copy, "3.0.22"))
        with subprocess.Popen([ISPAN, "rules", "update", "peppol"], env=dict(os.environ, ISPAN_RULES_DIR=str(copy)),
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as process:
            time.sleep(STEP * i)
            process.send_signal(signal.SIGKILL)
        stopped = process.returncode == -signal.SIGKILL
        assert files(pack(copy, "3.0.22")) == before
        assert states(copy)["peppol@3.0.22"] == "READY"
        assert check(copy, "--profile", "peppol@3.0.22")[2] is None
        run(copy, "rules", "update", "peppol")
        assert states(copy)["peppol@3.1.0"] == "READY"
        shutil.rmtree(copy)
        return stopped

    with ThreadPoolExecutor(4) as pool:
        stopped = sum(pool.map(attempt, range(12)))
    assert stopped >= 3, stopped
    return 12


def both_choices(cache):
    """Two profiles at the same moment: neither choice may get lost, and the verdict shows it."""
    kvk = GOOD.replace(b'schemeID="0088">0000000000000', b'schemeID="0106">0000')
    assert kvk != GOOD
    for _ in range(25):
        run(cache, "rules", "use", "peppol")
        run(cache, "rules", "use", "xrechnung")
        with ThreadPoolExecutor(2) as pool:
            for d in [pool.submit(run, cache, "rules", "use", p) for p in ("peppol@3.1.0", "xrechnung@3.0.2")]:
                d.result()
        assert listing(cache)["selection"] == [{"id": "peppol", "version": "3.1.0"}, {"id": "xrechnung", "version": "3.0.2"}]
    # 3.0.22 accepts this invoice. With the choice lost, this would be a wrong PASS.
    run(cache, "check", "-", "--profile", "peppol@3.0.22", data=kvk)
    run(cache, "check", "-", "--profile", "peppol", code=1, data=kvk)


def boundaries(cache):
    """The whole file counts, up to its limit. Broken links and unknown names are not "no choice"."""
    file, choice = cache / CHOICE, b'schema = 1\n[selected]\npeppol = "3.1.0"\n'
    for size, good in ((65_535, True), (65_536, True), (65_537, False)):
        file.write_bytes(b"#" * (size - len(choice) - 1) + b"\n" + choice)
        assert file.stat().st_size == size
        seen = check(cache, "--profile", "peppol", code=0 if good else 5)
        assert seen[2] == (None if good else "RULES_SELECTION") and (not good or seen[0] == "3.1.0")
        listing(cache, 0 if good else 5)
    file.write_bytes(choice.replace(b"peppol", b"pepol"))
    assert check(cache, "--profile", "peppol", code=5)[2] == "RULES_SELECTION"
    file.unlink()
    file.symlink_to(cache / "nowhere")
    assert check(cache, "--profile", "peppol", code=5)[2] == "RULES_SELECTION"
    listing(cache, 5)
    run(cache, "rules", "use", "peppol@3.1.0")
    assert not file.is_symlink() and check(cache, "--profile", "peppol")[0] == "3.1.0"


def use(cache):
    default = check(cache, "--profile", "peppol")
    assert default[1:] == ("DATE", None)
    for version in ("3.1.0", "3.0.22"):
        assert run(cache, "rules", "use", "peppol@" + version).stdout.decode() == f"peppol now means peppol@{version}\n"
        assert check(cache, "--profile", "peppol") == (version, "RULES_USE", None)
        assert listing(cache)["selection"] == [{"id": "peppol", "version": version}]
        assert [r["version"] for r in listing(cache)["profiles"] if r["id"] == "peppol" and r["selected"]] == [version]
        other = "3.1.0" if version == "3.0.22" else "3.0.22"
        assert check(cache, "--profile", "peppol@" + other) == (other, "ARGUMENT", None)
        assert f"peppol {version} already ready".encode() in run(cache, "rules", "fetch", "peppol").stdout
    assert check(cache, "--profile", "xrechnung", code=1) == ("3.0.2", "DATE", None)
    # A file nobody can use stops the run; a written version does not need it.
    for text in ("", "peppol", 'schema = 1\n[selected]\npeppol = "3.0.21"\n'):
        (cache / CHOICE).write_text(text)
        assert check(cache, "--profile", "peppol", code=5)[2] == "RULES_SELECTION"
        assert check(cache, "--profile", "peppol@3.0.22")[2] is None
        run(cache, "rules", "fetch", "peppol", code=5)
        assert listing(cache, 5)["run_error"]["code"] == "RULES_SELECTION"
        run(cache, "rules", "use", "peppol")
        assert check(cache, "--profile", "peppol") == default
    # Whatever was in the file, also for another profile: after a choice that worked, it can be read.
    for value in ("9.9", "x" * 65_489, '3.0.2\\" #'):
        (cache / CHOICE).write_text(f'schema=1\n[selected]\nxrechnung="{value}"\n')
        assert check(cache, "--profile", "peppol", code=5)[2] == "RULES_SELECTION"
        assert listing(cache, 5)["run_error"]["code"] == "RULES_SELECTION"
        run(cache, "rules", "use", "peppol@3.1.0")
        assert listing(cache)["selection"] == [{"id": "peppol", "version": "3.1.0"}]
        assert check(cache, "--profile", "peppol") == ("3.1.0", "RULES_USE", None)
    run(cache, "rules", "use", "peppol")
    for name, code in (("peppol@9.9", 2), ("other", 2), ("", 2), ("zugferd", 4)):
        run(cache, "rules", "use", name, code=code)
    # Two at once: the file is always whole, and one of them wins. Every result is read:
    # a future that nobody asks keeps its failure to itself.
    with ThreadPoolExecutor(4) as pool:
        uses = [pool.submit(run, cache, "rules", "use", ("peppol@3.1.0", "peppol@3.0.22")[i % 2]) for i in range(40)]
        checks = [pool.submit(check, cache, "--profile", "peppol") for _ in range(50)]
        for d in uses:
            assert d.result().stdout.startswith(b"peppol now means peppol@3.")
        for d in checks:
            version, by, error = d.result()
            assert error is None and (by == "RULES_USE" or (version, by) == default[:2]), d.result()
    both_choices(cache)
    boundaries(cache)
    assert sorted(p.name for p in cache.iterdir() if p.name.startswith("ispan-selection")) == [LOCK, CHOICE]
    before = (cache / CHOICE).read_bytes()
    cache.chmod(0o500)
    try:
        assert b"RULES_SELECTION" in run(cache, "rules", "use", "peppol@3.1.0", code=5).stderr
        assert (cache / CHOICE).read_bytes() == before
    finally:
        cache.chmod(0o700)
    return 36


if __name__ == "__main__":
    if not __debug__ or (len(sys.argv) == 1 and os.geteuid() == 0):
        raise SystemExit("needs assertions and a normal user")
    with tempfile.TemporaryDirectory() as temp:
        top = Path(temp)
        if sys.argv[1:] == ["online"]:
            print(update(top), "online rules update cases passed")
            raise SystemExit
        ready = top / "ready"
        shutil.copytree(os.environ["ISPAN_RULES_DIR"], ready)
        with ThreadPoolExecutor(3) as threads:
            jobs = [threads.submit(one_profile, top), threads.submit(one_fails, ready, top),
                    threads.submit(killed, ready, top)]
            cases = sum(job.result() for job in jobs)
        cases += use(ready)
    print(cases, "rules update and rules use cases passed")
