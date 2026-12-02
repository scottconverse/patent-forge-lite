# PatentForge Lite 0.2.1: three-platform release and source notes

**[Windows x64, Apple Silicon and Linux x64 v0.2.1 are public and stable](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.1).**
Windows has a separately signed app and 53-file installer. Mac is ad-hoc, not Developer ID
signed or notarized; Linux has no package signature. Scott authorized the exact platform
archives as-is without new app tests. Historical v0.1.0 assets and proof remain unchanged.
These current source notes do not rewrite the tag, archives or bundled documentation.
Exact original and refreshed provenance is in [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).

## Unreleased working-tree repair, 2026-11-30

The searchable picker, fail-closed Ollama locality and per-call provider
attribution repair is under validation. It is **not in the published/installed
v0.2.1**, which remains exposed to cloud-backed Ollama through a loopback address
and older first-rung fallback attribution. Local/localhost, a model name or an old
receipt is not proof that confidential invention data stayed on-machine.

The source contracts require positive local Ollama GGUF metadata without remote/
ambiguous markers before each native/equivalent `/v1` generation, zero inference
and no silent fallback on locality refusal, explicit searchable model configuration
and textual Local/Cloud/off-device/Unverified/Replay distinctions. Complete allowed
plans and actual successful checkpoint providers must not be conflated with the
baseline or with a record of every attempted request. Arbitrary proxies and old
history remain stated trust/attribution limits.

No tag, archive, installer, signing receipt, installed app or 53-file proof is
updated or recertified by this source-only work. The old release's freshness check
must reject changed runtime inputs. See [repair status](STATUS.md#unreleased-model-picker-and-locality-repair).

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
The public Windows installer has 53 files, including six offline figures, and is the exact
previously verified documentation-refresh installer. Later source publication corrections
in the manual/API/README do not change their immutable tagged copies inside the installer.
Mac/Linux user docs were pinned at `d814613`; Linux retains its inherited `-candidate`
filename and private-candidate README wording under the stable release. Use the
[current online manual](https://github.com/scottconverse/patent-forge-lite/blob/main/docs/USER-MANUAL.md)
for current download/setup status, not as evidence that any package was rebuilt or recertified.
Use the manifest's release/hash record to identify the public bytes.

## Distribution and signing

| Surface | Status |
| --- | --- |
| Public Windows x64 v0.2.1 | Signed app and installer; direct EXE/checksum and both receipts on the release page |
| Public Apple Silicon v0.2.1 | `patent-forge-lite-0.2.1-macos-arm64.zip`, `.app` ZIP not DMG; ad-hoc, not Developer ID signed or notarized |
| Public Linux x64 v0.2.1 | `patent-forge-lite-0.2.1-linux-x64-candidate.tar.gz`, actual root `patent-forge-lite-0.2.1-linux-x64/`; glibc 2.39+ / Ubuntu 24.04-class |
| Historical v0.1.0 | Original Windows/Mac/Linux assets and dated proof preserved unchanged |
| Original private Windows 0.2.1 | Double-signed app/installer, exact historical 47-file payload; does not contain refreshed docs |
| Documentation-refresh Windows 0.2.1 | Exact 53-file installer now published; the separate private ZIP and original beta remain unchanged |

`release.yml` is a manual, read-only **unsigned diagnostic builder**. It cannot sign, tag,
create drafts or publish. It does not build macOS/Linux release packages. No credentials
or Azure setup are needed in this repository. When separately authorized, the established
CivicCast intake signs the app first and the installer containing it second. See
[PACKAGING.md](PACKAGING.md) for independent run/asset/hash/receipt checks.

## Verified scope and remaining limits

- The exact public installer passed silent host setup and removal, exit **0/0**.
  No app was launched. The pre-existing user-data folder remained present; project contents
  were not read or compared. The [bounded record](evidence/install/2026-11-29-windows-host/summary.md)
  is not a clean-guest or interactive acceptance pass; the Sandbox attempt was inconclusive.
- HTTP create/intake/start/download-token/resume/cancel paths have integration tests.
  This is not a live installed API cutover; the stock CLI `serve` remains synthetic replay-only.
- CLI, HTTP and desktop share the service, not every exposed capability. There are no
  generic `run`, `cancel` or `export` CLI verbs; see [API-CONTRACTS.md](API-CONTRACTS.md).
- Live local/paid/sign-in/research checks for the exact three-platform release bytes remain unverified.
  Earlier single-model and subscription probes are dated evidence, not refreshed-candidate proof.
- Neither original nor refreshed signatures/extraction establish interactive installation,
  upgrade, rollback, uninstall, native input/IME/dialogs or GPU behavior.
- Mac archive extraction/hashes/versions/ad-hoc seal checks passed, **no app launch** or
  Gatekeeper acceptance. Built on macOS 27.2.1; plist/Mach-O floor **13.0** is metadata,
  **not validated runtime support**.
- Linux reuses the exact-tag CI **identical ELF**; its ten-second Xvfb/Mesa/profile proof is
  not a launch test of the new archive. **No fresh clean-desktop test** or interactive pass ran.
  [PLATFORM-RUNBOOK.md](PLATFORM-RUNBOOK.md) keeps historical Mac/Linux proofs separate.
- No tag, release edit, new binary or manual diagnostic dispatch is part of this later documentation update.
