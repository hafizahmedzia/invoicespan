"""P0-03. Use OS terminals, pipes and regular files. No third-party Python packages."""
from contextlib import ExitStack
from itertools import product
from pathlib import Path
from tempfile import TemporaryDirectory, TemporaryFile
import errno
import hashlib
import json
import os
import pty
import re
import shutil
import subprocess
import sys
import threading
import tomllib
import tty

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/debug/ispan"
GOLD = ROOT / "cli/tests/golden"
VERSION = json.loads((ROOT / "versions.lock.json").read_text())["workspace"]
GOOD = (ROOT / "core/tests/fixtures/example.xml").read_bytes()
PRIVATE = "XX00TEST_PRIVATE.xml"
# Match actual words of a real BR-CO-16 finding, so omission of the masker is detectable.
PRIVATE_XML = (GOOD.replace(b"12.00</cbc:PayableAmount>", b"13.00</cbc:PayableAmount>")
               .replace(b"XX00TEST Party 1", b"Amount  due\nfor payment")
               .replace(b"XX00TEST Party 2", b"BT"))
BASE = ["check", PRIVATE, "--profile", "peppol@3.0.22", "--no-color"]
SHOW = ["--show-values"]
STREAMS = ("terminal", "pipe", "file")


def disk_policy():
    def read(path):
        return tomllib.loads((ROOT / path).read_text())

    lint = read("Cargo.toml")["workspace"]["lints"]["clippy"]
    assert lint["disallowed_methods"] == "deny"
    for package in ("core", "cli"):
        assert read(package + "/Cargo.toml")["lints"]["workspace"] is True
    required = {"std::fs::write", "std::fs::File::create", "std::fs::File::create_new",
                "std::fs::OpenOptions::open", "std::fs::copy", "std::env::temp_dir"}
    assert required.issubset(read("clippy.toml")["disallowed-methods"])


def snapshot(root):
    # Include directory times so even a short-lived temp file changes the snapshot.
    tree = {}
    for path in [root, *root.rglob("*")]:
        stat = path.stat()
        digest = None
        if path.is_file():
            with path.open("rb") as data:
                digest = hashlib.file_digest(data, "sha256").digest()
        tree[path.relative_to(root)] = (stat.st_ino, stat.st_mtime_ns, stat.st_size, digest)
    return tree


class Stream:
    def __init__(self, stack, kind):
        self.kind = kind
        if kind == "pipe":
            self.target = subprocess.PIPE
        elif kind == "file":
            self.target = stack.enter_context(TemporaryFile())
        else:
            master, self.target = pty.openpty()
            stack.callback(os.close, master)
            stack.callback(self.close_slave)
            tty.setraw(self.target)
            assert os.isatty(self.target)
            self.master = master
            self.data = bytearray()
            self.failure = None

    def close_slave(self):
        if self.target is not None:
            os.close(self.target)
            self.target = None

    def start(self, stack):
        if self.kind == "terminal":
            # Drain concurrently to avoid filling a PTY with a long JSON report.
            self.thread = threading.Thread(target=self.drain, daemon=True)
            self.thread.start()
            stack.callback(self.thread.join, 3)

    def drain(self):
        try:
            while chunk := os.read(self.master, 65536):
                self.data.extend(chunk)
        except OSError as exc:
            if exc.errno != errno.EIO:  # Linux marks the end of a PTY with EIO.
                self.failure = exc

    def read(self, result):
        if self.kind == "pipe":
            return result
        if self.kind == "file":
            self.target.seek(0)
            return self.target.read()
        assert not self.thread.is_alive() and self.failure is None
        return bytes(self.data)


class Sandbox:
    def __init__(self, root):
        self.root = root
        self.work = root / "work"
        self.work.mkdir()
        self.cache = root / "cache"
        shutil.copytree(Path(os.environ["ISPAN_RULES_DIR"]) / "rules", self.cache / "rules")
        for d in ["home", "tmp", "xdg"]:
            (root / d).mkdir()
        self.env = dict(os.environ, HOME=str(root / "home"), XDG_CACHE_HOME=str(root / "xdg"),
                        ISPAN_RULES_DIR=str(self.cache), NO_COLOR="1", RUST_BACKTRACE="full")
        for name in ["TEMP", "TMP", "TMPDIR"]:
            self.env[name] = str(root / "tmp")
        self.scans = 0

    def invoke(self, args, code, out="pipe", err="pipe", ci=None, binary=BIN, data=b"", no_pack=False):
        env = self.env.copy()
        if ci is None:
            env.pop("CI", None)
        else:
            env["CI"] = ci
        if no_pack:
            env["ISPAN_RULES_DIR"] = str(self.root / "absent")
        before = snapshot(self.root)
        with ExitStack() as streams, ExitStack() as readers:
            stdout, stderr = Stream(streams, out), Stream(streams, err)
            with subprocess.Popen([binary, *args], cwd=self.work, env=env, stdin=subprocess.PIPE,
                                  stdout=stdout.target, stderr=stderr.target) as proc:
                for stream in (stdout, stderr):
                    stream.start(readers)
                    if stream.kind == "terminal":
                        stream.close_slave()
                try:
                    values = proc.communicate(data, timeout=60)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()
                    raise
            readers.close()
            result = stdout.read(values[0]), stderr.read(values[1])
        assert proc.returncode == code, (out, err, ci, code, proc.returncode)
        assert snapshot(self.root) == before, "unexpected disk change during check"
        self.scans += 1
        return result


def golden(raw, name):
    obj = json.loads(raw)
    assert obj["tool"]["version"] == VERSION
    obj["tool"]["version"] = "<version>"
    assert obj == json.loads((GOLD / (name + ".json")).read_text()), name
    return obj


def matrix(box):
    (box.work / PRIVATE).write_bytes(GOOD)
    for out, err, ci in product(STREAMS, STREAMS, (None, "true")):
        allowed = out == err == "terminal" and ci is None
        code = 0 if allowed else 2
        for fmt in ("json", "text"):
            stdout, stderr = box.invoke(BASE + SHOW + ["--format", fmt], code, out, err, ci)
            if not allowed:
                assert PRIVATE.encode() not in stdout + stderr
                if fmt == "json":
                    assert not stderr
                    golden(stdout, "r4")
                else:
                    assert not stdout and b"SHOW_VALUES_NOT_ALLOWED" in stderr
            else:
                assert not stderr
                if fmt == "json":
                    r = json.loads(stdout)
                    assert r["masked"] is False and r["documents"][0]["path"] == PRIVATE
                else:
                    assert b"values shown" in stdout and PRIVATE.encode() in stdout
        print(out, err, "unset" if ci is None else "set", "text+json", code, flush=True)
    for ci in ("", "false", "0"):
        raw, err = box.invoke(BASE + SHOW + ["--format", "json"], 2, "terminal", "terminal", ci)
        assert not err
        golden(raw, "r4")


def precedence(box):
    # Failures before document processing stay masked, even with two terminals.
    for args, terminal, code, wanted in [
        ([PRIVATE], False, 2, "BAD_ARGUMENT"),
        ([PRIVATE, "--profile", "xyz"], False, 2, "BAD_ARGUMENT"),
        ([PRIVATE, "--profile", "zugferd"], False, 4, "NOT_SUPPORTED"),
        (["-", "-", "--profile", "peppol@3.0.22"], False, 2, "SHOW_VALUES_NOT_ALLOWED"),
        ([PRIVATE, "--profile", "peppol@3.0.22"], False, 2, "SHOW_VALUES_NOT_ALLOWED"),
        (["-", "-", "--profile", "peppol@3.0.22"], True, 2, "BAD_ARGUMENT"),
        ([PRIVATE, "--profile", "peppol@3.0.22"], True, 5, "RULES_MISSING"),
    ]:
        stream = "terminal" if terminal else "pipe"
        raw, err = box.invoke(["check", *args, *SHOW, "--format", "json"], code,
                              stream, stream, no_pack=True)
        r = json.loads(raw)
        assert not err and r["masked"] is True and r["documents"] == []
        assert r["run_error"]["code"] == wanted and r["summary"]["exit_code"] == code
        assert PRIVATE.encode() not in raw
    raw, err = box.invoke(BASE + SHOW + ["--bad-option"], 2)
    assert not raw and err and b"SHOW_VALUES_NOT_ALLOWED" not in err and PRIVATE.encode() not in err


def values(box):
    (box.work / PRIVATE).write_bytes(PRIVATE_XML)
    for show in (False, True):
        args = BASE + (SHOW if show else [])
        for fmt in ("json", "text"):
            raw, err = box.invoke(args + ["--format", fmt], 1, "terminal", "terminal")
            assert not err and (PRIVATE.encode() in raw) == show
            if fmt == "json":
                obj = golden(raw, "values-shown" if show else "values-masked")
                message = obj["documents"][0]["findings"][0]["message"].encode()
            else:
                assert (b"values shown" in raw) == show
                assert b"Amount due (BT-115) does not match the totals" in raw
                assert b"Amount due for payment" not in raw and b"***" not in raw
                continue
            assert (b"Amount due for payment" in message) == show
            assert (b"(BT-115)" in message) == show
            assert (b"***" in message) != show
    for token, visible, hidden in [(b"B", b"BT-115", b"B"), (b"BT", b"(***-115)", b"(BT-115)"),
                                    (b"Invoice total", b"*** amount with VAT", b"Invoice total")]:
        # Short values embedded in a word stay intact. Whole tokens are hidden.
        xml = PRIVATE_XML.replace(b">BT<", b">" + token + b"<")
        raw, err = box.invoke(["check", "-", "--profile", "peppol@3.0.22", "--format", "json"], 1, data=xml)
        doc = json.loads(raw)["documents"][0]
        message = doc["findings"][0]["message"].encode()
        assert not err and doc["path"] == "<stdin>" and visible in message
        if token != b"B":
            assert hidden not in message
    # A single character bounded by punctuation must be masked as well.
    xml = PRIVATE_XML.replace(b">BT<", b">=<")
    raw, err = box.invoke(["check", "-", "--profile", "peppol@3.0.22", "--format", "json"], 1, data=xml)
    assert not err and b" = " not in raw and b") *** Invoice" in raw
    # Also test text masking on an unexplained warning, which renders engine text.
    warning = GOOD.replace(b"<cbc:CustomizationID>", b"<cbc:UBLVersionID>2.0</cbc:UBLVersionID><cbc:CustomizationID>")
    warning = warning.replace(b"XX00TEST Party 1", b"UBL  invoice").replace(b"XX00TEST Party 2", b"A")
    for show in (False, True):
        args = ["check", "-", "--profile", "peppol@3.0.22"] + (SHOW if show else [])
        raw, err = box.invoke(args, 0, "terminal", "terminal", data=warning)
        assert not err and b"(no explanation yet)" in raw
        assert (b"A UBL invoice" in raw) == show
        assert (b"*** ***" in raw) != show


def v1_paths(box):
    """Credit note, XRechnung and its extension, CII, and both sides of --compare."""
    credit, german, cii = ((ROOT / f"core/tests/fixtures/{name}.xml").read_bytes()
                           for name in ("credit-note", "xrechnung", "cii"))
    standard = b"kosit:xrechnung_3.0"
    extension = german.replace(standard, standard + b"#conformant#urn:xeinkauf.de:kosit:extension:xrechnung_3.0")
    contact = [b"+49 000 0000000", b"billing@example.invalid", b"Example City", b"Example Billing"]
    peppol, xrechnung = ["--profile", "peppol@3.0.22"], ["--profile", "xrechnung@3.0.2"]
    for xml, args, sides in [
        (credit, peppol, 1), (german, xrechnung, 1), (extension, xrechnung, 1),
        (cii, xrechnung, 1), (cii, ["--profile", "en16931@1.3.16"], 1),
        (GOOD, peppol + ["--compare", "3.1.0"], 2), (credit, peppol + ["--compare", "3.1.0"], 2),
    ]:
        # The seller is called what the message of the wrong total says.
        seller = b"Example GmbH" if xml in (german, extension, cii) else b"XX00TEST Party 1"
        due = b"1.90</cbc:PayableAmount>" if xml in (german, extension) else b"2.00</cbc:PayableAmount>"
        due = b"1.90</ram:DuePayableAmount>" if xml == cii else due
        assert xml.count(seller) == xml.count(due) == 1
        private = xml.replace(seller, b"Amount  due\nfor payment").replace(due, b"7.77" + due[4:])
        (box.work / PRIVATE).write_bytes(private)
        for fmt in ("json", "text"):
            # The support report is safe without the masker: it never holds a message.
            raw, err = box.invoke(["check", PRIVATE, *args, "--support-report", "--format", fmt], 1, "terminal", "terminal")
            assert not err and not any(s in raw for s in [b"XX00TEST", b"***", b"for payment", b"7.77", *contact])
            assert b"BR-CO-16" in raw and re.search(rb"/cac:LegalMonetaryTotal\[1\]|HeaderMonetarySummation\[1\]", raw)
        for show, fmt in product((False, True), ("json", "text")):
            flags = ["--no-color", "--format", fmt] + (SHOW if show else [])
            raw, err = box.invoke(["check", PRIVATE, *args, *flags], 1, "terminal", "terminal")
            assert not err and (PRIVATE.encode() in raw) == show
            assert show or not any(secret in raw for secret in [b"XX00TEST", *contact])
            if fmt == "text":
                assert (b"values shown" in raw) == show
                continue
            report = json.loads(raw)
            doc, = report["documents"]
            found = [f["message"] for side in (doc, doc["compare"])[:sides] for f in side["findings"]
                     if "Amount due for payment" in f["message"] or "***" in f["message"]]
            assert len(found) >= sides and report["masked"] is not show, args
            assert all(("Amount due for payment" in m) == show and ("***" in m) != show for m in found)
    raw, err = box.invoke(["check", PRIVATE, *peppol, "--support-report", *SHOW], 2, "terminal", "terminal")
    assert not raw and err and PRIVATE.encode() not in err
    # A document of another profile: the reason names the field, not what is in it.
    (box.work / PRIVATE).write_bytes(german.replace(standard, b"XX00TEST_PRIVATE_ID"))
    for fmt in ("json", "text"):
        raw, err = box.invoke(["check", PRIVATE, *xrechnung, "--format", fmt], 1)
        assert not err and b"PROFILE_MISMATCH" in raw and b"XX00TEST" not in raw
    (box.work / PRIVATE).unlink()


def sensitive_paths(box):
    path = box.work / PRIVATE
    path.unlink()
    for data, code, expected in [(None, 2, "READ_FAILED"), (b"<", 2, "NOT_XML"),
                                  (b" " * (20*1024*1024+1), 2, "TOO_LARGE"),
                                  (GOOD, 0, None),
                                  (GOOD.replace(b"2026-12-15", b"XX00TEST_BAD_DATE"), 1, None)]:
        if data is not None:
            path.write_bytes(data)
        for fmt in ("text", "json"):
            raw, err = box.invoke(BASE + ["--format", fmt], code)
            assert not err and b"XX00TEST" not in raw
            if fmt == "text":
                assert b"#1" in raw
            else:
                r = json.loads(raw)
                doc = r["documents"][0]
                assert r["masked"] is True and doc["path"] is None and doc["input"] == 1
                assert (doc["error"] or {}).get("code") == expected
                if code == 1:
                    assert any(f["source"] == "SCHEMA" for f in doc["findings"])
    raw, err = box.invoke(["check", ".", "--profile", "peppol@3.0.22", "--format", "json"], 1)
    assert not err and b"XX00TEST" not in raw and json.loads(raw)["documents"][0]["path"] is None


def colors(box):
    args = ["check", "-", "--profile", "peppol@3.0.22"]
    warning = GOOD.replace(b"<cbc:CustomizationID>", b"<cbc:UBLVersionID>2.0</cbc:UBLVersionID><cbc:CustomizationID>")
    plain, err = box.invoke(args, 0, "terminal", "terminal", data=warning)
    assert not err and b"\x1b[" not in plain and b"  WARN  " in plain
    saved = box.env.pop("NO_COLOR")
    try:
        for stream, flags in [("pipe", []), ("terminal", ["--no-color"])]:
            raw, err = box.invoke(args + flags, 0, stream, "terminal", data=warning)
            assert not err and raw == plain
        for data, code, labels in [
            (warning, 0, [b"32mPASS", b"33mWARN"]),
            (PRIVATE_XML, 1, [b"31mFAIL", b"31mFATAL"]),
            (b"<", 2, [b"35mINPUT_ERROR"]),
            (GOOD.replace(b"10.00", b"XX00TESTBAD"), 3, [b"35mINCOMPLETE"]),
            (b"<Other/>", 4, [b"35mUNSUPPORTED"]),
        ]:
            raw, err = box.invoke(args, code, "terminal", "terminal", data=data)
            assert not err and b"XX00TEST" not in raw
            assert all(b"\x1b[" + label + b"\x1b[0m" in raw for label in labels)
    finally:
        box.env["NO_COLOR"] = saved


def panic(box, executable):
    (box.work / "XX00TEST_PANIC_PRIVATE.xml").write_bytes(PRIVATE_XML)
    for mode in ("text", "json"):
        raw, err = box.invoke([mode], 3, binary=executable)
        assert raw == b""
        assert err == f"internal error in ispan {VERSION}; please report\n".encode()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    disk_policy()
    with TemporaryDirectory() as directory:
        sandbox = Sandbox(Path(directory))
        # Two negative controls, kept separate from all CLI observations.
        for target in (sandbox.root / "tmp", sandbox.cache):
            before = snapshot(sandbox.root)
            marker = target / "test-disk-guard"
            marker.write_bytes(b"synthetic marker")
            assert snapshot(sandbox.root) != before
            marker.unlink()
        matrix(sandbox)
        precedence(sandbox)
        values(sandbox)
        sensitive_paths(sandbox)
        panic(sandbox, Path(sys.argv[1]).resolve())
        colors(sandbox)
        v1_paths(sandbox)
        assert sandbox.scans == 123
        print("Privacy checks and disk comparisons passed:", sandbox.scans)
