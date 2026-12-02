import hashlib
import json
import subprocess
import sys
from pathlib import Path

root = Path(r"C:\Users\scott\Documents\Codex\PatentForgeLite")
scratch = Path(r"C:\Users\scott\AppData\Local\Temp\pfl-model-picker-review-20261130-d9be")
paths = ["crates", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo",
         ".gitattributes", "assets", "prompts", "fixtures"]
files = []
for relative in paths:
    entry = root / relative
    files.extend([entry] if entry.is_file() else
                 [path for path in entry.rglob("*") if path.is_file()] if entry.is_dir() else [])
records = {path.relative_to(root).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest()
           for path in sorted(files)}
body = json.dumps(records, sort_keys=True, separators=(",", ":")).encode()
head = subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip()
result = {"head": head, "source_file_count": len(records),
          "source_sha256": hashlib.sha256(body).hexdigest(), "files": records}
destination = scratch / f"source-{sys.argv[1]}.json"
destination.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
print(json.dumps({key: value for key, value in result.items() if key != "files"}))
if sys.argv[1] == "after":
    before = json.loads((scratch / "source-before.json").read_text(encoding="utf-8"))
    changed = sorted(name for name in set(before["files"]) | set(records)
                     if before["files"].get(name) != records.get(name))
    print(json.dumps({"changed_during_checks": changed}))
    if changed or before["head"] != head:
        sys.exit("source changed during final checks")
