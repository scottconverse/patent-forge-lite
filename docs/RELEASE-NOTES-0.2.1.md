# PatentForge Lite 0.2.1: private beta and source notes

**Unpublished, untagged. v0.1.0 is still the only public release.** These notes describe
0.2.1 source capabilities, not a new public download or installed acceptance. Exact original
and documentation-refresh artifacts, when verified, are identified separately in
[RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).

## What the source provides

- **Four analyses**: feasibility (6 stages), claims (4), compliance (4) and application (5).
  Dependencies and upstream text are snapshotted for each immutable run.
- **Provider controls**: recorded replay, loopback local inference, signed-in subscription
  CLIs and hosted adapters. Models exposes discovery, saved non-credential connections,
  workflow/stage assignments, an authorized fallback plan and a next-run-only override.
  Registry availability is not a claim that every hosted assignment is wired or live-tested;
  [PROVIDERS.md](PROVIDERS.md) records the boundaries.
- **Consent**: real-invention data is local-only. Off-machine inference and external
  prior-art research accept synthetic data only. Hosted APIs also need fresh paid approval;
  subscription CLIs use the operator's own sign-in/quota. Saving configuration is not consent.
- **Revisions and exports**: immutable saved revisions, compliance against a selected revision,
  deterministic comparison, and Markdown/HTML/Word/CSV packages with a hash manifest.
- **Suffix regeneration**: rerun a selected stage and everything after it, carrying earlier
  checkpoints unchanged. It never promises a single-stage rerun; paid regeneration needs approval.
- **Research**: optional PatentsView behind a session-only key and per-run opt-in. The service
  authorizes and queries before creating a feasibility run. Replay is offline only with research off.
- **Copy-first migration**: preview, explicit activation, provenance warnings and credential
  redaction. Real databases still require separate permission and verification.

## Documentation refresh, 2026-11-29

Current source corrects the stable/beta install paths, provider controls, CLI/API capabilities,
network/privacy scope, architecture lifecycle/schema and stale engineering status.
The manual retains six canonical Mermaid blocks and adds six offline SVG figures.
The macOS recipe derives the product version from the workspace and validates the input binary path.

Those changes do **not** rewrite the original signed 47-file beta or its receipts/hashes.
The refreshed Windows source allowlist has 53 files. A separately built and signed installer
and separately named private ZIP are required to deliver these docs; use only the exact
refresh record in the manifest, not this source note, as proof that refreshed bytes exist.

## Distribution and signing

| Surface | Status |
| --- | --- |
| Public Releases | v0.1.0 only; its assets/checksums are unchanged |
| Original private Windows 0.2.1 | Double-signed app/installer, exact historical 47-file payload; does not contain refreshed docs |
| Documentation-refresh Windows 0.2.1 | Separate 53-file source packaging; delivery/signature/extraction status belongs to the manifest |
| macOS / Linux 0.2.1 | Build recipes/CI artifacts and dated hardware/headless evidence, not new public release assets or equivalent Windows acceptance |

`release.yml` is a manual, read-only **unsigned diagnostic builder**. It cannot sign, tag,
create drafts or publish. It does not build macOS/Linux release packages. No credentials
or Azure setup are needed in this repository. When separately authorized, the established
CivicCast intake signs the app first and the installer containing it second. See
[PACKAGING.md](PACKAGING.md) for independent run/asset/hash/receipt checks.

## Verified scope and remaining limits

- HTTP create/intake/start/download-token/resume/cancel paths have integration tests.
  This is not a live installed API cutover; the stock CLI `serve` remains synthetic replay-only.
- CLI, HTTP and desktop share the service, not every exposed capability. There are no
  generic `run`, `cancel` or `export` CLI verbs; see [API-CONTRACTS.md](API-CONTRACTS.md).
- Live local/paid/sign-in/research checks for final candidate bytes remain beta-deferred.
  Earlier single-model and subscription probes are dated evidence, not refreshed-candidate proof.
- Neither original nor refreshed signatures/extraction establish interactive installation,
  upgrade, rollback, uninstall, native input/IME/dialogs or GPU behavior.
- macOS/Linux compile/test and historical hardware/headless proofs are scoped in
  [PLATFORM-RUNBOOK.md](PLATFORM-RUNBOOK.md); do not infer current installed/interactive support.
- No tag, release or manual diagnostic workflow dispatch is part of this documentation refresh.
