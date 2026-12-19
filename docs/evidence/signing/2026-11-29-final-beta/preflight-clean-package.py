"""Quiet, nonexecuting Windows-package preflight. Never launches setup or GPUI."""
import argparse
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys

p = argparse.ArgumentParser()
p.add_argument("--installer", type=pathlib.Path, required=True)
p.add_argument("--expected-installer-sha256", required=True)
p.add_argument("--repo", type=pathlib.Path, required=True)
p.add_argument("--packaging-commit", required=True)
p.add_argument("--output", type=pathlib.Path, required=True, help="Must not exist")
args = p.parse_args()
APP_SHA = "fcca311785bd973edddcc975c7e6d2c2759e5e3edf7b96f3722604b0a0e15bf8"
PUBLISHER = "CN=Scott Converse, O=Scott Converse, L=Longmont, S=co, C=US"
NO_WINDOW = getattr(subprocess, "CREATE_NO_WINDOW", 0)
args.output.mkdir(parents=True, exist_ok=False)
checks = []

def check(name, ok, detail=None):
    checks.append({"name": name, "pass": bool(ok), "detail": detail})

def digest(b):
    return hashlib.sha256(b).hexdigest()

def git(*parts):
    return subprocess.check_output(["git", "-C", str(args.repo), *parts], stderr=subprocess.DEVNULL, creationflags=NO_WINDOW)

def fail_report(message):
    record = {"result": "FAIL", "reason": message, "checks": checks}
    (args.output / "preflight.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"result": "FAIL", "reason": message, "assertions": len(checks)}))
    sys.exit(1)

actual = digest(args.installer.read_bytes())
check("input hash pinned before parsing", actual == args.expected_installer_sha256.lower())
if not checks[-1]["pass"]:
    fail_report("Input hash mismatch; no extraction attempted")
commit = git("rev-parse", args.packaging_commit + "^{commit}").decode().strip()
extractor = shutil.which("innounp")
if not extractor:
    fail_report("Installed innounp is required; no installer execution fallback")
extract = args.output / "extracted"
extract.mkdir()
run = subprocess.run(
    [extractor, "-x", "-b", "-q", "-o", "-d" + str(extract), str(args.installer)],
    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, creationflags=NO_WINDOW, timeout=120,
)
(args.output / "extractor.log").write_bytes(run.stdout)
check("nonexecuting extraction succeeds", run.returncode == 0)
if run.returncode:
    fail_report("Extractor rejected package; no installer execution fallback")
payload = extract / "{app}"
check("application payload present", payload.is_dir())
if not payload.is_dir():
    fail_report("No application payload")

# Exact allowlist, including every prompt named by the packaging commit.
source_map = {
    "README.txt": "packaging/windows/README.txt",
    "LICENSE": "LICENSE",
    "LICENSE-PROMPTS": "LICENSE-PROMPTS",
    "LEGAL_NOTICE.md": "LEGAL_NOTICE.md",
    "THIRD_PARTY_NOTICES.md": "THIRD_PARTY_NOTICES.md",
    "docs/USER-MANUAL.md": "docs/USER-MANUAL.md",
    "docs/API.md": "docs/API.md",
    "fonts/OFL.txt": "assets/fonts/OFL.txt",
    "fonts/Barlow-Regular.ttf": "assets/fonts/Barlow-Regular.ttf",
    "fonts/Barlow-Bold.ttf": "assets/fonts/Barlow-Bold.ttf",
    "assets/app-256.png": "assets/brand/app-256.png",
    "patentforge.ico": "assets/brand/patentforge.ico",
}
prompts = git("ls-tree", "-r", "--name-only", commit, "--", "prompts").decode().splitlines()
for prompt in prompts:
    source_map[prompt] = prompt
expected = set(source_map) | {"pfl-desktop.exe"}
files = sorted(x for x in payload.rglob("*") if x.is_file())
actual_names = {x.relative_to(payload).as_posix() for x in files}
check("all required files present", not (expected - actual_names), sorted(expected - actual_names))
check("no unexpected files", not (actual_names - expected), sorted(actual_names - expected))
check("only two intended user docs", sorted(x for x in actual_names if x.startswith("docs/")) == ["docs/API.md", "docs/USER-MANUAL.md"])
check("no embedded evidence files", not any(x.lower().startswith("docs/evidence/") for x in actual_names))
check("all four prompt sets present", all(any(x.startswith("prompts/" + family + "/") for x in actual_names) for family in ("application", "claims", "compliance", "feasibility")))
manifest = []
privacy = {"windows_user_home_path": 0, "posix_user_home_path": 0, "credential_shaped_token": 0}
patterns = {
    "windows_user_home_path": re.compile(r"(?i)\b[A-Z]:\\Users\\(?!<|%|\$|your[-_ ])[^\\/\s\"<>]+"),
    "posix_user_home_path": re.compile(r"(?<!\w)/(?:Users|home)/(?!<|%|\$)[A-Za-z0-9._-]+/"),
    "credential_shaped_token": re.compile(r"(?:\bgh[pousr]_[A-Za-z0-9]{30,}|\bgithub_pat_[A-Za-z0-9_]{40,}|\bsk-ant-[A-Za-z0-9_-]{30,}|\bAIza[A-Za-z0-9_-]{30,}|\bya29\.[A-Za-z0-9_-]{25,}|\bAKIA[A-Z0-9]{16}\b|-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----)"),
}
for f in files:
    rel = f.relative_to(payload).as_posix()
    data = f.read_bytes()
    h = digest(data)
    if rel in source_map:
        expected_hash = digest(git("show", f"{commit}:{source_map[rel]}"))
        check("source bytes match: " + rel, h == expected_hash)
    manifest.append({"path": rel, "bytes": len(data), "sha256": h})
    if f.suffix.lower() in {".txt", ".md", ".json", ".log", ".html", ".yaml", ".yml", ".ps1", ".py", ".csv"} or rel in {"LICENSE", "LICENSE-PROMPTS"}:
        try:
            text = data.decode("utf-8-sig")
        except UnicodeDecodeError:
            check("expected UTF-8 text: " + rel, False)
            continue
        while "\\\\" in text:
            text = text.replace("\\\\", "\\")
        for name, regex in patterns.items():
            privacy[name] += len(regex.findall(text))
check("text privacy heuristic has no hits", not any(privacy.values()), privacy)
app = payload / "pfl-desktop.exe"
if app.is_file():
    check("embedded app matches signed run 46228096460", digest(app.read_bytes()) == APP_SHA)
    # Get-AuthenticodeSignature reads the PE. It does not execute it.
    command = "$s=Get-AuthenticodeSignature -LiteralPath '" + str(app).replace("'", "''") + "'; [pscustomobject]@{status=\"$($s.Status)\";publisher=$s.SignerCertificate.Subject;thumbprint=$s.SignerCertificate.Thumbprint;timestamp=$s.TimeStamperCertificate.Subject}|ConvertTo-Json -Compress"
    sig_run = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-Command", command], capture_output=True, creationflags=NO_WINDOW, timeout=60)
    check("static signature reader succeeds", sig_run.returncode == 0)
    sig = json.loads(sig_run.stdout) if sig_run.returncode == 0 else {}
    check("embedded Authenticode Valid", sig.get("status") == "Valid")
    check("embedded exact publisher", sig.get("publisher") == PUBLISHER)
    check("embedded app receipt signer thumbprint", sig.get("thumbprint") == "49D6CCEE4EC9B464FE5AEAC997ACF6A18963AC56")
    check("embedded Microsoft timestamp present", sig.get("timestamp", "").startswith("CN=Microsoft Public RSA Time Stamping Authority,"))
else:
    sig = {}
outside = sorted(x.relative_to(extract).as_posix() for x in extract.rglob("*") if x.is_file() and not x.is_relative_to(payload))
check("only extractor-generated script outside app", outside in ([], ["install_script.iss"]), outside)
(args.output / "payload-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
result = {
    "result": "PASS" if all(x["pass"] for x in checks) else "FAIL",
    "method": "CREATE_NO_WINDOW innounp extraction and static Get-AuthenticodeSignature; setup/application never executed",
    "installer_sha256": actual,
    "installer_bytes": args.installer.stat().st_size,
    "packaging_commit": commit,
    "allowed_payload_file_count": len(expected),
    "actual_payload_file_count": len(files),
    "embedded_app_signature": sig,
    "privacy_heuristic_counts": privacy,
    "privacy_limitations": "Text heuristics only; no claim that binary/image contents or unknown secret formats are scanned.",
    "checks": checks,
}
(args.output / "preflight.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
print(json.dumps({"result": result["result"], "assertions": len(checks), "failed": sum(not x["pass"] for x in checks), "payload_files": len(files)}))
sys.exit(0 if result["result"] == "PASS" else 1)
