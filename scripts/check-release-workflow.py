"""Checks the release workflow, and the parts of it that decide what may be published.

The signing pipeline cannot be exercised here: it needs the Azure credentials and a Windows
runner. What can be checked without them is the logic that surrounds signing, so this script reads
`.github/workflows/release.yml` itself, slices the `run:` blocks out of it, and runs them under
bash with the credentials and the network stubbed. Nothing is re-implemented: if the workflow text
changes, these checks run the changed text.

    python scripts/check-release-workflow.py

Needs PyYAML, and bash plus jq for the runtime cases. On a machine without them the structural
checks still run and the rest are reported as skipped. The publish-gate case needs an installer in
`dist/` and is skipped without one.
"""

from __future__ import annotations

import glob
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

WORKFLOW = os.path.join(".github", "workflows", "release.yml")
EXPECTED_JOBS = ["verify", "preflight", "linux", "macos", "windows", "publish"]

failures: list[str] = []
skips: list[str] = []


def record(name: str, ok: bool, detail: str = "") -> None:
    print(f"  {'PASS' if ok else 'FAIL'}  {name}{(' -- ' + detail) if detail else ''}")
    if not ok:
        failures.append(name)


def find_bash() -> str | None:
    """A bash that shares this filesystem with the caller.

    On Linux and macOS that is the system bash. On Windows it is Git Bash, and not the WSL
    launcher: WSL answers `bash -c true` but sees a different root, so a Windows path handed to it
    as an argument loses its backslashes. The two are told apart by asking the shell to read a file
    this process just wrote, which only a shell sharing the filesystem can do.
    """

    probe_file = os.path.join(tempfile.gettempdir(), "pfl-shell-probe.txt")
    with open(probe_file, "w", encoding="utf-8") as fh:
        fh.write("probe\n")
    probe_path = probe_file.replace("\\", "/")

    def usable(candidate: str) -> bool:
        # The decisive question is whether the shell can see a file this process just created:
        # WSL cannot see a C:/ path, so it fails here even though it is a working bash.
        try:
            probe = subprocess.run(
                [candidate, "-c", 'test -f "$1" && command -v sha256sum >/dev/null && echo shared', "_", probe_path],
                capture_output=True,
                text=True,
            )
        except OSError:
            return False
        return probe.returncode == 0 and "shared" in probe.stdout

    candidates = []
    found = shutil.which("bash")
    if found:
        candidates.append(found)
    candidates += sorted(glob.glob(r"C:\Program Files\Git*\bin\bash.exe"), reverse=True)
    candidates += sorted(glob.glob(r"C:\Program Files\Git*\usr\bin\bash.exe"), reverse=True)
    for candidate in candidates:
        if os.path.exists(candidate) and usable(candidate):
            return candidate
    return None


def run_bash(bash: str, block: str, env_extra: dict, cwd: str | None = None, stub: str = ""):
    env = dict(os.environ)
    env.update(env_extra)
    return subprocess.run(
        [bash, "-c", stub + block], capture_output=True, text=True, env=env, cwd=cwd
    )


def main() -> int:
    try:
        import yaml
    except ImportError:
        print("PyYAML is required: python -m pip install pyyaml")
        return 2

    with open(WORKFLOW, encoding="utf-8") as fh:
        text = fh.read()
    doc = yaml.safe_load(text)
    jobs = doc["jobs"]
    bash = find_bash()
    jq = shutil.which("jq")
    # Neither path is printed: this output is quoted into the repository's evidence.
    print(f"platform: {sys.platform}; bash: {'found' if bash else 'missing'}; jq: {'found' if jq else 'missing'}")

    print("structure")
    record("the job set is the one this pipeline is built from", list(jobs) == EXPECTED_JOBS, str(list(jobs)))
    record("a release is only created when Windows succeeded",
           "needs.windows.result == 'success'" in str(jobs["publish"]["if"]))
    record("a no_publish run cannot reach the publish job",
           "inputs.no_publish != true" in str(jobs["publish"]["if"]))
    record("publish is the only job with contents: write",
           jobs["publish"].get("permissions", {}).get("contents") == "write"
           and all(j.get("permissions", {}).get("contents") != "write" for n, j in jobs.items() if n != "publish"))
    record("the workflow as a whole is read-only", doc.get("permissions", {}).get("contents") == "read")
    unpinned = [u for u in re.findall(r"uses:\s*([^\s#]+)", text) if not re.fullmatch(r"[\w.\-/]+@[0-9a-f]{40}", u)]
    record("every action is pinned to a commit", not unpinned, ", ".join(unpinned))
    record("the Windows job waits for the credential preflight",
           jobs["windows"]["if"].strip() == "needs.preflight.outputs.azure == 'true'")
    record("Linux and macOS wait for the preflight too",
           all(jobs[name].get("needs") == ["verify", "preflight"] for name in ("linux", "macos")))
    refs = re.findall(r"ref: \$\{\{ github\.event_name == 'workflow_dispatch'", text)
    record("every checkout resolves the same ref", len(refs) == 5, f"{len(refs)} occurrences")
    record("the duplicate signing workflow is gone",
           not os.path.exists(os.path.join(".github", "workflows", "sign-installer.yml")))

    windows_steps = {s.get("name"): s for s in jobs["windows"]["steps"] if isinstance(s, dict)}
    sign = windows_steps.get("Fail closed unless the signature verifies, and write the receipt", {})
    sign_text = sign.get("run", "")
    for needle, label in [
        ("$sig.Status -ne 'Valid'", "the signature must be Valid"),
        ("CN=$expectedPublisher", "the signer must be this publisher"),
        ("TimeStamperCertificate", "the signature must be timestamped"),
        ("UNSIGNED_SHA256", "the receipt must name the unsigned intake"),
        ("signing did not happen", "unchanged bytes must be refused"),
        ("signing-receipt.json", "a receipt must be written"),
    ]:
        record(label, needle in sign_text)
    compile_text = windows_steps.get("Compile installer", {}).get("run", "")
    record("a tag must agree with Cargo.toml", "bump the crates" in compile_text)
    publish_steps = {s.get("name"): s for s in jobs["publish"]["steps"] if isinstance(s, dict)}
    gate = publish_steps.get("Check the installer against its receipt before publishing", {}).get("run", "")
    record("the published installer is checked against its receipt",
           all(n in gate for n in ("signed_sha256", "unsigned_sha256", "status", "sidecar")))

    print("bash syntax")
    blocks = {}
    for job, spec in jobs.items():
        for step in spec.get("steps") or []:
            if isinstance(step, dict) and "run" in step and "pwsh" not in str(step.get("shell", "")):
                blocks[f"{job}/{step.get('name')}"] = step["run"]
    if bash is None:
        skips.append("bash syntax (no bash)")
        print("  SKIP  no bash")
    else:
        broken = []
        workdir = tempfile.mkdtemp(prefix="pfl-blocks-")
        for name, body in blocks.items():
            # Relative path inside the shell's own working directory: a Windows path handed to
            # bash as an argument loses its backslashes.
            with open(os.path.join(workdir, "block.sh"), "w", encoding="utf-8", newline="\n") as fh:
                fh.write(body)
            result = subprocess.run([bash, "-n", "block.sh"], capture_output=True, text=True, cwd=workdir)
            if result.returncode != 0:
                broken.append(f"{name}: {result.stderr.strip()}")
        record(f"all {len(blocks)} bash blocks parse", not broken, "; ".join(broken))

    print("preflight: the credentials")
    if bash is None:
        skips.append("preflight (no bash)")
        print("  SKIP  no bash")
    else:
        check = next(s for s in jobs["preflight"]["steps"] if s.get("id") == "check")["run"]
        cases = [
            ("all three present, publishing", {"CLIENT_ID": "a", "TENANT_ID": "b", "CLIENT_SECRET": "c", "PUBLISHING": "true"}, 0),
            ("all three present, no_publish", {"CLIENT_ID": "a", "TENANT_ID": "b", "CLIENT_SECRET": "c", "PUBLISHING": "false"}, 0),
            ("none present, publishing", {"PUBLISHING": "true"}, 1),
            ("none present, no_publish", {"PUBLISHING": "false"}, 0),
            ("one missing, publishing", {"CLIENT_ID": "a", "CLIENT_SECRET": "c", "PUBLISHING": "true"}, 1),
        ]
        for label, env_extra, expected in cases:
            workdir = tempfile.mkdtemp(prefix="pfl-pre-")
            env = dict(env_extra)
            # $GITHUB_OUTPUT is written by the block, so it is a relative name in the shell's
            # own working directory rather than a Windows path bash cannot open.
            env["GITHUB_OUTPUT"] = "gh_output"
            result = run_bash(bash, check, env, cwd=workdir)
            record(f"preflight {label}", result.returncode == expected, f"exit {result.returncode}")

    print("preflight: the identity provider")
    if bash is None or jq is None:
        skips.append("token preflight (no bash or jq)")
        print("  SKIP  needs bash and jq")
    else:
        token = next(s for s in jobs["preflight"]["steps"]
                     if s.get("name") == "Fail fast on credentials the identity provider rejects")["run"]
        stub = 'curl() { if [ "${CURL_EXIT:-0}" != "0" ]; then return "$CURL_EXIT"; fi; printf "%s" "$FAKE_RESPONSE"; }\n'
        cases = [
            ("a token is issued", '{"access_token":"a"}', 0, 0, "authenticated"),
            ("the secret is rejected", '{"error":"invalid_client","error_description":"AADSTS7000215"}', 0, 1, "AADSTS7000215"),
            ("the scope is refused", '{"error":"invalid_scope"}', 0, 0, "invalid_scope"),
            ("nothing comes back", "", 0, 0, "neither a token nor an error"),
            ("the endpoint is unreachable", "", 7, 1, "could not reach"),
        ]
        for label, body, curl_exit, expected, needle in cases:
            env = {"FAKE_RESPONSE": body, "CURL_EXIT": str(curl_exit),
                   "CLIENT_ID": "id", "TENANT_ID": "tenant", "CLIENT_SECRET": "secret"}
            result = run_bash(bash, token, env, stub=stub)
            text_out = result.stdout + result.stderr
            record(f"token preflight {label}",
                   result.returncode == expected and needle in text_out, f"exit {result.returncode}")

    print("publish: the receipt gate")
    installer = None
    for pattern in ("dist/*.exe", "dist/signed/*.exe"):
        found = sorted(glob.glob(pattern))
        if found:
            installer = found[0]
            break
    if installer is None:
        # The gate only reads bytes and a receipt, so any file exercises it. The name has to end
        # in .exe all the same: the block finds the installer with `ls dist/*.exe`, and a fixture
        # that misses that glob would report a failure of the gate rather than of the fixture.
        installer = os.path.join(tempfile.mkdtemp(prefix="pfl-intake-"), "synthetic-installer.exe")
        with open(installer, "wb") as fh:
            fh.write(bytes(range(256)) * 16)
        print("  note  no installer in dist/; using a synthetic file for the receipt gate")
    if bash is None or jq is None:
        skips.append("publish gate (no bash or jq)")
        print("  SKIP  needs bash and jq")
    else:
        digest = hashlib.sha256(open(installer, "rb").read()).hexdigest()
        name = os.path.basename(installer)
        cases = [
            ("the receipt describes the installer", None, 0),
            ("the receipt names another hash", "receipt", 1),
            ("the receipt is not Valid", "status", 1),
            ("the installer is the unsigned intake", "unsigned", 1),
            ("the sidecar names another file", "sidecar", 1),
        ]
        for label, tamper, expected in cases:
            root = tempfile.mkdtemp(prefix="pfl-gate-")
            dist = os.path.join(root, "dist")
            os.makedirs(dist)
            exe = os.path.join(dist, name)
            shutil.copyfile(installer, exe)
            receipt = {"file": name, "app_version": "0.0.0", "unsigned_sha256": "0" * 64,
                       "signed_sha256": digest, "status": "Valid"}
            if tamper == "receipt":
                receipt["signed_sha256"] = "1" * 64
            elif tamper == "status":
                receipt["status"] = "NotSigned"
            elif tamper == "unsigned":
                receipt["unsigned_sha256"] = digest
            with open(os.path.join(dist, "signing-receipt.json"), "w", encoding="utf-8") as fh:
                json.dump(receipt, fh)
            sidecar = "2" * 64 if tamper == "sidecar" else digest
            with open(exe + ".sha256", "w", encoding="ascii", newline="\n") as fh:
                fh.write(f"{sidecar}  {name}\n")
            result = run_bash(bash, gate, {}, cwd=root)
            record(f"publish gate: {label}", result.returncode == expected, f"exit {result.returncode}")

    print()
    if skips:
        print("skipped: " + ", ".join(skips))
    if failures:
        print(f"RESULT: {len(failures)} failed -- " + "; ".join(failures))
        return 1
    print("RESULT: all checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
