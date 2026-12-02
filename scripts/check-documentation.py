#!/usr/bin/env python3
"""Offline doc/link/version regressions. Does not build, browse, render or approve artifacts."""
import argparse
import html
from html.parser import HTMLParser
import math
from pathlib import Path
import re
import tomllib
from urllib.parse import unquote, urlsplit
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
DOCS = (
    "README.md", "docs/index.html", "docs/USER-MANUAL.md", "docs/ARCHITECTURE.md",
    "docs/API.md", "docs/API-CONTRACTS.md", "docs/PROVIDERS.md", "docs/workflow.md",
    "docs/native-ui.md", "docs/REGENERATION.md", "docs/PLATFORM-RUNBOOK.md",
    "docs/STATUS.md", "docs/PACKAGING.md", "docs/RELEASE-MANIFEST.md", "docs/ACCEPTANCE.md",
    "docs/BUILD-EVIDENCE.md", "docs/INTERACTIVE-CHECKLIST.md",
    "docs/FIRST-SLICE-ACCEPTANCE.md", "docs/storage-and-migration.md", "docs/RELEASE-NOTES.md",
    "packaging/windows/README.txt", "docs/evidence/install/2026-11-29-windows-host/summary.md",
)
DIAGRAMS = {"README.md": 1, "docs/ARCHITECTURE.md": 2,
            "docs/USER-MANUAL.md": 6, "docs/index.html": 4}
FIGURES = tuple(f"docs/figures/manual-{i:02}.svg" for i in range(1, 7))
RELEASE_BASE = "https://github.com/scottconverse/patent-forge-lite/releases/"
WINDOWS_URL = RELEASE_BASE + "download/v0.2.2/patent-forge-lite-0.2.2-x64.exe"
MACOS_URL = RELEASE_BASE + "download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip"
LINUX_URL = RELEASE_BASE + "download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz"
CURRENT_URLS = (WINDOWS_URL, MACOS_URL, LINUX_URL)
REPO_URL = "/scottconverse/patent-forge-lite/"


def require(condition, message):
    if not condition:
        raise ValueError(message)


class Tree:
    def __init__(self, root, overrides=None):
        self.root, self.overrides = root, overrides or {}

    def exists(self, path):
        return self.overrides[path] is not None if path in self.overrides else (self.root / path).exists()

    def read(self, path):
        require(self.exists(path), f"missing source: {path}")
        return self.overrides[path] if path in self.overrides else (self.root / path).read_text(encoding="utf-8-sig")


def unfenced(text):
    lines, fence = [], None
    for line in text.splitlines():
        marker = re.match(r"^\s*(`{3,}|~{3,})", line)
        if marker:
            token = marker[1]
            if fence is None:
                fence = token
            elif token[0] == fence[0] and len(token) >= len(fence):
                fence = None
            continue
        if fence is None:
            lines.append(line)
    return "\n".join(lines)


class Links(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.targets, self.ids = [], set()

    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if value and key in ("href", "src"):
                self.targets.append(value)
            if value and (key == "id" or (tag == "a" and key == "name")):
                self.ids.add(value)


def anchors(body, is_html=False):
    parser = Links()
    parser.feed(body if is_html else unfenced(body))
    result, used = parser.ids, {}
    if not is_html:
        for heading in re.findall(r"^ {0,3}#{1,6}\s+(.+?)\s*#*\s*$", unfenced(body), re.M):
            heading = html.unescape(re.sub(r"<[^>]*>", "", heading)).lower()
            slug = re.sub(r"[^\w -]", "", heading).replace(" ", "-")
            count = used.get(slug, 0)
            used[slug] = count + 1
            result.add(f"{slug}-{count}" if count else slug)
    return result


def targets(body, is_html=False):
    parser = Links()
    clean = body if is_html else unfenced(body)
    parser.feed(clean)
    result = list(parser.targets)
    if not is_html:
        result += re.findall(r"!?\[[^\]\n]*\]\(\s*<?([^\s)>]+)>?(?:\s+['\"][^'\"]*['\"])?\s*\)", clean)
    else:
        # Local CSS fonts matter to the deployed page too.
        result += re.findall(r"url\(['\"]?([^)'\"\s]+)", clean)
    return result


def mermaid(body, is_html=False):
    if is_html:
        return re.findall(r'<pre\b[^>]*class=["\'][^"\']*\bmermaid\b[^"\']*["\'][^>]*>(.*?)</pre>', body, re.S)
    return re.findall(r"^```mermaid\s*\n(.*?)^```\s*$", body, re.M | re.S)


def verify(root=ROOT, overrides=None):
    tree = Tree(root, overrides)
    workspace = tomllib.loads(tree.read("Cargo.toml"))["workspace"]
    version = workspace["package"]["version"]
    notes = f"docs/RELEASE-NOTES-{version}.md"
    bodies = {path: tree.read(path) for path in (*DOCS, notes)}
    checks = {"documents": len(bodies), "local_links": 0, "external_links": 0, "figures": 0}
    for path, body in bodies.items():
        for target in targets(body, path.endswith(".html")):
            url = urlsplit(html.unescape(target))
            if url.scheme or url.netloc:
                if url.netloc == "github.com" and url.path.startswith(REPO_URL + "blob/main/"):
                    destination = url.path.removeprefix(REPO_URL + "blob/main/")
                elif url.netloc == "raw.githubusercontent.com" and url.path.startswith(REPO_URL + "main/"):
                    destination = url.path.removeprefix(REPO_URL + "main/")
                else:
                    checks["external_links"] += 1
                    continue
            else:
                destination = str(Path(path).parent / unquote(url.path)) if url.path else path
            resolved = (root / destination).resolve()
            require(resolved.is_relative_to(root), f"link escapes repository: {path} -> {target}")
            destination = resolved.relative_to(root).as_posix()
            require(tree.exists(destination), f"broken local link: {path} -> {target}")
            if url.fragment:
                require(unquote(url.fragment) in anchors(tree.read(destination), destination.endswith(".html")),
                        f"broken fragment: {path} -> {target}")
            checks["local_links"] += 1

    members = workspace["members"]
    packages = tomllib.loads(tree.read("Cargo.lock"))["package"]
    for member in members:
        package = tomllib.loads(tree.read(f"{member}/Cargo.toml"))["package"]
        require(package.get("version") == {"workspace": True}, f"crate must inherit product version: {member}")
        require([p["version"] for p in packages if p["name"] == package["name"]] == [version],
                f"Cargo.lock product version differs: {member}")
    inno = tree.read("packaging/windows/patent-forge-lite.iss")
    require(f'#define AppVersion "{version}"' in inno, "installer version differs from Cargo")
    require(f"Version {version}" in bodies["README.md"], "README product version differs")
    require(version in bodies["docs/USER-MANUAL.md"][:1500], "manual product version differs")
    require(bodies[notes].startswith(f"# PatentForge Lite {version}"),
            "versioned source notes differ from Cargo")
    require("${PFL_VERSION:-" not in tree.read("packaging/macos/bundle.sh"), "retired macOS version default")
    checks["product_versions"] = len(members) * 2 + 5

    download_surfaces = ("README.md", "docs/USER-MANUAL.md", "docs/index.html",
                         "docs/PLATFORM-RUNBOOK.md", "docs/RELEASE-MANIFEST.md")
    for path in download_surfaces:
        body = bodies[path]
        links = set(targets(body, path.endswith(".html")))
        for url in (*CURRENT_URLS, *(url + ".sha256" for url in CURRENT_URLS)):
            require(url in links, f"exact versioned public download missing: {path}: {url}")
        require(RELEASE_BASE + "tag/v0.2.2" in links, f"public three-platform release link missing: {path}")
        require("immutable" in body.lower() and "tagged" in body.lower(),
                f"tagged/bundled docs must remain immutable: {path}")
        require(not any(url.startswith(RELEASE_BASE + "latest") for url in links),
                f"ambiguous latest link instead of exact version: {path}")
        require(not any(
            url.startswith(RELEASE_BASE + "download/v0.2.2/")
            and re.search(r"(?:macos|linux)", url)
            and url not in (*CURRENT_URLS, *(item + ".sha256" for item in CURRENT_URLS))
            for url in links
        ), f"unverified Mac/Linux archive filename: {path}")
        clean = re.sub(r"\s+", " ", re.sub(r"[*_`]", "", re.sub(r"<[^>]*>", "", body))).lower()
        for phrase in ("glibc 2.39", "ubuntu 24.04", "ad-hoc", "not developer id signed or notarized",
                       "gatekeeper", "13.0", "metadata", "not validated runtime support",
                       "identical elf", "no fresh clean-desktop test"):
            require(phrase in clean, f"platform proof/trust limit missing: {path}: {phrase}")
        require(all(claim not in clean for claim in (
            "fresh clean-desktop test passed", "gatekeeper acceptance passed", "apple trusted",
        )), f"untested native acceptance or publisher trust claimed: {path}")
    for path in ("README.md", "docs/USER-MANUAL.md", "docs/index.html", "docs/PLATFORM-RUNBOOK.md"):
        body = bodies[path]
        require("patent-forge-lite-0.2.2-linux-x64/pfl-desktop" in body or
                re.search(r"(?m)^cd patent-forge-lite-0\.2\.2-linux-x64\s*\n\./pfl-desktop\b", body),
                f"stable Linux extraction directory differs: {path}")

    release_surfaces = tuple(dict.fromkeys((*download_surfaces, "docs/STATUS.md", "docs/RELEASE-MANIFEST.md",
                        "docs/PACKAGING.md", "docs/ACCEPTANCE.md", "docs/API.md",
                        "docs/API-CONTRACTS.md", "docs/ARCHITECTURE.md", "docs/PLATFORM-RUNBOOK.md",
                        "docs/PROVIDERS.md", "docs/workflow.md", "docs/native-ui.md", "docs/REGENERATION.md",
                        "docs/INTERACTIVE-CHECKLIST.md", "docs/FIRST-SLICE-ACCEPTANCE.md", notes)))
    for path in release_surfaces:
        clean = re.sub(r"[*_`]", "", re.sub(r"<[^>]*>", "", bodies[path])).lower()
        clean = re.sub(r"\s+", " ", clean)
        require(not re.search(r"\bv?0\.1\.0 (?:remains|is) (?:still )?the only (?:public|published) release"
                              r"|\bthe only (?:public|published) release (?:is|remains) v?0\.1\.0", clean),
                f"stale public release availability: {path}")
        require(not re.search(r"(?:macos|linux)[^.]{0,80}(?:remain|still use)[^.]{0,40}v0\.1\.0"
                              r"|no (?:public )?0\.2\.1 (?:release )?binaries", clean),
                f"stale platform release availability: {path}")
    for path in ("docs/RELEASE-NOTES.md", "docs/BUILD-EVIDENCE.md", "docs/HANDOFF.md",
                 "docs/HANDOFF-PROVIDERS.md", "docs/HANDOFF-PROVIDER-CHOICE.md"):
        preface = tree.read(path).split("\n## ", 1)[0]
        require("historical" in preface.lower() and "STATUS.md" in preface,
                f"historical snapshot must redirect to current status: {path}")
    host = bodies["docs/evidence/install/2026-11-29-windows-host/summary.md"]
    require(host.count("**exit 0**") == 2 and "folder presence only" in host and
            "No application or interactive wizard was launched" in host and
            "not first launch" in host and "clean Windows guest pass" in host,
            "silent host evidence must retain bounded setup/removal and data/guest scope")
    checks["release_status_surfaces"] = len(release_surfaces)
    checks["versioned_download_sets"] = len(download_surfaces)

    stale = {
        "docs/index.html": ("not yet selectable", "built, unsigned", "Everything the window can do"),
        "docs/USER-MANUAL.md": ("#your-first-analysis", "each of the six stages",
                                "Everything the window can do"),
        "docs/PROVIDERS.md": ("per-run override is not built",),
        notes: ("Azure credentials are configured", "HTTP API's write endpoints are not verified"),
        "docs/ARCHITECTURE.md": ("No source license is selected", "No source licence is selected"),
    }
    for path, phrases in stale.items():
        for phrase in phrases:
            require(phrase.lower() not in bodies[path].lower(), f"stale audited claim: {path}: {phrase}")

    command_source = tree.read("crates/pfl-cli/src/main.rs")
    command_list = re.search(r"const COMMANDS:.*?=\s*&\[(.*?)\];", command_source, re.S)
    require(command_list is not None, "CLI command inventory cannot be read")
    commands = set(re.findall(r'"([\w-]+)"', command_list[1]))
    for path, count in DIAGRAMS.items():
        blocks = mermaid(bodies[path], path.endswith(".html"))
        require(len(blocks) == count, f"Mermaid inventory changed: {path}: {len(blocks)} != {count}")
        for block in blocks:
            require(not re.search(r"(?:WF|Runner)\s*-->\s*(?:RES|Research)\b", block),
                    f"research belongs to service before creation, not runner: {path}")
            for label in re.findall(r"\bC[123]\[([^\]]+)\]", block):
                for command in label.split("/"):
                    require(command.strip() in commands, f"unsupported CLI diagram verb: {path}: {command.strip()}")
    checks["mermaid_blocks"] = sum(DIAGRAMS.values())

    manual = bodies["docs/USER-MANUAL.md"]
    events = re.search(r"\bevents\s*\{([^}]+)\}", manual, re.S)
    require(events is not None and
            re.search(r"\b(?:string|text)\s+run_id\s+PK", events[1]) and
            re.search(r"\b(?:int|integer)\s+sequence\s+PK", events[1]),
            "ER events key must include both run_id and sequence as PK")
    actual_figures = {p.relative_to(root).as_posix() for p in (root / "docs/figures").glob("manual-*.svg")}
    actual_figures.update(p for p, body in (overrides or {}).items() if p.startswith("docs/figures/manual-") and body is not None)
    actual_figures.difference_update(p for p, body in (overrides or {}).items() if body is None)
    require(actual_figures == set(FIGURES), "offline manual figures must be exactly 01 through 06")
    for index, path in enumerate(FIGURES, 1):
        require(f"figures/manual-{index:02}.svg" in manual, f"manual figure link missing: {path}")
        try:
            svg = ET.fromstring(tree.read(path))
        except ET.ParseError as error:
            raise ValueError(f"invalid standalone SVG: {path}") from error
        require(svg.tag == "{http://www.w3.org/2000/svg}svg", f"not an SVG document: {path}")
        view_box = svg.get("viewBox", "").split()
        require(len(view_box) == 4 and all(math.isfinite(float(n)) for n in view_box) and
                all(float(n) > 0 for n in view_box[2:]),
                f"invalid SVG viewBox: {path}")
        require(not re.search(r"url\(\s*['\"]?(?:https?:|//|data:)", tree.read(path), re.I),
                f"external SVG stylesheet: {path}")
        for node in svg.iter():
            require(node.tag.rsplit("}", 1)[-1].lower() not in ("script", "iframe", "object", "embed", "image"),
                    f"active or external SVG content: {path}")
            for key, value in node.attrib.items():
                attr = key.rsplit("}", 1)[-1].lower()
                require(not attr.startswith("on"), f"SVG event handler: {path}")
                require(attr not in ("href", "src") or value.startswith("#"), f"external SVG link: {path}")
                require(not re.search(r"url\(\s*['\"]?(?:https?:|//|data:)", value, re.I),
                        f"external SVG style: {path}")
        checks["figures"] += 1
    return checks


def self_test():
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    notes = f"docs/RELEASE-NOTES-{version}.md"
    cases = [
        ("bad fragment", "docs/USER-MANUAL.md", lambda s: s + "\n[broken](#your-first-analysis)\n"),
        ("missing local file", "README.md", lambda s: s + "\n[missing](docs/absent-guide.md)\n"),
        ("wrong Mac archive v prefix", "docs/index.html",
         lambda s: s.replace("patent-forge-lite-0.2.2-macos", "patent-forge-lite-v0.2.2-macos")),
        ("old public release availability", "README.md",
         lambda s: s + "\nv0.1.0 remains the only public release.\n"),
        ("wrong Windows download", "README.md",
         lambda s: s.replace(WINDOWS_URL, RELEASE_BASE + "download/v0.1.0/patent-forge-lite-0.1.0-x64.exe")),
        ("wrong Windows checksum link", "docs/USER-MANUAL.md",
         lambda s: s.replace(WINDOWS_URL + ".sha256", WINDOWS_URL + ".sha256.missing")),
        ("wrong Mac checksum link", "docs/PLATFORM-RUNBOOK.md",
         lambda s: s.replace(MACOS_URL + ".sha256", MACOS_URL + ".sha256.missing")),
        ("wrong Linux checksum link", "docs/RELEASE-MANIFEST.md",
         lambda s: s.replace(LINUX_URL + ".sha256", LINUX_URL + ".sha256.missing")),
        ("invented Linux candidate filename", "README.md",
         lambda s: s.replace("patent-forge-lite-0.2.2-linux-x64.tar.gz",
                             "patent-forge-lite-0.2.2-linux-x64-candidate.tar.gz")),
        ("invented Mac release link", "docs/index.html",
         lambda s: s + '<a href="' + RELEASE_BASE + 'download/v0.2.2/patent-forge-lite-v0.2.2-macos-arm64.zip">bad</a>'),
        ("Linux latest release misdirection", "docs/index.html",
         lambda s: s.replace(LINUX_URL, RELEASE_BASE + "latest")),
        ("stale Mac/Linux availability", "docs/API.md",
         lambda s: s + "\nmacOS/Linux public binaries remain v0.1.0.\n"),
        ("missing Linux ABI floor", "docs/index.html", lambda s: s.replace("2.39", "2.28")),
        ("missing Mac trust limit", "docs/index.html",
         lambda s: s.replace("not Developer ID signed or notarized", "Apple trusted")),
        ("Mac metadata promoted to support", "docs/index.html",
         lambda s: s.replace("not validated runtime support", "validated runtime support")),
        ("overclaimed Linux desktop test", "docs/USER-MANUAL.md",
         lambda s: s + "\nLinux fresh clean-desktop test passed.\n"),
        ("overclaimed Gatekeeper acceptance", "README.md",
         lambda s: s + "\nGatekeeper acceptance passed.\n"),
        ("missing tagged-doc immutability", "docs/USER-MANUAL.md",
         lambda s: s.replace("immutable", "mutable")),
        ("overclaimed project preservation", "docs/evidence/install/2026-11-29-windows-host/summary.md",
         lambda s: s.replace("folder presence only", "all project contents compared")),
        ("overclaimed guest acceptance", "docs/evidence/install/2026-11-29-windows-host/summary.md",
         lambda s: s.replace("clean Windows guest pass", "clean Windows guest accepted")),
        ("wrong Linux extraction root", "docs/USER-MANUAL.md",
         lambda s: s.replace("cd patent-forge-lite-0.2.2-linux-x64", "cd patent-forge-lite-0.2.2-linux-x64-candidate")),
        ("old CLI parity", "docs/index.html", lambda s: s + "\nEverything the window can do\n"),
        ("old Cloud availability", "docs/index.html", lambda s: s + "\nCloud is not yet selectable\n"),
        ("old provider limitation", "docs/PROVIDERS.md", lambda s: s + "\nper-run override is not built\n"),
        ("old release signing", notes, lambda s: s + "\nAzure credentials are configured\n"),
        ("old architecture license", "docs/ARCHITECTURE.md", lambda s: s + "\nNo source license is selected\n"),
        ("old stage count", "docs/USER-MANUAL.md", lambda s: s + "\neach of the six stages\n"),
        ("bad README version", "README.md", lambda s: s.replace(f"Version {version}", "Version 9.9.9")),
        ("bad installer version", "packaging/windows/patent-forge-lite.iss",
         lambda s: s.replace(f'#define AppVersion "{version}"', '#define AppVersion "9.9.9"')),
        ("bad inherited crate version", "crates/pfl-domain/Cargo.toml",
         lambda s: s.replace("version.workspace = true", 'version = "9.9.9"')),
        ("bad Cargo.lock product version", "Cargo.lock",
         lambda s: s.replace(f'name = "pfl-domain"\nversion = "{version}"',
                             'name = "pfl-domain"\nversion = "9.9.9"')),
        ("retired Mac default", "packaging/macos/bundle.sh", lambda s: s + '\nversion="${PFL_VERSION:-0.1.0}"\n'),
        ("unsupported CLI verb", "docs/index.html", lambda s: s.replace("replay / pipeline / live / resume", "run / resume / cancel")),
        ("research runner edge", "docs/index.html", lambda s: s.replace("WF --> PROV", "WF --> PROV\n    WF --> RES")),
        ("bad ER key", "docs/USER-MANUAL.md", lambda s: re.sub(r"(\b(?:string|text)\s+run_id)\s+PK", r"\1", s)),
        ("missing figure", FIGURES[0], lambda s: None),
        ("active SVG", FIGURES[0], lambda s: s.replace("</svg>", "<script>alert(1)</script></svg>")),
        ("invalid XML", FIGURES[0], lambda s: s.replace("</svg>", "<br></svg>")),
        ("extra figure 07", "docs/figures/manual-07.svg", lambda s: "<svg/>"),
    ]
    for name, path, mutate in cases:
        original = (ROOT / path).read_text(encoding="utf-8-sig") if (ROOT / path).exists() else ""
        replacement = mutate(original)
        require(replacement != original, f"negative case no longer mutates its target: {name}")
        try:
            verify(overrides={path: replacement})
        except ValueError:
            continue
        raise AssertionError(f"documentation regression accepted: {name}")
    print(f"PASS: {len(cases)} documentation/version/link/figure negative cases")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    result = verify()
    print("PASS: " + ", ".join(f"{key}={value}" for key, value in result.items()))
    if args.self_test:
        self_test()
    print("Scope: offline source checks, not render parity, external URL health or artifact approval")


if __name__ == "__main__":
    main()
