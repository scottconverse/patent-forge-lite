"""Check the explicit Windows payload allowlist, without building or executing it."""
import argparse
import re
import tempfile
import unittest
from pathlib import Path
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
FIGURES = tuple(f"manual-{i:02}.svg" for i in range(1, 7))
PAYLOAD_FILE_COUNT = 53
SOURCES = {
    r"..\..\target\release\{#AppExe}": r"{app}",
    "README.txt": r"{app}",
    r"..\..\LICENSE": r"{app}",
    r"..\..\LICENSE-PROMPTS": r"{app}",
    r"..\..\LEGAL_NOTICE.md": r"{app}",
    r"..\..\THIRD_PARTY_NOTICES.md": r"{app}",
    r"..\..\docs\USER-MANUAL.md": r"{app}\docs",
    r"..\..\docs\API.md": r"{app}\docs",
    **{rf"..\..\docs\figures\{figure}": r"{app}\docs\figures" for figure in FIGURES},
    r"..\..\prompts\*": r"{app}\prompts",
    r"..\..\assets\brand\patentforge.ico": r"{app}",
    r"..\..\assets\brand\app-256.png": r"{app}\assets",
    r"..\..\assets\fonts\Barlow-Regular.ttf": r"{app}\fonts",
    r"..\..\assets\fonts\Barlow-Bold.ttf": r"{app}\fonts",
    r"..\..\assets\fonts\OFL.txt": r"{app}\fonts",
}


def check_figure(body: str, name: str) -> None:
    # Local fragment references are needed for Mermaid markers; remote resources,
    # active elements and document processing instructions are not.
    def fail() -> None:
        raise ValueError(f"offline SVG must not load resources or run scripts: {name}")

    body = re.sub(r"\A<\?xml\s+[^?]*\?>", "", body, count=1)
    if "<?" in body or re.search(r"<!DOCTYPE|<!ENTITY|@import", body, re.I):
        fail()
    try:
        root = ElementTree.fromstring(body)
    except ElementTree.ParseError as error:
        raise ValueError(f"invalid SVG: {name}") from error
    if root.tag != "{http://www.w3.org/2000/svg}svg":
        raise ValueError(f"not an SVG document: {name}")
    for element in root.iter():
        if element.tag.rsplit("}", 1)[-1].lower() in {
            "script", "iframe", "frame", "object", "embed", "link", "base",
            "form", "audio", "video", "animate", "set", "animatecolor",
            "animatemotion", "animatetransform",
        }:
            fail()
        for key, value in element.attrib.items():
            attr = key.rsplit("}", 1)[-1].lower()
            if attr.startswith("on") or attr in {"base", "srcset", "stylehref", "ping", "poster"}:
                fail()
            if attr in {"href", "src"} and not re.fullmatch(r"#[\w:.-]+", value):
                fail()
    for value in re.findall(r"\burl\s*\(\s*([^)]*)\)", body, re.I):
        if not re.fullmatch(r"#[\w:.-]+", value.strip().strip("'\"")):
            fail()


def inventory(recipe: str) -> dict[str, Path]:
    section = recipe.split("[Files]\n", 1)[1].split("\n[", 1)[0]
    rows = []
    for line in map(str.strip, section.splitlines()):
        if not line or line.startswith(";"):
            continue
        row = re.fullmatch(r'Source: "([^"]+)"; DestDir: "([^"]+)"; Flags: ([a-z ]+)', line)
        if row is None:
            raise ValueError("unrecognized Windows payload row")
        rows.append(row.groups())
    if len(rows) != len(SOURCES) or {source: dest for source, dest, _ in rows} != SOURCES:
        raise ValueError("Windows source/destination allowlist changed; no recursive docs/evidence allowed")
    result = {}
    base = ROOT / "packaging/windows"
    for source, destination, flags in rows:
        dest = destination.replace("{app}", "").strip("\\").replace("\\", "/")
        if "*" in source:
            if source != r"..\..\prompts\*" or flags != "ignoreversion recursesubdirs":
                raise ValueError("only prompt templates may be recursive")
            for path in sorted((ROOT / "prompts").rglob("*")):
                if path.is_file():
                    result[f"prompts/{path.relative_to(ROOT / 'prompts').as_posix()}"] = path
            continue
        if flags != "ignoreversion":
            raise ValueError("unexpected package flags")
        path = (base / source.replace("{#AppExe}", "pfl-desktop.exe").replace("\\", "/")).resolve()
        name = f"{dest}/{path.name}".lstrip("/")
        if name in result:
            raise ValueError(f"duplicate destination {name}")
        if path.name != "pfl-desktop.exe" and not path.is_file():
            raise ValueError(f"missing package input {name}")
        result[name] = path
    if len(result) != PAYLOAD_FILE_COUNT:
        raise ValueError(f"expected {PAYLOAD_FILE_COUNT} files, found {len(result)}")
    for name in ("README.txt", "LICENSE", "LICENSE-PROMPTS", "LEGAL_NOTICE.md",
                 "THIRD_PARTY_NOTICES.md", "fonts/OFL.txt", "docs/API.md", "docs/USER-MANUAL.md"):
        if name not in result:
            raise ValueError(f"required user/legal file missing: {name}")
    for name, path in result.items():
        if path.suffix.lower() not in (".md", ".txt", ".svg"):
            continue
        body = path.read_text(encoding="utf-8-sig")
        if re.search(r"(?i)[a-z]:[\\/]+Users[\\/]", body):
            raise ValueError(f"private machine path in payload: {name}")
        if path.suffix.lower() == ".svg":
            check_figure(body, name)
            continue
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
        expected = inventory(self.recipe)
        self.assertIn("docs/API.md", expected)
        self.assertEqual(len(expected), 53)
        self.assertEqual(
            {name for name in expected if name.startswith("docs/figures/")},
            {f"docs/figures/{name}" for name in FIGURES},
        )
        manual = expected["docs/USER-MANUAL.md"].read_text(encoding="utf-8-sig")
        links = re.findall(r"\]\((figures/manual-[0-9]{2}\.svg)\)", manual)
        self.assertEqual(sorted(set(links)), [f"figures/{name}" for name in FIGURES])

    def test_recursive_evidence_is_refused(self):
        with self.assertRaises(ValueError):
            inventory(self.recipe.replace(r"..\..\docs\API.md", r"..\..\docs\*"))

    def test_missing_legal_notice_is_refused(self):
        with self.assertRaises(ValueError):
            inventory(self.recipe.replace('Source: "..\\..\\LEGAL_NOTICE.md"', '; Source: "..\\..\\LEGAL_NOTICE.md"'))

    def test_figure_allowlist_cannot_expand_or_move(self):
        for alternative in ("manual-00.svg", "manual-07.svg", "*.svg"):
            with self.subTest(alternative=alternative), self.assertRaisesRegex(ValueError, "allowlist"):
                inventory(self.recipe.replace("manual-01.svg", alternative))
        with self.assertRaisesRegex(ValueError, "allowlist"):
            inventory(self.recipe.replace(r"{app}\docs\figures", r"{app}\docs\evidence"))
        with self.assertRaisesRegex(ValueError, "allowlist"):
            inventory(self.recipe.replace("[Files]\n", '[Files]\n  Source: "private.txt"; DestDir: "{app}"; Flags: ignoreversion\n'))

    def test_figures_must_be_static_and_offline(self):
        def svg(content: str) -> str:
            return f'<svg xmlns="http://www.w3.org/2000/svg">{content}</svg>'

        check_figure(svg('<path marker-start="url(#arrow)"/>'), "figure.svg")
        for body in (
            svg("<script/>"),
            svg('<g onclick="test()"/>'),
            svg('<image href="https://example.test/image"/>'),
            svg('<style>text { fill: url(https://example.test/style); }</style>'),
            svg('<style>@import "style.css";</style>'),
            '<?xml-stylesheet href="style.css"?>' + svg(""),
        ):
            with self.subTest(body=body), self.assertRaisesRegex(ValueError, "offline SVG"):
                check_figure(body, "figure.svg")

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
            unexpected_figure = payload / "docs/figures/manual-07.svg"
            unexpected_figure.write_text("<svg/>", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "manual-07.svg"):
                check_payload(expected, payload)
            unexpected_figure.unlink()
            for name in ("docs/API.md", "docs/figures/manual-01.svg"):
                with self.subTest(name=name):
                    (payload / name).write_text("stale content", encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "packaged content differs"):
                        check_payload(expected, payload)
                    (payload / name).write_bytes(expected[name].read_bytes())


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
