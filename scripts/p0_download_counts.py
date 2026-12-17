"""Count visits to the pinned engine's download function using LLDB."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

binary = Path("target/debug/ispan").resolve()
src = next((Path(os.environ.get("CARGO_HOME", Path.home()/".cargo"))/"registry/src").glob("*/einvoice-validator-0.4.0/src/rulesets/fetch/mod.rs"))
sources = Path(os.environ["ISPAN_SMOKE_SOURCES"])
archive = next(sources.glob("*.tar.gz"))
jar = next(sources.glob("*.jar"))
for case, expected in (("archive",0), ("skeleton",0), ("archive-online",1)):
    with tempfile.TemporaryDirectory() as temp:
        folder = Path(temp)
        if case=="archive":
            (folder/archive.name).write_bytes(b"corrupt")
        if case=="skeleton":
            shutil.copy(archive,folder)
        (folder/jar.name).write_bytes(b"corrupt")
        cache = folder/"cache"
        run = subprocess.run([os.environ.get("LLDB", "lldb"), "--batch",
                              "-o", "settings set target.disable-aslr false",
                              "-o",f"breakpoint set -f {src} -l 452",
                              "-o","breakpoint modify --auto-continue true 1",
                              "-o","run","-o","breakpoint list 1","--",str(binary),
                              "rules","fetch","peppol","--from-dir",str(folder)],
                             env=dict(os.environ,ISPAN_RULES_DIR=str(cache)), text=True,
                             capture_output=True,timeout=200)
        log = run.stdout + run.stderr
        assert "status = 5" in log and "FETCH_FAILED" in log and "cause: hash" in log, log[-700:]
        assert "locations = 1, resolved = 1" in log and f"hit count = {expected}" in log, log[-700:]
        if expected:
            assert (cache/"downloads"/archive.name).read_bytes() == archive.read_bytes()
        print(case,expected,"download calls",flush=True)
