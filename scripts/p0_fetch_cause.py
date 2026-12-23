"""Exercise the real CLI outside the network, and verify the retry policy."""
import contextlib
import io
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from unittest.mock import patch

from fetch_retry import fetch


def wrapped(command):
    log = io.TextIOWrapper(io.BytesIO())
    sleeps = []
    with contextlib.redirect_stderr(log):
        code = fetch(command, sleeps.append)
    return code, sleeps, log.buffer.getvalue()


def suite(root):
    cli = ["target/debug/ispan", "rules", "fetch", "peppol@3.0.22"]
    cache = root / "XX00TEST-cache"
    source = root / "XX00TEST-source"
    source.mkdir()
    with patch.dict(os.environ, ISPAN_RULES_DIR=str(cache)):
        (source / "peppol-bis-invoice-3-3.0.22.tar.gz").write_bytes(b"XX00TEST")
        code, waits, log = wrapped([*cli, "--from-dir", source])
        assert code == 5 and not waits and log.count(b"cause:") == 1
        assert log.endswith(b"cause: hash\n") and b"FETCH_FAILED" in log
        assert b"XX00TEST" not in log and b"/" not in log
        result = subprocess.run(cli, capture_output=True, timeout=150)
        assert result.returncode == 5 and not result.stdout
        assert re.fullmatch(rb"cause: network( \(github\.com\))?", result.stderr.splitlines()[-1])
        assert b"XX00TEST" not in result.stderr and b"/" not in result.stderr
    with patch.dict(os.environ, ISPAN_RULES_DIR=str(source / "peppol-bis-invoice-3-3.0.22.tar.gz")):
        code, waits, log = wrapped(cli)
        assert code == 5 and not waits and log.endswith(b"cause: cache\n")
        assert b"XX00TEST" not in log and b"/" not in log
    busy = "network (HTTP 429 from repo1.maven.org)"
    controls = [(["hash"], 0), (["source"], 0), (["cache"], 0), ([""], 0), (["networking"], 0), ([], 0),
                ([busy], 2), ([busy, busy], 2), ([busy, "hash"], 0)]
    for causes, retries in controls:
        command = [sys.executable, "-c", "import sys; "
                   "[print('cause: ' + cause, file=sys.stderr) for cause in sys.argv[1:]]; sys.exit(5)", *causes]
        code, waits, log = wrapped(command)
        assert code == 5
        assert waits == [30, 60][:retries], (causes, waits)
        assert log.count(b"cause:") == len(causes) * (1 + retries)
    print(f"P0-03a: hash, offline network, redaction, cache and {len(controls)} retry controls passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as td:
        suite(Path(td))
