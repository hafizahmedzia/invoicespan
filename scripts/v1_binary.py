"""Use a packed release binary the way a new user does, on any platform. Needs the network.

usage: v1_binary.py ARCHIVE
"""
import hashlib
import json
import os
import re
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "core/tests/fixtures"
GOLD = ROOT / "cli/tests/golden"
WINDOWS = os.name == "nt"
VERSION = json.loads((ROOT / "versions.lock.json").read_text())["workspace"]
PACKS = {"peppol@3.0.22", "peppol@3.1.0", "xrechnung@3.0.2", "en16931@1.3.16"}
GOOD = (FIXTURES / "example.xml").read_bytes()
IBAN, NAME = "XX00TESTIBAN77", "XX00TEST Hidden Name"
MESSAGE = re.compile(rb"<svrl:text>(?:<xsl:text>)?([^<{]{40,})")


def unpack(archive, folder):
    digest, name = archive.with_name(archive.name + ".sha256").read_text().split()
    assert name == archive.name and hashlib.sha256(archive.read_bytes()).hexdigest() == digest
    if archive.suffix == ".zip":
        zipfile.ZipFile(archive).extractall(folder)
    else:
        with tarfile.open(archive) as pack:
            pack.extractall(folder)  # packed by v1_package.py a moment ago
    top, = folder.iterdir()
    binary = "ispan.exe" if WINDOWS else "ispan"
    assert {p.name for p in top.iterdir()} == {binary, "LICENSE", "LICENSES.txt", "COPYRIGHT-RUST.html"}
    text = (top / "LICENSES.txt").read_text(encoding="utf-8")
    for words in ("OASIS", "UN/CEFACT", "W3C", "rustls", "EUPL"):
        assert words in text, words
    return top / binary


class Ispan:
    def __init__(self, binary, work):
        self.binary, self.work = binary, work
        self.env = dict(os.environ, ISPAN_RULES_DIR=str(work.parent / "cache"))
        self.env.pop("NO_COLOR", None)

    def __call__(self, *args, code=0, data=b"", online=False, **options):
        retry = [sys.executable, "-B", str(ROOT / "scripts/fetch_retry.py")] if online else []
        result = subprocess.run([*retry, self.binary, *args], cwd=self.work, env=self.env, input=data,
                                capture_output=True, timeout=900, **options)
        assert result.returncode == code, (args, result.returncode, result.stdout[-400:], result.stderr[-400:])
        return result

    def report(self, *args, **options):
        return json.loads(self("check", *args, "--format", "json", **options).stdout)


def rules(ispan):
    def states():
        listed = json.loads(ispan("rules", "list", "--format", "json").stdout)["profiles"]
        return {f"{p['id']}@{p['version']}": p["status"] for p in listed}

    before = states()
    assert PACKS <= before.keys() and all(before[p] != "READY" for p in PACKS), before
    assert ispan.report("-", "--profile", "peppol@3.0.22", data=GOOD, code=5)["run_error"]["code"] == "RULES_MISSING"
    ispan("rules", "fetch", "peppol@3.0.22", online=True)
    assert states()["peppol@3.0.22"] == "READY"
    ispan("rules", "update", online=True)
    assert all(states()[p] == "READY" for p in PACKS)

    def chosen():
        profile = ispan.report("-", "--profile", "peppol", data=GOOD)["profile"]
        return profile["version"], profile["selected_by"]

    ispan("rules", "use", "peppol@3.1.0")
    assert chosen() == ("3.1.0", "RULES_USE")
    ispan("rules", "use", "peppol@3.0.22")  # replaces the file that is there
    assert chosen() == ("3.0.22", "RULES_USE")
    ispan("rules", "use", "peppol")
    assert chosen()[1] == "DATE"


def no_rules_inside(ispan):
    """No message of a downloaded rule may be in the binary (ADR-003)."""
    inside, messages = ispan.binary.read_bytes(), set()
    for sheet in Path(ispan.env["ISPAN_RULES_DIR"]).rglob("*.xsl*"):
        messages |= {m.strip() for m in MESSAGE.findall(sheet.read_bytes())}
    assert len(messages) > 1000, len(messages)
    found = [m for m in messages if m in inside]
    assert not found, found[:3]
    return len(messages)


def reports(ispan):
    """The same reports as on every other platform, byte for byte."""
    xrechnung = (FIXTURES / "xrechnung.xml").read_bytes()
    wrong = xrechnung.replace(b"11.90</cbc:PayableAmount>", b"12.90</cbc:PayableAmount>")
    cii = (FIXTURES / "cii.xml").read_bytes()
    wrong_cii = cii.replace(b"11.90</ram:DuePayableAmount>", b"12.90</ram:DuePayableAmount>")
    for name, xml, profile, code in (("pass", GOOD, "peppol@3.0.22", 0),
                                     ("credit-note", (FIXTURES / "credit-note.xml").read_bytes(), "peppol@3.0.22", 0),
                                     ("xr-info", xrechnung, "xrechnung@3.0.2", 0),
                                     ("xr-fatal", wrong, "xrechnung@3.0.2", 1),
                                     ("en-fatal", wrong, "en16931@1.3.16", 1),
                                     ("cii-info", cii, "xrechnung@3.0.2", 0),
                                     ("cii-fatal", wrong_cii, "xrechnung@3.0.2", 1)):
        report = ispan.report("-", "--profile", profile, data=xml, code=code)
        assert report["tool"]["version"] == VERSION
        report["tool"]["version"] = "<version>"
        assert report == json.loads((GOLD / f"{name}.json").read_text(encoding="utf-8")), name
        if (GOLD / f"{name}.txt").exists():
            text = ispan("check", "-", "--profile", profile, data=xml, code=code).stdout
            assert text == (GOLD / f"{name}.txt").read_bytes(), name
    folder = ispan.report(str(ROOT / "examples/invoices"), "--profile", "peppol@3.0.22", code=1)["summary"]
    assert (folder["entries"], folder["pass"], folder["fail"]) == (24, 2, 22), folder
    both = ispan.report("-", "--profile", "peppol@3.0.22", "--compare", "3.1.0", data=GOOD)
    assert both["compare"]["summary"]["pass"] == 1


def private(ispan):
    """Names, numbers and file names stay out of the report; the disk is left as it was."""
    file = ispan.work / f"{NAME}.xml"
    lines = GOOD.replace(b"XX00TEST Party 1", NAME.encode())
    assert lines != GOOD
    file.write_bytes(lines.replace(b"12.00</cbc:PayableAmount>", b"13.00</cbc:PayableAmount>")
                     .replace(b"<cbc:ProfileID>", f"<cbc:ProfileID>{IBAN}".encode()))
    before = sorted(p for p in ispan.work.parent.rglob("*"))
    # A pipe is no place for values: --show-values is refused there.
    for extra, code in (([], 1), (["--format", "json"], 1), (["--show-values"], 2)):
        out = ispan("check", file.name, "--profile", "peppol@3.0.22", *extra, code=code)
        for secret in (NAME, IBAN):
            assert secret.encode() not in out.stdout + out.stderr, extra
        assert (b"BR-CO-16" in out.stdout) == (code == 1) and b"\x1b" not in out.stdout + out.stderr
    assert before == sorted(p for p in ispan.work.parent.rglob("*"))
    file.unlink()


def color(ispan):
    """Color on a terminal, none with --no-color. On Windows there is never any."""
    if WINDOWS:
        return "none on Windows"
    import pty

    def shown(*extra):
        main, side = pty.openpty()
        child = subprocess.Popen([ispan.binary, "check", str(ROOT / "examples/invoices/fail-BR-CO-16.xml"),
                                  "--profile", "peppol@3.0.22", *extra],
                                 env=dict(ispan.env, TERM="xterm"), stdin=subprocess.DEVNULL, stdout=side, stderr=side)
        os.close(side)
        data = b""
        while True:
            try:
                part = os.read(main, 4096)
            except OSError:  # Linux reports a closed terminal this way
                part = b""
            if not part:
                break
            data += part
        os.close(main)
        assert child.wait() == 1 and b"BR-CO-16" in data
        return b"\x1b[" in data

    assert shown() and not shown("--no-color")
    return "on a terminal only"


def main(archive):
    with tempfile.TemporaryDirectory() as temp:
        temp = Path(temp).resolve()
        for name in ("app", "run/work"):
            (temp / name).mkdir(parents=True)
        ispan = Ispan(unpack(Path(archive).resolve(), temp / "app"), temp / "run/work")
        assert ispan("--version").stdout.decode().split() == ["ispan", VERSION]
        rules(ispan)
        messages = no_rules_inside(ispan)
        reports(ispan)
        private(ispan)
        shown = color(ispan)
    print(f"{Path(archive).name}: fetch, update, use, 7 golden reports, 24 samples, compare and masking pass; "
          f"color: {shown}; none of {messages} rule messages is inside")


if __name__ == "__main__":
    main(sys.argv[1])
