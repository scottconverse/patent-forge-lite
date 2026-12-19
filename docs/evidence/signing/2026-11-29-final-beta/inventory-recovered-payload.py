"""Fingerprint a recovered payload; emit privacy categories/counts, never matches."""
import argparse
import collections
import hashlib
import json
import pathlib
import re
import subprocess

p = argparse.ArgumentParser()
p.add_argument("--payload", type=pathlib.Path, required=True)
p.add_argument("--repo", type=pathlib.Path, required=True)
p.add_argument("--out", type=pathlib.Path, required=True)
args = p.parse_args()

def sha(data):
    return hashlib.sha256(data).hexdigest()

def git(*parts):
    return subprocess.check_output(["git", "-C", str(args.repo), *parts], stderr=subprocess.DEVNULL)

files = sorted(x for x in args.payload.rglob("*") if x.is_file())
manifest = [
    {"path": x.relative_to(args.payload).as_posix(), "bytes": x.stat().st_size, "sha256": sha(x.read_bytes())}
    for x in files
]
(args.out / "rejected-payload-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

patterns = {
    "windows_user_home_path": re.compile(r"(?i)\b[A-Z]:\\Users\\(?!<|%|\$|your[-_ ])[^\\/\s\"<>]+"),
    "posix_user_home_path": re.compile(r"(?<!\w)/(?:Users|home)/(?!<|%|\$)[A-Za-z0-9._-]+/"),
    "credential_shaped_token": re.compile(r"(?:\bgh[pousr]_[A-Za-z0-9]{30,}|\bgithub_pat_[A-Za-z0-9_]{40,}|\bsk-ant-[A-Za-z0-9_-]{30,}|\bAIza[A-Za-z0-9_-]{30,}|\bya29\.[A-Za-z0-9_-]{25,}|\bAKIA[A-Z0-9]{16}\b|-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----)"),
}
counts = {name: {"files": 0, "matches": 0} for name in patterns}
evidence_counts = {name: {"files": 0, "matches": 0} for name in patterns}
text_files = 0
for f in files:
    if f.suffix.lower() not in {".json", ".log", ".txt", ".md", ".html", ".yml", ".yaml", ".ps1", ".py", ".csv"}:
        continue
    raw = f.read_bytes()
    try:
        text = raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        continue
    text_files += 1
    # JSON/logs may carry a path with escaped backslashes.
    while "\\\\" in text:
        text = text.replace("\\\\", "\\")
    is_evidence = f.relative_to(args.payload).as_posix().startswith("docs/evidence/")
    for name, regex in patterns.items():
        hits = len(regex.findall(text))
        if hits:
            counts[name]["files"] += 1
            counts[name]["matches"] += hits
            if is_evidence:
                evidence_counts[name]["files"] += 1
                evidence_counts[name]["matches"] += hits
privacy = {
    "method": "UTF-8 text-only heuristic scan; matching content and local user names are never emitted",
    "all_payload_file_count": len(files),
    "embedded_evidence_file_count": sum(x["path"].startswith("docs/evidence/") for x in manifest),
    "text_files_scanned": text_files,
    "all_payload_text": counts,
    "embedded_evidence_text": evidence_counts,
    "limitations": "No guarantee of absence: binary/image contents, unknown token formats and encoded secrets are not covered. Credential-shaped hits, if any, are candidates, not confirmed secrets.",
}
(args.out / "rejected-payload-privacy-counts.json").write_text(json.dumps(privacy, indent=2) + "\n", encoding="utf-8")
print(json.dumps(privacy, indent=2))

compare = []
for relative in ["README.md", "docs/PACKAGING.md", "docs/STATUS.md", "docs/RELEASE-MANIFEST.md", "docs/ACCEPTANCE.md"]:
    embedded = (args.payload / relative).read_bytes()
    current = args.repo / relative
    historical = git("show", f"HEAD:{relative}")
    matching = []
    for rev in git("log", "-40", "--format=%H", "--", relative).decode().splitlines():
        if sha(git("show", f"{rev}:{relative}")) == sha(embedded):
            matching.append(rev)
            break
    compare.append({
        "path": relative,
        "embedded_sha256": sha(embedded),
        "embedded_bytes": len(embedded),
        "head_sha256": sha(historical),
        "working_tree_sha256": sha(current.read_bytes()) if current.exists() else None,
        "matches_head": embedded == historical,
        "matches_working_tree": embedded == current.read_bytes() if current.exists() else False,
        "first_matching_path_history_commit_within_40": matching[0] if matching else None,
    })
provenance = {
    "repository_head_at_comparison": git("rev-parse", "HEAD").decode().strip(),
    "warning": "Embedded docs claim revision a7e4656; a document claim is not an attestation of the application build. Signing receipts bind hashes to a CivicCast workflow revision, not a PatentForge source build.",
    "comparisons": compare,
}
(args.out / "embedded-docs-comparison.json").write_text(json.dumps(provenance, indent=2) + "\n", encoding="utf-8")
print(json.dumps(provenance, indent=2))
