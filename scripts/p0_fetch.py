"""Run in an OS network sandbox with an independently verified source directory."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import os
import shutil
import subprocess
import tempfile

sources = Path(os.environ["ISPAN_SMOKE_SOURCES"])
archive = next(sources.glob("*.tar.gz"))
jar = next(sources.glob("*.jar"))
binary = Path("target/debug/ispan").resolve()


def state(cache):
    raw = subprocess.check_output([binary,"rules","list","--format","json"],
                                  env=dict(os.environ, ISPAN_RULES_DIR=str(cache)))
    return json.loads(raw)["profiles"][0]["status"]


def fetch(cache, folder=None, codes=(0,)):
    args = [binary,"rules","fetch","peppol@3.0.22"]
    if folder:
        args.extend(["--from-dir", folder])
    result = subprocess.run(args,env=dict(os.environ, ISPAN_RULES_DIR=str(cache)),
                            capture_output=True,timeout=120)
    assert result.returncode in codes, (cache.name, result.returncode)
    if result.returncode == 5:
        assert b"FETCH_FAILED" in result.stderr
        if cache.name in ("bad-archive", "bad-jar"):
            assert result.stderr.endswith(b"cause: hash\n")
        if cache.name in ("no-jar", "no-net"):
            assert b"cause: network" in result.stderr
        if cache.name == "unwritable":
            assert result.stderr.endswith(b"cause: cache\n")
    return result


with tempfile.TemporaryDirectory() as td:
    root = Path(td)
    cache = root/"rules-cache"
    assert state(cache) == "MISSING"
    fetch(cache, sources)
    assert state(cache) == "READY"
    assert b"already ready" in fetch(cache).stdout
    def folder(name, archive_bytes=None, jar_bytes=None):
        path = root / name
        path.mkdir()
        for source, data in ((archive, archive_bytes), (jar, jar_bytes)):
            if data is not None:
                (path/source.name).write_bytes(data)
        return path

    good, skeleton = archive.read_bytes(), jar.read_bytes()
    part = folder("part", good)
    previous = root/"previous"
    (previous/"downloads").mkdir(parents=True)
    shutil.copy(jar,previous/"downloads")
    # Every case has its own cache, so they can run side by side.
    with ThreadPoolExecutor(max_workers=4) as pool:
        for job in [
            pool.submit(fetch, root/"no-net", None, (5,)),
            pool.submit(fetch, root/"no-jar", part, (5,)),
            pool.submit(fetch, previous, part),
            pool.submit(fetch, root/"bad-jar", folder("part-bad-jar", good, b"bad"), (5,)),
            pool.submit(fetch, root/"bad-archive", folder("part-bad-archive", b"bad", skeleton), (5,)),
        ]:
            job.result()
    assert state(previous) == "READY"
    for failure in ("bad-jar","bad-archive","no-net","no-jar"):
        assert state(root/failure)=="MISSING"
    next(cache.glob("rules/*/xslt/*.xslt")).write_bytes(b"broken")
    assert state(cache)=="INVALID"
    fetch(cache,sources)
    assert state(cache)=="READY"
    concurrent = root/"concurrent"
    with ThreadPoolExecutor(max_workers=2) as pool:
        jobs = [pool.submit(fetch,concurrent,sources,(0,5)) for _ in range(2)]
        codes = [f.result().returncode for f in jobs]
    assert 0 in codes and state(concurrent)=="READY"
    locked = root/"unwritable"
    locked.mkdir(mode=0o500)
    try:
        fetch(locked,sources,(5,))
    finally:
        locked.chmod(0o700)
    print("Offline fetch cases 10/10, concurrent exit codes", codes)
