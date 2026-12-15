"""Network-enabled failure test. No invoice is read."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

bin_path = Path("target/debug/ispan").resolve()
pinned = json.loads(subprocess.check_output([bin_path, "rules", "list", "--format", "json"]))["profiles"][0]["rules"]
archive, jar = pinned["sources"]
with tempfile.TemporaryDirectory() as temp:
    cache = Path(temp)/"empty"
    (Path(temp)/jar["file"]).write_bytes(b"wrong")
    p = subprocess.run([bin_path,"rules","fetch","peppol","--from-dir",temp],
                       env=dict(os.environ, ISPAN_RULES_DIR=str(cache)), capture_output=True,timeout=180)
    assert p.returncode == 5 and b"FETCH_FAILED" in p.stderr
    downloads = cache/"downloads"
    assert hashlib.sha256((downloads/archive["file"]).read_bytes()).hexdigest() == archive["digest"]
    assert not list(downloads.glob(jar["file"]+"*"))
    print("Verified archive download followed by rejection of local skeleton")
