"""Semantic safety checks for the manual diagnostic builder. Requires PyYAML 6.0.3."""
import copy
import re
from pathlib import Path

import yaml


RENDERER_GATE = ("node scripts/render-mermaid.cjs --self-test && "
                 "node scripts/render-mermaid.cjs --check-figure-sources")


def verify_documentation_gates(workflow):
    steps = [step for job in workflow.get("jobs", {}).values() for step in job.get("steps", [])]
    for command in ("python scripts/check-documentation.py --self-test", RENDERER_GATE):
        matching = [step for step in steps if step.get("run", "").strip() == command]
        if len(matching) != 1 or any(key in matching[0] for key in ("if", "continue-on-error")):
            raise ValueError("documentation/figure gates must run once, unconditionally and fail closed")


def verify(workflow):
    verify_documentation_gates(workflow)
    if set(workflow.get("on", {})) != {"workflow_dispatch"}:
        raise ValueError("candidate builder must be manual only, never a tag/release trigger")
    if workflow.get("permissions") != {"contents": "read"}:
        raise ValueError("candidate builder must have only read permission")
    if re.search(r"secrets\.|azure/|gh release|git (?:push|tag)|--clobber", str(workflow), re.I):
        raise ValueError("no signing, publishing, tagging or credential probes")
    jobs = workflow.get("jobs", {})
    if set(jobs) != {"verify", "windows-unsigned"} or jobs["windows-unsigned"].get("needs") != "verify":
        raise ValueError("only gated verify/windows-unsigned jobs are allowed")
    for job in jobs.values():
        if any(k in job for k in ("permissions", "secrets", "continue-on-error", "if")):
            raise ValueError("no job credential/permission escape or verification skip")
        for step in job["steps"]:
            action = step.get("uses", "")
            if action and not re.fullmatch(r"actions/(checkout|upload-artifact)@[0-9a-f]{40}", action):
                raise ValueError("only SHA-pinned checkout/artifact actions allowed")
            body = str(step)
            if re.search(r"secrets\.|azure/|gh release|git (?:push|tag)|--clobber", body, re.I):
                raise ValueError("no signing, publishing, tagging or credential probes")
            if "continue-on-error" in step or "if" in step:
                raise ValueError("verification may not be ignored or conditionally skipped")
    steps = jobs["windows-unsigned"]["steps"]
    upload = [s for s in steps if s.get("uses", "").startswith("actions/upload-artifact@")]
    if len(upload) != 1 or upload[0]["with"] != {
        "name": "windows-UNSIGNED-DIAGNOSTIC-NOT-FOR-PUBLICATION",
        "path": "dist/unsigned-diagnostic/*", "if-no-files-found": "error",
    }:
        raise ValueError("unsigned artifacts must be unmistakable and narrowly scoped")
    commands = "\n".join(s.get("run", "") for s in steps)
    if "cargo test -p pfl-desktop --features native --lib --locked" not in commands or "clippy" not in commands:
        raise ValueError("native verification must precede the diagnostic build")
    if "python scripts/check-windows-package.py --self-test" not in commands:
        raise ValueError("Windows package policy must actually run on the Windows builder")


def main():
    root = Path(__file__).resolve().parents[1]
    workflow = yaml.load((root / ".github/workflows/release.yml").read_text(), Loader=yaml.BaseLoader)
    verify(workflow)
    native = yaml.load((root / ".github/workflows/native-manual.yml").read_text(), Loader=yaml.BaseLoader)
    verify_documentation_gates(native)
    mutations = [
        lambda w: w["on"].update({"push": {"tags": ["v*"]}}),
        lambda w: w.update(permissions={"contents": "write"}),
        lambda w: w["jobs"].update(publish={}),
        lambda w: w["jobs"]["windows-unsigned"].update(needs=""),
        lambda w: w["jobs"]["verify"].update(secrets="inherit"),
        lambda w: w["jobs"]["verify"]["steps"].append({"run": "echo ${{ secrets.AZURE_CLIENT_ID }}"}),
        lambda w: w["jobs"]["verify"]["steps"].append({"run": "gh release create v0.2.1"}),
        lambda w: w["jobs"]["verify"]["steps"].append({"uses": "azure/artifact-signing-action@v2"}),
        lambda w: w["jobs"]["windows-unsigned"]["steps"][-1]["with"].update(name="windows-signed"),
        lambda w: w["jobs"]["verify"]["steps"][0].update({"continue-on-error": "true"}),
        lambda w: w["jobs"]["verify"].update({"continue-on-error": "true"}),
        lambda w: w["jobs"]["windows-unsigned"].update({"if": "false"}),
        lambda w: w["jobs"]["windows-unsigned"]["steps"][2].update({"if": "false"}),
        lambda w: w.update(env={"TOKEN": "${{ secrets.OTHER_TOKEN }}"}),
        lambda w: next(s for s in w["jobs"]["verify"]["steps"] if s.get("run") == RENDERER_GATE).update(
            run=RENDERER_GATE.replace(" && ", "\n")),
        lambda w: next(s for s in w["jobs"]["verify"]["steps"]
                       if s.get("run") == "python scripts/check-documentation.py --self-test").update(run="echo skipped"),
    ]
    for mutate in mutations:
        changed = copy.deepcopy(workflow)
        mutate(changed)
        try:
            verify(changed)
        except ValueError:
            continue
        raise AssertionError("unsafe workflow mutation was accepted")
    print(f"PASS: YAML semantics and {len(mutations)} unsafe-workflow negative cases")
    for kind in ("chain", "skip", "ignore"):
        changed = copy.deepcopy(native)
        step = next(s for s in changed["jobs"]["native"]["steps"] if s.get("run") == RENDERER_GATE)
        if kind == "chain":
            step["run"] = RENDERER_GATE.replace(" && ", "\n")
        else:
            step["if" if kind == "skip" else "continue-on-error"] = "true"
        try:
            verify_documentation_gates(changed)
        except ValueError:
            continue
        raise AssertionError(f"unsafe native documentation gate accepted: {kind}")
    print("PASS: 3 native documentation gate negative cases")


if __name__ == "__main__":
    main()
