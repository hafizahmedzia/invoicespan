"""Every relative link in the documents leads to a file and a heading that exist.

The documents that stay public, in Docs/ and at the root, must not lead into the internal folders
of Docs/ either. What goes to `production` has no Docs/ at all, so it must not lead there.
"""
from pathlib import Path
import re
import subprocess

LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
INTERNAL = ("Docs/briefs", "Docs/reports", "Docs/repo-map")
# What the production branch holds, without any AGENTS.md: Docs/roadmap/phase-03-release-tayyari.md.
RELEASED = ("Cargo.", "rust-toolchain.toml", "clippy.toml", "deny.toml", "versions.lock.json", "LICENSE", "README.md",
            "SECURITY.md", "CONTRIBUTING.md", "CHANGELOG.md", ".github/ISSUE_TEMPLATE", "core/", "cli/", "rules-pack/",
            "scripts/", "examples/", "vendor/")


def released(name):
    return name.startswith(RELEASED) and not name.endswith("AGENTS.md")


def headings(path):
    """The anchors that GitHub makes."""
    found, code = {}, False
    for line in path.read_text(encoding="utf-8").splitlines():
        code ^= line.startswith("```")
        if not code and (match := re.match(r"#{1,6} (.+)", line)):
            text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", match[1]).strip().lower()
            slug = re.sub(r"[^\w\- ]", "", text).replace(" ", "-")
            number = found.get(slug, 0)
            found[slug] = number + 1
            if number:
                found[f"{slug}-{number}"] = 1
    return found


def main():
    listed = subprocess.check_output(["git", "ls-files", "-co", "--exclude-standard", "*.md"], text=True)
    problems, links = [], 0
    for name in sorted(set(listed.splitlines())):
        path = Path(name)
        if not path.exists() or name.startswith("vendor/"):
            continue
        text = re.sub(r"(?ms)^```.*?^```", "", path.read_text(encoding="utf-8"))
        for link in LINK.findall(text):
            if re.match(r"[a-z]+:", link):
                continue
            links += 1
            file, _, anchor = link.partition("#")
            target = (path.parent / file).resolve() if file else path.resolve()
            inside = target.relative_to(Path.cwd()).as_posix() if target.is_relative_to(Path.cwd()) else ""
            if not inside or not target.exists():
                problems.append(f"{name}: {link} does not exist")
            elif anchor and target.suffix == ".md" and anchor not in headings(target):
                problems.append(f"{name}: {link} has no such heading")
            elif inside.startswith(INTERNAL) and name.startswith("Docs/") and not name.startswith(INTERNAL):
                problems.append(f"{name}: {link} leads into an internal folder")
            elif released(name) and not released(inside + "/" * target.is_dir()):
                problems.append(f"{name}: {link} is not in the production branch")
    if problems:
        raise SystemExit("\n".join(problems))
    print(f"{links} links checked")


if __name__ == "__main__":
    main()
