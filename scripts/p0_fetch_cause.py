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
    for cause in ("hash", "source", "cache", "", "networking", "network (HTTP 503 from github.com)"):
        command = [sys.executable, "-c", "import sys; "
                   "print('cause: ' + sys.argv[1], file=sys.stderr); sys.exit(5)", cause]
        code, waits, log = wrapped(command)
        assert code == 5
        assert waits == ([30, 60] if cause.startswith("network ") else [])
        assert log.count(b"cause:") == 1 + len(waits)
    print("P0-03a: hash, offline network, redaction, cache and 6 retry controls passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as td:
        suite(Path(td))
