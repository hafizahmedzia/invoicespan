"""LLDB interruption test for einvoice-validator 0.4.0 with debug symbols."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

binary = Path("target/debug/ispan").resolve()
sources = Path(os.environ["ISPAN_SMOKE_SOURCES"])
original = Path(os.environ["ISPAN_RULES_DIR"])
source = Path("vendor/einvoice-validator/src/rulesets/fetch/mod.rs").resolve(strict=True)
stages = {
    249: "archive", 251: "skeleton", 253: "compile", 304: "staging",
    312: "before rename", 313: "between renames", 314: "after rename",
}

def interrupt(line, label):
    with tempfile.TemporaryDirectory() as temp:
        cache = Path(temp)/"test-cache"
        shutil.copytree(original/"rules", cache/"rules")
        next(cache.glob("rules/*/xslt/*.xslt")).write_bytes(b"bad")
        env = dict(os.environ, ISPAN_RULES_DIR=str(cache))
        args = [str(binary), "rules", "fetch", "peppol@3.0.22", "--from-dir", str(sources)]
        def status():
            raw = subprocess.check_output([binary,"rules","list","--format","json"], env=env)
            return json.loads(raw)["profiles"][0]["status"]
        assert status() == "INVALID"
        result = subprocess.run([os.environ.get("LLDB", "lldb"), "--batch",
                              "-o", "settings set target.disable-aslr false",
                              "-o",f"breakpoint set -f {source} -l {line}",
                                 "-o","run","-o","process kill","--",*args],
                                env=env, text=True, capture_output=True, timeout=90)
        log = result.stdout+result.stderr
        assert "stop reason = breakpoint" in log and f"mod.rs:{line}" in log and any(s in log.lower() for s in ("killed", "sigkill", "exited with status = 9")), log[-1100:]
        before = status()
        print(line,label,before,flush=True)
        assert before == ("READY" if line == 314 else "MISSING" if line == 313 else "INVALID")
        subprocess.run(args,env=env,capture_output=True,check=True,timeout=90)
        assert status()=="READY"

# Each stage has its own cache, so the slow debugger sessions can overlap.
with ThreadPoolExecutor(4) as pool:
    list(pool.map(interrupt, stages, stages.values()))
print("7/7 interrupted and recovered")
