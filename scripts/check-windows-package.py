"""Check the explicit Windows payload allowlist, without building or executing it."""
import argparse
import re
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCES = {
    r"..\..\target\release\{#AppExe}",
    "README.txt",
    r"..\..\LICENSE",
    r"..\..\LICENSE-PROMPTS",
    r"..\..\LEGAL_NOTICE.md",
    r"..\..\THIRD_PARTY_NOTICES.md",
    r"..\..\docs\USER-MANUAL.md",
    r"..\..\docs\API.md",
    r"..\..\prompts\*",
    r"..\..\assets\brand\patentforge.ico",
    r"..\..\assets\brand\app-256.png",
    r"..\..\assets\fonts\Barlow-Regular.ttf",
    r"..\..\assets\fonts\Barlow-Bold.ttf",
    r"..\..\assets\fonts\OFL.txt",
}


def inventory(recipe: str) -> dict[str, Path]:
    section = recipe.split("[Files]\n", 1)[1].split("\n[", 1)[0]
    rows = re.findall(r'^Source: "([^"]+)"; DestDir: "([^"]+)";(.*)$', section, re.M)
    if len(rows) != len(SOURCES) or {r[0] for r in rows} != SOURCES:
        raise ValueError("Windows source allowlist changed; no recursive docs/evidence allowed")
    result = {}
    base = ROOT / "packaging/windows"
    for source, destination, flags in rows:
        if not destination.startswith("{app}"):
            raise ValueError("payload must stay inside the app directory")
        dest = destination.replace("{app}", "").strip("\\").replace("\\", "/")
        if "*" in source:
            if source != r"..\..\prompts\*" or "recursesubdirs" not in flags:
                raise ValueError("only prompt templates may be recursive")
            for path in sorted((ROOT / "prompts").rglob("*")):
                if path.is_file():
                    result[f"prompts/{path.relative_to(ROOT / 'prompts').as_posix()}"] = path
            continue
        if "recursesubdirs" in flags:
            raise ValueError("unexpected recursive payload")
        path = (base / source.replace("{#AppExe}", "pfl-desktop.exe").replace("\\", "/")).resolve()
        name = f"{dest}/{path.name}".lstrip("/")
        if name in result:
            raise ValueError(f"duplicate destination {name}")
        if path.name != "pfl-desktop.exe" and not path.is_file():
            raise ValueError(f"missing package input {name}")
        result[name] = path
    for name in ("README.txt", "LICENSE", "LICENSE-PROMPTS", "LEGAL_NOTICE.md",
                 "THIRD_PARTY_NOTICES.md", "fonts/OFL.txt", "docs/API.md", "docs/USER-MANUAL.md"):
        if name not in result:
            raise ValueError(f"required user/legal file missing: {name}")
    for name, path in result.items():
        if path.suffix.lower() not in (".md", ".txt"):
            continue
        body = path.read_text(encoding="utf-8-sig")
        if re.search(r"(?i)[a-z]:[\\/]+Users[\\/]", body):
            raise ValueError(f"private machine path in payload: {name}")
        for link in re.findall(r"\]\(([^)]+)\)", body):
            if ":" in link or link.startswith("#"):
                continue
            target = (path.parent / link.split("#", 1)[0]).resolve()
            if target not in result.values():
                raise ValueError(f"unshipped relative link in {name}: {link}")
    return result


def check_payload(expected: dict[str, Path], payload: Path) -> None:
    actual = {p.relative_to(payload).as_posix() for p in payload.rglob("*") if p.is_file()}
    if actual != set(expected):
        raise ValueError(f"payload differs: missing={sorted(set(expected)-actual)}, extra={sorted(actual-set(expected))}")
    # App signature/hash are separately checked against the known intake. Every other
    # payload byte must equal its reviewed source, not merely have an allowed filename.
    for name, source in expected.items():
        if name != "pfl-desktop.exe" and (payload / name).read_bytes() != source.read_bytes():
            raise ValueError(f"packaged content differs from source: {name}")


class PolicyTests(unittest.TestCase):
    def setUp(self):
        self.recipe = (ROOT / "packaging/windows/patent-forge-lite.iss").read_text(encoding="utf-8")

    def test_source_and_required_links(self):
        self.assertIn("docs/API.md", inventory(self.recipe))

    def test_recursive_evidence_is_refused(self):
        with self.assertRaises(ValueError):
            inventory(self.recipe.replace(r"..\..\docs\API.md", r"..\..\docs\*"))

    def test_missing_legal_notice_is_refused(self):
        with self.assertRaises(ValueError):
            inventory(self.recipe.replace('Source: "..\\..\\LEGAL_NOTICE.md"', '; Source: "..\\..\\LEGAL_NOTICE.md"'))

    def test_extracted_allowlist_and_negative_content(self):
        expected = inventory(self.recipe)
        with tempfile.TemporaryDirectory(prefix="pfl-payload-policy-") as directory:
            payload = Path(directory)
            for name, source in expected.items():
                target = payload / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(b"synthetic executable" if name == "pfl-desktop.exe" else source.read_bytes())
            check_payload(expected, payload)
            forbidden = payload / "docs/evidence/private.txt"
            forbidden.parent.mkdir(parents=True)
            forbidden.write_text("synthetic private evidence")
            with self.assertRaises(ValueError):
                check_payload(expected, payload)
            forbidden.unlink()
            (payload / "docs/API.md").write_text("stale content")
            with self.assertRaises(ValueError):
                check_payload(expected, payload)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--payload", type=Path, help="already extracted {app} directory; never executes it")
    args = parser.parse_args()
    if args.self_test:
        unittest.main(argv=[__file__], exit=True)
    expected = inventory((ROOT / "packaging/windows/patent-forge-lite.iss").read_text(encoding="utf-8"))
    if args.payload:
        check_payload(expected, args.payload.resolve())
    print(f"PASS: explicit payload allowlist ({len(expected)} files), required notices and user-doc links")
