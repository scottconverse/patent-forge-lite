# Build and acceptance evidence

**Historical development log.** Sections below retain the revisions, versions, measurements
and limitations recorded on their dates. “Not run,” unsigned/0.2.0 candidate, HTTP writes
unverified and planned-platform statements are not current status and do not describe the
current three-platform v0.2.2 release.

For current scope use [STATUS.md](STATUS.md), [ACCEPTANCE.md](ACCEPTANCE.md),
[API-CONTRACTS.md](API-CONTRACTS.md) and [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md).
In particular, HTTP writes have integration coverage; the older E4 script measured reads only.
Original versus refreshed 0.2.1 bytes and current interactive/live deferrals are recorded
separately. No historical test count or package hash here is reassigned to a newer commit.
Windows 0.2.2 has a signed app and installer with a verified payload, and after publication it
installed over v0.2.1 on Windows 11 with a matching app hash, valid signature, HKCU 0.2.2 and
correct shortcuts, though no window was launched there; historical v0.2.1 has silent host
setup/removal. Mac v0.2.2 has build/package/ad-hoc seal checks and launched under App
Translocation for 26 seconds, with no Gatekeeper acceptance, Finder double-click or browser
download; Linux v0.2.2 has exact-tag CI identical-ELF proof and ran headless on Mint 22.3 with
no window rendered, with no fresh clean-desktop test of the restaged archive. This current-status
preface does not rewrite the historical development log below or the immutable copies bundled in archives.

## Source-only model-picker/locality integration, 2026-11-30

Uncommitted working tree based on `b91cef6`, **not** a new build of the public
v0.2.1 release. Fixture-only checks used the pinned Rust toolchain, offline/locked
Cargo, two compiler jobs and a bounded process PATH that excluded installed model
CLIs. The 137 source inputs had the same digest before and after the final gates.

| Check | Observed result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo test --workspace --locked --offline -- --test-threads=2` | 428 passed, 0 failed, 2 deliberately ignored live-machine probes. This default-feature build does not compile the `native` module, so the two Setup layout tests are counted only in the native lib row below. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Pass. |
| `cargo test -p pfl-desktop --features native --lib --locked --offline -- --test-threads=2` | 57 passed, 0 ignored, including the two Setup layout tests added 2026-12-01; overlaps workspace unit coverage, not 57 additional distinct tests. |
| `cargo clippy -p pfl-desktop --features native --all-targets --locked --offline -- -D warnings` | Pass. |
| `cargo build -p pfl-desktop --features native --locked --offline` | Windows dev build linked; no launch, signing or executable hand-over. |

The final workspace run includes native/equivalent-OpenAI Ollama refusal and local
success, actual fallback attribution, complete-plan consent, actor/CLI entry points,
stale-list identity, override expiry and unrelated-stage exclusion. Integration also
found research was dropped when replacing the stage-routing service; the fix preserves
it, and the final research-consent test passed across mode and selected-start changes.

Documentation checks and the separate expected stale-release acceptance failure are
recorded in the [verification record](evidence/models/2026-11-30-locality-picker/summary.md).
No real provider, native window, installed data or public artifact was used or replaced.
This proves neither native usability nor an arbitrary local proxy's execution location.
The installed v0.2.1 locality/history defect remains an open release defect; it is fixed in
the separately downloadable 0.2.2. The 2026-11-30 source record below retains its original
baseline and scope.

## Setup layout tests, 2026-12-01

Two headless tests in `crates/pfl-desktop/src/native/mod.rs` (module `setup_layout_tests`) build
the real `Desktop` on `Page::Settings` with 37 listed models inside GPUI's in-memory
`TestPlatform` and read the laid-out bounds back from the drawn frame. No window, GPU, provider,
network or stored data is involved. They need the added
`gpui = { workspace = true, features = ["test-support"] }` dev-dependency in
`crates/pfl-desktop/Cargo.toml`, with its entries in `Cargo.lock`: without the feature
`TestAppContext` and `VisualTestContext::debug_bounds` do not exist. `native` is behind a feature
of `pfl-desktop`, so the workspace row above does not build these two tests; the native lib row
does. `cargo test -p pfl-desktop --features native --lib --locked --offline -- --test-threads=2`
reports 57 passed, 0 failed, 0 ignored, and the workspace command in the table above reports 428
passed, 0 failed, 2 ignored.

| Check | Observed result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo clippy -p pfl-desktop --features native --all-targets --locked --offline -- -D warnings` | Pass. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Pass. |
| `git diff --check` | Pass. |

At 1400x900 and 1120x820 the execution-mode card measures 906 px and 626 px wide, the 330 px
authorization column ends at 1368 px and 1088 px inside the window, and the two picker footer
labels wrap inside the card (856 px and 576 px wide) instead of drawing 1030 px and 1167 px wide
across it. With the card's `.min_w_0()` removed the card measured 2259 px and the authorization
column ended at 2721 px in a 1400 px page, so the test fails without the repair. GPUI's
`TestPlatform` text system gives every glyph 0.6 em, so absolute widths differ from DirectWrite
metrics; the inequalities and the min-content mechanism do not. Rendered text, focus order and
legibility still need a human, which this run did not use.

## Foundation

Base bootstrap: `bb48ae813242bd3ed4403d5da9aeecaf901d80a4`.
Foundation: `164670a5921032d145bc3ff2e05fe6aaceee8cda`.

Selected versions:

- Rust `1.98.1` (`48a229cea`, 2026-09-01), matching the pinned upstream toolchain.
- Official GPUI and gpui_platform source revision
  `2f808b3c2de049ecfdbad0fdb26763cebfcaa3b4`.
- Native targets planned from the start: Windows `x86_64-pc-windows-msvc`,
  macOS `aarch64-apple-darwin`, Linux `x86_64-unknown-linux-gnu`.
- Cargo.lock records the resolved dependency versions; `jobs = 2` bounds native
  build concurrency. Portable tests may use a separately owned jobs=1 slot.

On 2026-11-21, Windows x86_64 with MSVC C++ Build Tools and Windows SDK:

| Check | Result |
| --- | --- |
| `cargo fmt --all` | Passed at foundation. |
| `cargo test -p pfl-domain` | Foundation: 2 passed, compilation 16.31 seconds. Context delta `beba232`: 4 passed, 3.29 seconds. |
| Portable desktop input/state | 14 passed (8 editor, 6 state) before the nine-field context delta; compilation 1m46s. Cached `--locked --offline` rerun confirmed exit 0. |
| Staged whitespace check | Passed. |
| Original root source/prompt license and legal notice retention | SHA-256 byte identity verified against the pinned original. |
| Initial native GPUI dependency/stub check | Completed in 5m06s; cached `--locked` confirmation exited 0 in 2.88 seconds. Prerequisite only, not real-app acceptance. |
| Real integrated native desktop build | Not run yet. |
| GPUI native interaction | Not run, interactive session not authorized. |
| macOS/Linux native builds | Blocked: no native runner activated; no cloud job dispatched. |
| Installed packages, signing, release | Not run and not claimed. |
| Live local or Cloud inference | Not run and not authorized by these tests. |

The initial dependency build is integration-owned, started at
2026-11-21T13:21:34.741Z, and limited to two compiler jobs. Its managed job tree
reached its terminal result. The initial managed notification did not supply an
exit code; a cached foreground check supplied the explicit exit-0 confirmation.
A successful dependency/stub check
does not validate the later real application binary, window behavior, renderer
availability, model quality, packages or installed use.

## Integrated evidence, 2026-11-21 (Windows x86_64 only)

After all four workflows were implemented on top of the storage, workflow and
desktop lanes, and the CLI harness and compatibility API were written, the
following was measured on this machine with the pinned `1.98.1` toolchain,
`--locked --offline`, and `jobs = 2`:

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed (all crates). |
| `cargo test --workspace --locked --offline` | Passed: **96 tests** — domain 8, storage 24, workflow 8 unit + 9 + 1 + 1 + 7 + 5, CLI 6, desktop 24, API 3. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Passed. |
| `cargo clippy -p pfl-desktop --features native --all-targets ...` | Passed. |
| `cargo check -p pfl-desktop --features native --locked --offline` | Passed. Real compile of the native app source. |
| `cargo build -p pfl-desktop --features native --locked --offline` | Passed and linked `target/debug/pfl-desktop.exe` (32.76 MiB). The binary was not launched. |
| Workflows end to end | `pfl-cli pipeline` completes all four workflows in dependency order: 19 stages, 19 recorded provider calls, then reopens the profile with zero further generation. |
| Word export | A `.docx` container is opened back up in tests and its `word/document.xml` contains the saved report text. |
| Provider wire formats | Cloud SSE and Ollama NDJSON are exercised against local mock servers; unauthorized cloud runs make no request at all. |
| Research seam | Supplied references are snapshotted into the run input and reach the prior-art prompt; unauthorized runs query nothing. |
| Setup profiles | Lean refuses a local runtime; Full accepts it. |
| HTTP compatibility | Bearer, both legacy 401 messages, tokenless mode, long-lived query token, and single-use 5-minute download tokens verified. `pfl-cli serve` was exercised as a real process over a seeded profile. |
| CLI hard-kill recovery | Passed in a genuinely fresh process at stage 1 and stage 4, with no repeated checkpoints. |
| CLI shared-profile lock | Passed: a second owner is refused while the first holds the profile; the OS lock releases on hard kill. |
| Prompt identity | All seven feasibility prompts, plus the claims, compliance and application sets, are byte-identical (SHA-256) to the frozen legacy sources. |
| **Live on-machine inference** | **Passed**, 2026-11-21. `pfl-cli live` against the already-running local Ollama at `http://127.0.0.1:11434` with `phi4-mini:latest`, synthetic fixture input only. All four workflows completed in dependency order: **19 stages, 19 real provider calls, 715.5 s**. Saved reports: feasibility 12 212 B, claims 34 678 B, compliance 66 904 B, application 56 040 B. The profile reopened with four versions and zero further generation. No model was downloaded and no independently owned process was started or stopped. An earlier feasibility-only live run (six stages, 189.5 s) is also recorded. |

### What the live runs showed

The model produced coherent, on-topic material — real numbered claims with
broad/medium/narrow independents and dependents, and a full application with
abstract, background, summary, drawings listing, detailed description and an IDS
table. It also **invented prior-art reference numbers** (for example "12345678 /
Temperature Sensor in Coffee Cup") because no research source was configured. That
is precisely the failure mode the embedded disclaimers warn about, and it is why
the output is labelled research material rather than verified prior art. Real
research remains a separate integration.

Still not established by this evidence:

- No native window was launched; keyboard, IME, GPU rendering, dialogs and
  installed behavior remain unverified interactive acceptance. A linked binary is
  a build result, not usability evidence.
- No live **Cloud** inference ran; the adapter is verified against a mock only and
  remains fail-closed without explicit paid authorization.
- macOS and Linux native builds remain unattempted on this machine.
- Packaging, signing, release and the manual CI workflow remain unrun.

## Reproduction

```powershell
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build -p pfl-desktop --features native --locked
```

Do not launch the native binary on an occupied desktop without authorization.
The manual-only workflow defines native build jobs for all three targets; its
existence is not evidence that any job ran or that a hosted runner is available.
Any cloud run retains its explicit runner/cost authorization gate.

## Windows installer, 2026-11-21

First package ever built for this product. **Unsigned** — no signing policy has
been chosen yet, so SmartScreen will warn on first run.

| Fact | Value |
| --- | --- |
| Build command | `cargo build -p pfl-desktop --features native --release --locked` (7m27s) then `iscc packaging\windows\patent-forge-lite.iss` (6.2s) |
| Inno Setup | 6, at `%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe` |
| Artifact | `dist\patent-forge-lite-0.1.0-x64.exe`, 7.15 MB |
| SHA-256 | `10A165F366EAF0FBE18C3C26A938A5C299F9A6960F822F5C6A9E5286EF17DC77` |
| Install scope | Per-user, no elevation: `%LOCALAPPDATA%\Programs\PatentForge Lite` |
| Installed payload | `pfl-desktop.exe` (19.6 MB), docs, all prompt files, Barlow fonts with OFL, brand icon |

Verified on this machine:

1. Silent install (`/VERYSILENT /DIR=...`) exited 0 and wrote the uninstall key
   under `HKCU`.
2. The **installed** binary launched, exposed its accessibility tree (15 nodes) and
   **passed all 26 UI acceptance checks** when the suite was pointed at the
   installed path (`scripts/ui-acceptance.ps1 -Exe ...`).
3. Start-menu shortcut created.
4. Silent uninstall exited 0, removed the install directory and shortcut, and
   **preserved** `%LOCALAPPDATA%\patent-forge-lite` (the user's project history).

Not done: code signing, an upgrade path across versions, macOS/Linux packages.

## GitHub Actions dispatch, 2026-11-21

The manual native workflow was dispatched once and **did not run**: all three jobs
were rejected before starting with

> The job was not started because recent account payments have failed or your
> spending limit needs to be increased.

That is a GitHub billing condition on the account, not a workflow or code failure.
`workflow_dispatch` triggered (run 44949798709), so the definition itself is
reachable; no runner ever executed a compile. macOS and Linux therefore remain
**never compiled**, and the platform row stays open until billing is resolved.
## Cross-platform CI, 2026-11-21

The repository was made public (unblocking GitHub's billing restriction on private
Actions minutes) and the manual native workflow was dispatched:
run [`44950601970`](https://github.com/scottconverse/patent-forge-lite/actions/runs/44950601970).

| Runner | Target | Result | Time |
| --- | --- | --- | --- |
| `windows-latest` | `x86_64-pc-windows-msvc` | passed | 8m51s |
| `macos-15` | `aarch64-apple-darwin` | passed | 6m02s |
| `ubuntu-24.04` | `x86_64-unknown-linux-gnu` | passed | 4m59s |

Each job ran `cargo fmt --all -- --check`, `cargo test --workspace --locked`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`, and
`cargo build -p pfl-desktop --features native --locked` for its own target. All
three passed on the first attempt, so the code compiles and its tests pass on
macOS arm64 and Linux x86_64 — previously never compiled at all.

What this still does not establish: no installed package, no launched window and no
interactive behaviour on macOS or Linux. Those remain separate acceptance steps.

### History scrub and a residual exposure

The public repository history was rewritten before publishing to remove the
screenshots committed by mistake on 2026-11-21 (including a full-desktop capture
showing unrelated windows and personal folder names). `filter-branch` plus a full
`gc --prune=now` removed them from every ref; a fresh clone of the public remote
contains only `assets/brand/app-256.png`.

Residual and unresolved: GitHub still serves the pre-rewrite commit
`423c2ead695099ba96807a5ec697a960cdde4cd4` by its ID, and that tree still contains
`session-screen.png` and the early `shots/*.png`. Unreachable objects are not
immediately garbage-collected and no API is exposed for forcing it. The SHA was
never published or linked, so the practical exposure is low, but it is not zero.
Options: ask GitHub Support to purge unreachable objects, or delete and recreate
the repository (same name and URL, clean object store, empty Actions history).
## Release v0.1.0, 2026-11-21

Tags and publishes through `.github/workflows/release.yml` (run 44953930049).

| Asset | Size | State |
| --- | --- | --- |
| `patent-forge-lite-v0.1.0-linux-x64.tar.gz` | 16.44 MB | Published, unsigned; sha256 sidecar verified against the download |
| `patent-forge-lite-v0.1.0-macos-arm64.zip` | 7.74 MB | Published, unsigned; contains a real Mach-O arm64 `pfl-desktop` (magic `cf fa ed fe`) |
| Windows installer | — | **Not published**: the repository has no Azure secrets yet, and the pipeline refuses to publish an unsigned Windows installer |

Both artifacts were downloaded again from the public release and inspected: the Linux tarball
carries the binary, docs, all prompt files, Barlow fonts, the `.desktop` entry and notices; the
macOS zip is a well-formed `.app` bundle. CI: fmt, tests, clippy and the native build pass on all
three runners; the macOS and Linux jobs each produced their package in CI.

Landing page: https://scottconverse.github.io/patent-forge-lite/ (GitHub Pages, `main:/docs`).

Remaining gate: signing the Windows installer requires `AZURE_CLIENT_ID`, `AZURE_TENANT_ID` and
`AZURE_CLIENT_SECRET` in this repository, mirroring the CivicCast pipeline (account
`scottconverse-signing`, profile `ScottConversePublic`, endpoint `wcus.codesigning.azure.net`).
With those present the Windows job builds, signs, verifies and the publish step attaches the
installer to the existing v0.1.0 release.
## Windows signing, 2026-11-21 (Azure Trusted Signing)

Signed through `scottconverse/civiccast` -> `.github/workflows/sign-native-installer.yml`,
per the one full signing procedure. Two runs, one per file, in the required order (app binary
first, then a rebuilt installer that contains it).

| File | Unsigned SHA-256 | Signed SHA-256 | Run |
| --- | --- | --- | --- |
| `pfl-desktop.exe` (application) | `9738f5d7…ee423` | `7abf0c77…b8a71` | [44965745433](https://github.com/scottconverse/civiccast/actions/runs/44965745433) |
| `patent-forge-lite-0.1.0-x64.exe` (installer) | `3cdcdcfa…991f2` | `84da4443…a194edbb` | [44966583618](https://github.com/scottconverse/civiccast/actions/runs/44966583618) |

Both: `Status: Valid`, signer `CN=Scott Converse, O=Scott Converse, L=Longmont, S=co, C=US`,
issuer `Microsoft ID Verified CS EOC CA 03`, RFC3161 timestamp from `Microsoft Public RSA Time
Stamping Authority`, and each file's SHA-256 equals `signed_sha256` in its receipt.

The installer was rebuilt only after `target\release\pfl-desktop.exe` was replaced with the signed
binary, so it embeds the signed executable. Proven by installing it: the installed
`pfl-desktop.exe` hashes to `7abf0c77…b8a71` and its signature status is `Valid`. Uninstall
removed the application and preserved the profile.

Draft intake releases created in civiccast, left as drafts and never published:

- `patentforgelite-intake-9738f5d7-20261121-171547` (app)
- `patentforgelite-intake-3cdcdcfa-20261121-172604` (installer)

Published asset: `patent-forge-lite-0.1.0-x64.exe` (7.86 MB) plus `.sha256` on the v0.1.0
release, re-downloaded and re-verified after upload.

One process note, recorded because it happened: the first run used an earlier helper script that
failed to locate the run it had dispatched and stopped. It had already dispatched a successful
run; that run was recovered from the run list and verified (never re-dispatched). The full
procedure's script replaced it for the installer and printed `SIGNED OK`.
## Increment A (candidate, 2026-11-21) — not published

Scope: make the product truthful and dependable. No release was tagged, no artifact was replaced.

### Code changes

- **Recorded data declaration.** `Authorization` gains `real_data` (serde-defaulted, so pre-change
  snapshots still deserialize). Every run now requires one of two recorded declarations; replay
  refuses a real-invention declaration because recorded output is synthetic by construction.
  The desktop offers both declarations and records the chosen one in the immutable run input.
- **Loopback enforcement.** `OllamaProvider::new` rejects any non-loopback endpoint, so a remote
  runtime cannot be presented as on-machine inference. `is_on_machine()` is now a pure helper,
  not a label applied after the fact.
- **Truncated outcomes.** Both providers must see a terminal frame (`done` / `message_stop`).
  A stream that ends early returns a dedicated `Incomplete` error, which the service records as
  `RunOutcome::Truncated` — never `Completed`. Truncated runs are resumable.
- **Compliance label.** The stage prompt no longer calls the feasibility analysis a
  "Specification", and the Analysis page states that the review does not examine a drafted
  specification.

### Evidence

| Check | Result |
| --- | --- |
| `cargo test --workspace` | **111 passed** (was 104; +5 consent, +2 provider) |
| `cargo fmt --check`, `clippy -D warnings` | clean |
| New: consent rules (`tests/consent.rs`) | no declaration refused; replay+real refused; synthetic accepted and recorded |
| New: old-snapshot compatibility | an `Authorization` JSON without `real_data` parses, field defaults false |
| New: fragmented chunks | a UTF-8 character split across chunks reassembles (`café 🧪`) |
| New: missing terminal frame | `Incomplete`, not a completed result; cloud fixture needed its `message_stop` added — the rule caught a real gap in the fixture |
| Loopback via CLI | `pfl-cli live --endpoint http://192.0.2.10:11434` → refused with the policy message; a loopback endpoint passes policy and fails later on connection |
| Installed-build UI acceptance | candidate installed to `%LOCALAPPDATA%\Programs\PatentForge Lite`, **28 checks passed** via `ui-acceptance.ps1 -Exe <installed>` |
| Candidate installer | `dist\patent-forge-lite-0.1.0-x64.exe`, 7.47 MB, SHA-256 `b08c68dabbde0e7f2886583b590947aa123b438f0ba8d28d19134e342c5c840d`, **unsigned** |

Not done in this increment: reference lineage, application-revision review, rendered HTML, IDS
assembly (Increment B); Cloud UI; macOS/Linux installed acceptance (those platforms are now
described as artifacts only).
## Increment A — audit fixes (candidate 2, 2026-11-21)

The first Increment A candidate was audited and **not signed or published**. The audit found:

1. **Blocker — real-invention analysis still failed.** The desktop and service accepted the
   acknowledgement, but `OllamaProvider::generate` and `CloudProvider::generate` still required
   `synthetic_data`, so every real-declared run was refused at the adapter. The desktop Resume
   button had the same requirement. The positive "real-data" test named above actually exercised
   synthetic replay.
2. **Critical — output limits looked like success.** Both adapters checked that a terminal frame
   arrived but ignored *why* generation stopped, so a `length` / `max_tokens` stop could be saved
   as a completed stage.
3. **Major — the UI harness was destructive.** It stopped every `pfl-desktop` process and replaced
   the operator's real profile database.

Fixes in this candidate:

- Live adapters require a *recorded data declaration* (synthetic or real) instead of requiring
  synthetic; replay still refuses real data. The desktop Resume guard accepts either declaration.
- Completion now requires a natural stop: `length`, `max_tokens` and `max_output_tokens` produce
  `Error::Incomplete` → `RunOutcome::Truncated`, never `Completed`.
- `scripts/ui-acceptance.ps1` seeds and runs against a throwaway `LOCALAPPDATA`, refuses to run if
  another instance is live instead of killing it, stops only the process it launched, and asserts
  the real profile's timestamp is unchanged.

Evidence (candidate `fb8db64a…510246`, unsigned, unpublished):

| Check | Result |
| --- | --- |
| `cargo test --workspace` | **115 passed**, exit 0, no failing suite |
| Real-invention Local run, loopback Ollama mock | `Completed`, `real_data = true` recorded, report contains the mock text |
| Truncated stream (no terminal frame) | `RunOutcome::Truncated`, no report |
| Output limit (`done_reason: "length"`) | `RunOutcome::Truncated`, no report |
| Installed-build UI acceptance, isolated profile | **31 passed**, including "the operator's real profile was not modified" |
| Real profile before/after | identical length and timestamp across harness runs |

Still held: no signing run, no publication, no Increment B.
## Increment A — recheck fixes (candidate 3, 2026-11-21)

The recheck accepted the Local fix but held the release for four reasons. All are now closed.

| Finding | Fix |
| --- | --- |
| Harness could recursively delete a caller-supplied `-ProfileRoot` | The harness creates its own directory, refuses an existing one outright, and only deletes a directory it created (`$ownsProfileRoot`). Verified: an existing directory is refused and survives. |
| Running-instance check logged a failure but continued | It now throws before seeding or launching, so it cannot drive another window. Verified: with a foreign instance live, the harness aborts and that process survives untouched. |
| Completion accepted unsupported stop reasons | Replaced the denylist with per-provider **allowlists**: Ollama completes only on `stop`; Cloud only on `end_turn` / `stop_sequence`. An absent reason, a limit, `tool_use`, `pause_turn` or any unknown value is `Incomplete` → `Truncated`. |
| Run could be both synthetic and real; Cloud widened to real data | Exactly one declaration is required (service and local adapter); Cloud requires synthetic data, so real-invention data is **Local-only**. `real_data + paid_provider` on Cloud is refused with an explicit message. |

The stricter stop rule immediately found three fixtures that had been passing without a stop reason
(two in `tests/providers.rs`, one in `tests/run_outcomes.rs`); all now carry `done_reason: "stop"` /
`stop_reason: "end_turn"`.

Evidence (candidate `f2c0ddeb…aa475`, unsigned, unpublished):

| Check | Result |
| --- | --- |
| `cargo test --workspace` | **117 passed**, exit 0 |
| fmt / clippy `-D warnings` | clean |
| Real-declared Local run (loopback mock) | `Completed`, `real_data` recorded |
| Missing terminal frame / `length` stop | `Truncated`, no report |
| Unsupported reasons (`tool_use`, `pause_turn`, unknown) | `Truncated` |
| Both declarations | refused: "exactly one data declaration" |
| Real data + Cloud | refused: "local-only" |
| Harness safety | existing `-ProfileRoot` refused and preserved; foreign instance aborts and survives |
| Installed acceptance, owned temp profile | **31 passed**, real profile untouched |

Still held: no signing, no publication, no Increment B.
## Item 1 closure: audit defects + installed Local proof (2026-11-21)

Closed the four remaining audit defects and produced the installed-app evidence the audit asked for.

### Fixes

- **Cloud stream integrity.** A malformed SSE frame is now a provider error instead of a frame to
  skip, and bytes left in the buffer at EOF (a stream cut mid-frame) are `Incomplete`. Previously
  either could silently drop text or a stop reason.
- **Version-correct Compliance resume.** Locked in by a regression test that interrupts a
  compliance attempt, records a *newer* claims set with distinguishable text, then resumes:
  every resumed prompt contains the claims version the run recorded and none contains the newer
  one. The stored upstream was already the source of truth; the test now prevents drift.
- **PID-bound UI automation.** `Get-Window` matches `ProcessId == the launched process`, so a
  second window with the same title can never be driven. The single-instance check aborts before
  launch.
- **Cleanup on error.** A `trap` plus an explicit `Clear-Harness` restores the environment, stops
  only the launched process, and removes only a directory the harness created — including when a
  check throws.

### Installed proof (real provider path, loopback mock)

`scripts/installed-local-proof.ps1` drives the **installed** application through UI Automation
against `scripts/mock-ollama.ps1` on loopback. No model is contacted, no paid provider is used.

| Check | Result |
| --- | --- |
| Real-invention declaration starts a Local run | **Completed, 6 of 6, version 5** |
| Stream cut after two stages | **Displayed as Truncated, 2 of 6, version 6** |
| Same run resumed | **Completed, 6 of 6, version 6** |
| Completed stages are not repeated | first run **6** requests, truncated **3**, resume **4** (exactly the 4 remaining) |

Evidence: `installed-local-proof.json` (exe hash, port, request counts, per-check results) plus
screenshots, written to a temporary evidence directory.

Installed candidate: `dist\patent-forge-lite-0.1.0-x64.exe`, SHA-256
`624f731cea661176ae9989bbba6234ee633af3d8b49314e0c151307b340c7f37`, unsigned, unpublished.
UI acceptance 31/31 and `cargo test --workspace` green on the same revision.
## Item 2 (engine): reference lineage, deterministic IDS, opt-in research (2026-11-21)

### Reference lineage

`PriorArtItem` is now a structured record — reference, title, source, publication number, filing
and grant dates, assignee, CPC, URL, relevance and a `verified` flag — every field serde-defaulted
so pre-change snapshots still deserialize.

The lineage defect is fixed at its root: `prior_art()` was a stub returning `Vec::new()`. It now
harvests the reference set recorded by the most recent completed feasibility run, so every
dependent workflow inherits exactly the set the operator supplied, and a resume cannot re-query or
drift.

`tests/reference_lineage.rs` proves a supplied two-record set reaches claims, compliance and
application unchanged, and that the generated Information Disclosure Statement lists exactly those
two records with title, dates, assignee, CPC, source and verification status.

### Deterministic IDS

The IDS is assembled only from recorded records (`report::ids_table`), never from model prose. The
rendered table now carries the structured columns, and an empty set still says so explicitly.

### Opt-in live research

`HttpResearchSource` implements one documented contract (`GET {endpoint}?q=&limit=`, optional
bearer key, JSON array) so a provider adapter or local proxy can sit behind it. It is opt-in: only
consulted when the run authorizes research and an endpoint is configured.

`tests/research_http.rs` verifies, against a loopback mock: retrieved records are structured and
marked verified; an empty array is a successful search that found nothing; a malformed body and an
HTTP 503 are errors; an invalid endpoint is refused before any request. No external network, no key,
no cost.

`Settings` gained `research_endpoint` (serde-defaulted, migration sets `None`).

Still to do for Item 2: desktop entry for manual references and the research endpoint, and a real
provider adapter chosen with Scott (API key/terms decision).
## Item 2 (entry points): CLI manual references and opt-in research (2026-11-21)

`pfl-cli pipeline|live` now accept `--references <json>` and `--research-endpoint <url>`.

- A reference file is parsed strictly: a malformed file is refused, never treated as an empty set
  (three unit tests).
- The set is passed to the feasibility run via `start_workflow_with_prior_art`, so every downstream
  workflow inherits it.
- When an endpoint is given, the service is built with `HttpResearchSource` and research is
  authorized for the run; settings record the endpoint.

Verified by a real pipeline run with two manual records: all four workflows completed (19 stages)
and the generated application report contains both records in the IDS with title, dates, assignee,
CPC, source and `Verified` status.

Still open for Item 2: a desktop entry point for references and the research endpoint, and choice of
a real provider (needs Scott's decision on provider and API access).
## Item 3 (engine start): versioned document revisions (2026-11-21)

Generation runs stay immutable. Edits are now separate, ordered revision records that anchor the
run they were edited from.

- `DocumentKind` (claims, application) and `DocumentRevision` (id, project, kind, version,
  `base_run_id`, text, note, created) in the domain, with `RevisionId`.
- SQLite table `document_revisions`, unique per `(project, kind, version)`; the service assigns the
  next version, so versioning is per document kind.
- `WorkflowService::{save_revision, revisions, revision}`. A revision may only anchor a run of the
  same project *and* the same document kind.
- Compliance can now run against **selected revisions**:
  `start_workflow_with_selection` records `claims_revision_id` / `specification_revision_id` in the
  immutable upstream snapshot and uses their text instead of the latest runs. The compliance prompt
  names the revisions under review.

Evidence: `tests/revisions.rs` (3 tests) proves version ordering, retrieval, that edits never mutate
the generation run, that application revisions are a separate series, that a mismatched anchor is
refused, and that a compliance run started with selections carries exactly the selected texts and
ids and completes.

129 workspace tests pass; fmt and clippy clean.

Still open for Item 3: desktop editing UI, targeted regeneration, revision comparison/history view,
revision-aware exports (package), and revision selection in the CLI/API.
## Item 3: deterministic claim-structure checks (2026-11-21)

`pfl_workflow::claims::validate` parses a claim set and checks structure offline: duplicate and
missing numbering, claims out of order, self-reference, reference to a nonexistent claim, forward
reference from a dependent claim, a dependent claim with no parent, and range/list references
(`claims 1-3`, `claims 2 and 4`). Issues carry a severity and the claim they belong to; the module
is deterministic and spends no provider call.

Independent claims that reference an earlier claim are accepted — that pattern is legitimate
("A method using the container of claim 1") and flagging it produced false positives, which the
tests caught.

Eight unit tests cover the clean case, duplicates and gaps, forward references, missing targets,
self-reference, ranges and lists, and empty/unnumbered text.

134 workspace tests pass; fmt and clippy clean.

Still open for Item 3: CLI/desktop surfacing of the check, revision comparison, targeted
regeneration, revision-aware export package.
## Item 3: revision-aware export package (2026-11-21)

`pfl_workflow::package::build_package` assembles a handoff package from **stored revisions**:
`claims.md` and `application.md` (each naming its revision id, version and base run), a
`references.csv` inventory with correct quoting, `compliance-findings.md` when a review was run, and
a `manifest.json` recording every file's SHA-256 and size plus the revision ids/versions and the
reference count.

Nothing is regenerated: the package describes exactly the revisions selected, and a slot holding the
wrong document kind, or an empty selection, is refused.

Five unit tests: file set and manifest hashes, CSV quoting of commas and quotes, findings inclusion
only when supplied, empty selection refused, wrong-kind slot refused.

141 workspace tests pass; fmt and clippy clean.
## Item 3: CLI surfaces for validation and packaging (2026-11-21)

`pfl-cli validate-claims --file <path>` prints the deterministic structural report as JSON and exits
non-zero when the set contains errors, so it can gate a pipeline.

`pfl-cli package --workspace <ws> --out <dir> [--claims <id>] [--application <id>]` writes the
handoff package from the stored revisions, using the reference set and compliance findings already
recorded for the project.

Verified by real runs: a well-formed set reports no issues and exits 0; a broken set reports three
structural errors and exits 1; `package` on a workspace with no revisions refuses with
"at least one selected revision" (correct — the pipeline creates runs, not edits). Creating a
revision still requires the library API; a CLI/desktop edit command is the next step, and until it
exists the successful package path is covered by `package::tests` rather than an end-to-end run.
## Item 3: the edit → validate → package chain is runnable (2026-11-21)

`pfl-cli save-revision --workspace <ws> --kind claims|application --from-run <id> --file <md>
[--note <text>]` stores an edited document as the next numbered revision of the project.

Verified as one real chain, not three commands:

1. `pipeline` created all four runs (19 stages).
2. The claims text was edited into a 3-claim set; `validate-claims` reported no issues.
3. `save-revision` returned revision `2c4cfc1f…`, version 1, anchored to claims run
   `cadbeac0…`.
4. `package --claims <id>` wrote `claims.md`, `references.csv`, `compliance-findings.md` and
   `manifest.json`; the manifest names that revision id and version 1.

The package's `compliance-findings.md` is the project's saved compliance report, and
`references` is 0 because this pipeline run supplied none — both correct for this input.

Gate with real exit codes: build 0, fmt 0, clippy -D warnings 0, workspace tests 0.
## Item 4 (start): loopback model discovery (2026-11-21)

`pfl_workflow::list_local_models(endpoint)` reads an on-machine Ollama's `GET /api/tags`
catalogue: loopback only, read-only, no inference, no runtime start or install. Names are sorted and
deduplicated. A remote endpoint is refused before any request.

Four tests against a loopback mock: sorted/deduplicated listing, empty catalogue as a successful
read, malformed body as an error, remote endpoint refused.

The `pfl-cli models` command was drafted and **reverted** this round: its allowlist edit did not
apply and clippy flagged the unused dispatch, so the CLI surface is not shipped. The library
function and its tests are.
## Item 4: usage records (2026-11-21)

`pfl_workflow::usage_summary(run)` sums checkpoint usage while keeping unknown values distinct
from zero (`input_unknown` / `output_unknown` counts).

`pfl-cli usage --workspace <ws>` prints one row per run: version, workflow, outcome, token totals and
the unknown counts.

Verified on a real workspace: replay runs report `0` tokens with `6/4/4/5` unknown per workflow —
which is honest, because recorded replay reports no token counts. A provider that does report usage
shows real totals there.

Gate with real exit codes: build 0, fmt 0, clippy 0, tests 0.
## Cross-platform CI (2026-11-21)

`native-manual.yml` on `d9ff138`: Windows x64, macOS arm64, Linux x86_64 — all **success**.
Acceptance record updated to this revision: model discovery and usage records now recorded as
passing with their evidence class; Cloud selection and cost confirmation remain open.
## Item 4: cost estimation with a stated basis (2026-11-21)

`pfl_workflow::cost` prices recorded usage at **operator-supplied** rates. It never invents a price:
`Pricing` carries the two rates, and an `Estimate` carries the token counts plus a `basis()` string so
a confirmation can state how the figure was produced.

If any stage's usage is unknown the estimate is `None` — unknown, not `0.0`, because a partial total
understates a bill and zero reads as free. A genuinely zero run with no unknowns still yields a real
`0.0`.

Three unit tests: known usage priced from the supplied rates, unknown usage yielding no estimate,
and zero-with-no-unknowns being a real zero.
## Cross-platform CI (2026-11-21)

`native-manual.yml` on `e980d0f`: Windows x64, macOS arm64, Linux x86_64 — all **success**.
Acceptance record moved to this revision with the cost estimator recorded as passing and the Cloud
selection UI still marked not implemented.
## Item 1 closure: Cloud split-UTF8 defect (2026-11-21)

The Cloud SSE loop buffered decoded text (`pending: String`, `push_str(from_utf8_lossy(&bytes))`), so a
multi-byte character split across two network chunks became U+FFFD. Only the Local NDJSON path had
been byte-buffered.

Fixed: `pending` is a `Vec<u8>`, a new `take_sse_line` extracts bytes up to the newline, and the line
is decoded as a whole with `String::from_utf8`. Invalid UTF-8 is now an error rather than a silent
replacement, and the mid-frame check inspects bytes.

Three tests: the old per-chunk lossy decode is shown to corrupt the character (the defect), split
UTF-8 through `take_sse_line` reassembles as `café 🧪`, and invalid UTF-8 is rejected.

151 workspace tests pass; fmt and clippy clean.
## Licence reconciliation (2026-11-21)

Decision 3: the application is MIT (LICENSE, commit 42fe5e9); prompt templates stay CC BY-SA 4.0 under LICENSE-PROMPTS. The workspace metadata key that said no licence had been selected is removed and replaced with license = MIT. cargo metadata reports license MIT for the workspace, so the metadata no longer contradicts the file.


## Phase A (A2/A3 plumbing, 2026-11-21)

The session actor gained a Cloud mode and an in-memory key. Selecting Cloud builds no provider until a key exists; configuring without one is refused with a message naming the key, and no provider call occurs. A Cloud run requires explicit paid approval; without it the start is refused before any provider work. The key is held only in the actor for the session and is never written to settings, snapshots, events or exports. Two session tests prove both refusals with a provider call count of zero.


## Phase A (A7 Lean profile, 2026-11-21)

A Lean installation refuses Local with the message naming the profile, and does not refuse Cloud: a Lean Cloud run starts, fails at the loopback provider with 503, and is recorded as Failed rather than being stopped by the profile gate. Two tests in consent.rs, using a loopback endpoint that always answers 503 so no real Cloud host is contacted.


## Phase A (A4 cost confirmation text, 2026-11-21)

confirmation_text produces the statement a consent screen shows before a paid run. A run's usage cannot be known in advance, so it states that the cost is unknown until the run reports usage, together with the rates that will be applied; with no configured rates it says only that the cost is unknown. Neither form invents a currency figure. Two tests assert this, including that no dollar sign appears.


## Phase A (A3 masked field support, 2026-11-21)

TextInput gained a masked mode for the Cloud key field. The mask replaces every byte with an asterisk while preserving byte length exactly, so cursor and selection offsets do not move; newlines are kept so wrapping is unchanged. Two tests assert offset preservation, that the secret is not painted, and newline handling. The field is not yet placed on the Setup page.


## Phase A (A3/A4 Cloud UI, 2026-11-21)

The Setup page now carries a Cloud section: a masked session-only key field, a Cloud model field, the honest cost statement from confirmation_text, a Configure Cloud button that sends the key to the session actor and configures the mode, and a per-run paid approval control. The run start refuses without that approval, so declining sends nothing. The UI harness checks the key field and the approval control (33 checks). The cost sentence is plain text that the accessibility tree does not expose, so it is covered by unit tests rather than an automation check.


## Phase A (A6 no fallback, 2026-11-21)

A failed Cloud call makes exactly one request (mock counter) and records no checkpoint; the service holds one provider, so there is no second destination to fall back to and the test asserts the count is 1 rather than 6.

A loopback-only verification hook (PFL_CLOUD_ENDPOINT) was added so installed acceptance can stand a local mock in for the Cloud host and count requests without spending. A non-loopback value is refused at provider construction, so the variable cannot redirect a real key off the machine.


## Phase A (A5 proof scaffolding, 2026-11-21)

scripts/mock-cloud.ps1 serves a valid SSE stream on loopback and logs every request; scripts/installed-cloud-consent.ps1 drives the app to configure Cloud, decline, then approve. The decline half currently reports zero requests, but the run is not yet trustworthy: two probes showed the Cloud fields intermittently absent from the automation tree and the configure reply not observed, so the approve half is unproven. A5 stays open until the script waits for elements, confirms the Configured reply, and both halves pass repeatedly.


## Phase A (A5 diagnosis, 2026-11-21)

The Cloud acceptance script exposed two real defects, both now understood. First, configuring Cloud from the UI sent the key and the mode as two separate requests and the mode was observed as unset at start. Second, the UI send() helper discards the reply, so Reply::Configured never reached the view and the mode stayed None even when the actor had configured it. The actor now has one atomic ConfigureCloud request that installs the key and configures the mode together. Applying the reply in the view is still outstanding; the first attempt did not compile and was reverted rather than left broken. A5 therefore remains open, and the proof script is recorded as not passing.


## Phase A (A5 root cause, 2026-11-21)

Geometry, not timing, explains why the Cloud configure never fired. At the default window size the Setup page renders the Cloud card below the viewport: the 'Configure Cloud with this key' button reports a rectangle at y=1260 while the window rectangle ends at y=1227. An Invoke on an element outside the window does nothing, which is why the notice never changed and the mode stayed unset. The Setup content area does scroll (main-content carries overflow_y_scroll), so a user can reach the card; the automation did not scroll, which is a harness defect rather than a product one. The earlier 'pass (33 checks)' row was wrong -- those checks asserted presence in the automation tree, not reachability -- and is corrected to partial.


## Phase A (A5 partial progress, 2026-11-21)

Scrolling the Setup content area with a real mouse wheel clears the clipping problem: the Cloud card is reached and 'Execution mode configured' is now observed, so the mode really is set. Two checks still fail: the Start invoke on the Analysis page does not change the status notice, and no provider request is seen, so the decline and approve halves remain unproven. A5 stays open.


## Phase A (A5 rebuilt proof, 2026-11-21)

scripts/cloud-consent-proof.ps1 replaces the patched harness with helpers copied from ui-acceptance: name-first resolution, wait-for-window, wheel scrolling. It proves Cloud configures against the loopback endpoint (the Configured notice is observed), that synthetic data is declared and that paid approval can be granted. The Start invoke still does not fire, so the decline and approve halves remain vacuous: zero requests is a zero of not starting. A5 stays open.


## Phase A (A5 diagnosis: Start control resolution, 2026-11-21)

A direct tree dump of the Analysis page showed no Start control at all until a workflow tab is selected; adding the tab click made the control resolvable. It still does not fire: the resolved element has no InvokePattern, and the focus fallback fails with 'Target element cannot receive focus'. The installed decline/approve pair is therefore still unproven. Session-level tests already prove both refusals with zero provider calls; the remaining gap is purely automation of the same path through the window.


## Phase A (A5: keyboard start added, proof still blocked, 2026-11-21)

Added a Ctrl+Enter binding (StartRun) so starting a workflow has a pointer-free path; the Start div exposes no InvokePattern, so this is an accessibility improvement in its own right. Driving the proof by that key did not change the status notice either, so the installed decline/approve pair remains unproven and A5 stays open. The proof script was reverted to its committed state rather than left half-edited.


## Phase A (A5 status, 2026-11-21)

The installed decline/approve pair is recorded as blocked on automation, not as passing. Evidence by layer: session tests prove a declined Cloud run is refused with zero provider calls; engine tests prove one request and no fallback; UI automation proves Cloud configures, synthetic data is declared and paid approval can be granted. What cannot be automated is activating Start: the control is a div with role Button but no InvokePattern, and a Ctrl+Enter binding added for the purpose did not fire under UIA-driven focus. A manual click-path checklist is left for this one step: configure Cloud, decline, confirm zero requests, approve, confirm the run proceeds.


## Phase B (B6 revisions list, 2026-11-21)

pfl-cli revisions prints every stored revision for a workspace with its kind, id, version, base run, note and creation time. Verified end to end: pipeline created a claims run, save-revision stored version 1 against it, and revisions listed exactly that record.


## Phase B (B2 diff engine, 2026-11-21)

pfl_workflow::diff computes a deterministic line diff between two revision texts using a longest-common-subsequence table, with added/removed counts and a compact render for the CLI or a review screen. Six tests: identical texts (no phantom line from a trailing newline), insertion, deletion, replacement, determinism of both the structure and the rendering, and empty inputs. No timestamps or hashing, so the same two texts always produce the same output.


## Phase B (B4 revision HTML export, 2026-11-21)

The package now emits claims.html and application.html alongside the markdown, each escaping the revision text into a pre block and naming the revision id and version. A test asserts escaping (angle brackets, ampersand, quotes), that raw markup cannot leak, that re-exporting the same revision produces identical bytes, and that the manifest carries the html file hash.


## Phase B (B4 revision Word export, 2026-11-21)

claims.docx and application.docx join the package, built from the revision text with the same heading mapping as the run exporter and titled with kind, version and revision id. A test asserts the file is a real docx container (PK zip magic, over 1 KB) and that the manifest names it.


## Phase B (B5 semantics + invariant, 2026-11-21)

docs/REGENERATION.md fixes the contract: a regeneration derives a new run from the base snapshot, records lineage, and never mutates the base run or consumes revisions; section scope re-runs named stages and carries the rest over from committed checkpoints. A test pins the whole-run half: rerun yields a new id, the next version, rerun_of set, and the base run's checkpoints, report and version are byte-identical afterwards; the revision survives unchanged.


## Phase B (B5 stage hook, 2026-11-21)

regenerable_stages lists the committed checkpoints of a terminal run, so a section selection can only name stages the base run actually produced; a running run is refused. Tested against a completed feasibility run and against a run still in progress.


## Phase B (B5 plan validation, 2026-11-21)

plan_regeneration validates a section selection against a completed run: an empty selection is refused, a stage the base never produced is refused (probed with a claims stage against a feasibility run), and a valid selection is returned in the base run's own order with duplicates removed, so the plan is deterministic. Execution with carried-over checkpoints is still to build.


## Coverage matrix added (2026-11-21)

docs/ACCEPTANCE.md now carries a directive-wide matrix: every A–G item with its status and the evidence class that proves it, or the concrete gap. Blocked rows name their blocker (automation for A5, authorization for E2, hardware for F3).


## Phase C (C1 PatentsView adapter, 2026-11-21)

PatentsViewSource posts the documented query to the official search endpoint with X-Api-Key, requests only id, title, date and assignee, and maps records to verified PriorArtItems. A record with neither id nor title is dropped rather than invented; a 403 or malformed body is an error, never an empty result; an empty key is refused at construction. Three tests against a loopback mock; no live query was made and none is claimed.


## Phase C (C2 opt-in research wired into a run, 2026-11-21)

With a PatentsView source attached, a run that authorizes research performs exactly one query and records the verified reference in its immutable input; a run without opt-in performs none. The test also exposed a real defect: a fresh feasibility run inherited the reference set of the previous feasibility run, attaching references the operator never chose for that run. upstream() now attaches prior art only for dependent workflows. A failed query fails the run rather than completing with an empty set.


## Phase C (C5 desktop research entry, 2026-11-21)

Setup now carries a masked PatentsView key field, a Configure control that builds the research source in the session actor, and a per-run Use PatentsView research toggle that sets the run's research authorization. The key is session-only, and a loopback override (PFL_RESEARCH_ENDPOINT) is refused for anything but loopback so a real key cannot be redirected. UI harness still passes 33 checks. No live query is claimed.


## Phase B (B2 diff CLI, 2026-11-21)

pfl-cli diff --workspace --a --b renders the deterministic diff between two stored revisions, with added/removed counts, and refuses revisions from different projects. Verified end to end: two revisions saved against the claims run, then diffed, producing exactly one removal and two additions.


## Phase F (F5 Cloud documentation agreement, 2026-11-21)

Phase A made Cloud selectable in the desktop, which made the README and manual statements that it is unavailable wrong. Both now describe the session-only key, the per-run paid approval and the unknown-until-usage cost line, and the Lean profile is recorded as usable for Cloud and replay. This is the documentation-agreement work F5 requires, applied to the one claim the code had already invalidated.


## Phase F (F5 research documentation, 2026-11-21)

The manual still said research was disabled and live retrieval was only a seam. It now describes PatentsView with a session-only key and per-run opt-in, states that a failed query is an error rather than an empty result, and records plainly that no live query has been verified from this build.


## Button automation investigated (2026-11-21)

The premise was wrong. With a native build the Start control is exposed as ControlType.Button with InvokePattern, and installed-local-proof.ps1 invokes it successfully five times (5/5 pass). The earlier 'no InvokePattern' and 'cannot receive focus' findings came from a non-native stub binary that a workspace test had written over the native build; the stub exits immediately with 'requires a native build'. A guard was added to the Cloud proof, and the trap is recorded in HANDOFF. A5 is therefore partial, not blocked on the UI toolkit: the Cloud decline script itself still needs fixing.


## Phase A (A5 closed, 2026-11-21)

The Cloud consent proof now passes 7/7, twice in a row, against the native build and a loopback mock: Cloud configures with a session-only key, declining sends zero requests and names the missing paid approval, granting approval lets the run reach the provider (6 requests for the feasibility run) and complete.

Four script defects had to be fixed, none of them product defects: the stub-binary guard launched a window instead of probing with an invalid page; nav buttons expose no InvokePattern and need a foregrounded coordinate click; Invoke and clicks both do nothing on an element outside the window, so every action now scrolls it into view; and the completion check read the status bar instead of the run summary. The earlier 'no InvokePattern' diagnosis was wrong -- a workspace build had overwritten the native binary with a stub.


## Corrections after review (2026-11-21)

Three corrections, all accepted. (1) The acceptance row for Cloud selection was wrong in the opposite direction: the content area scrolls (overflow_y_scroll), so the card is below the fold, not unreachable, and its y=1260 measurement was stale. The row now records pass, with the scrolling stated. (2) Repetition was unverifiable because results went to a temp folder; the proof now writes its JSON and request log into docs/evidence/cloud-consent/<timestamp>/, and two passing runs are committed there. (3) Action patterns were measured one control at a time: nav items (nav-projects..nav-settings) are ControlType.Button with NO supported pattern, the workflow tab is a TabItem with SelectionItem, and Start new version is a Button with InvokePattern. So the inconsistency is real in the accessibility tree, not a wrong conclusion. Registering on_a11y_action(Click) on nav items did not change it, and removing accessibility_id lost the AutomationId without adding an action, so both experiments were reverted; automation keeps the foregrounded coordinate click for navigation.


## Second review pass: two contradictions removed (2026-11-21)

(1) ACCEPTANCE still carried a 'blocked -- automation cannot activate the Start control' row two lines under the new pass row; the committed evidence disproves it, so that row now reads pass and points at the two evidence folders. (2) REGENERATION.md argued with itself: the header called the note 'the contract the section-scoped version must satisfy' and a section heading still said 'Section scope (the part still to build)' while line 3 closed that option. The note is rewritten for suffix semantics, the heading is 'Suffix scope (the part still to build)', and an invariant row for byte-identical carried stages is added as pending the implementation. (3) The nav-item accessibility gap is now a tracked row in the acceptance matrix, not only prose in this log.


## Phase B (B1 session command, 2026-11-22)

SaveRevision and ListRevisions are now session requests. SaveRevision resolves the base run itself -- the latest completed run of that document kind -- and refuses an empty edit; ListRevisions returns the stored series. The test drives feasibility and claims to terminal with a reply-draining helper that folds drained replies into state, which is the fix for the earlier attempt that raced until() and panicked on intermediate errors: revisions come back as version 1 and 2, both anchored to the claims run, listed in order, with the empty edit refused.


## Gate correction after CI failure (2026-11-22)

CI failed on 0d0a364 because the native view matched on Reply without the new Revision/Revisions arms: my local gate never compiled --features native, so a whole feature-gated module went unchecked. The arms are added (revisions are held in the view and announced), and two pre-existing native-only clippy lints are fixed. The gate now includes cargo clippy -p pfl-desktop --features native -D warnings.


## Phase B (B1 editing surface, 2026-11-22)

The Analysis page now carries the editions panel for the Claims and Application workflows: a multiline revision field, Load run text (seeds it from the run's final stage), Save revision (sends SaveRevision with the workflow's document kind) and List revisions. The UI harness reaches the panel and confirms all four controls (37/37). Also fixed: ui-acceptance's trap called Clear-Harness, which is not defined when the early stub guard throws, so a failed run crashed while reporting; cleanup is now inline.


## Phase B (B1 end-to-end in the app, 2026-11-22)

scripts/editing-proof.ps1 drives the installed app: Load run text seeds the editor from the claims run's final stage, Save revision stores v1, the text is replaced, Save revision stores v2, and List revisions announces two stored revisions. 4/4, twice, with JSON and screenshots under docs/evidence/editing/.

The first attempt is kept deliberately: it failed only because the check looked for the v1/v2 pills in the automation tree, and those rows are plain divs that are not exposed. The screenshot from that attempt shows both rows with their base run and note, and the check now asserts the announced count instead.


## CI flake fixed (2026-11-22)

CI on ec56d13 failed only on macOS: the quit-guard test asserted the active-job count immediately after the Run reply, and on that runner the counter lagged by a scheduling tick. The test now waits for the count, as its neighbouring assertions already did.


## Phase B (B2 diff in the window, 2026-11-22)

Each revision row now carries 'Compare vN with v(N-1)'. The comparison is computed with the deterministic diff engine, announced as 'Diff v1 to v2: 1 added, 1 removed', and rendered inline with +/- markers. The editing proof extends to five checks and passes twice; evidence under docs/evidence/editing/.

Build hygiene: the native UI now builds into target/native, separate from the workspace target, because three times a test run in the same shell overwrote target/session with the non-native stub.


## Phase B (B3 selection from the window, 2026-11-22)

Each revision row offers 'Use vN for compliance'; the Compliance page shows what will be reviewed and starts the run through StartSelected. A session test proves the selected claims revision id and its text are recorded in the run's immutable input. The installed proof reaches eight checks and passes twice: it selects v2, starts compliance, and the screenshot shows a NEW run -- v5 compliance, 4/4, Completed -- with the panel reading 'Claims: the selected claims revision'.


## Phase B (B4 exports, 2026-11-22)

The revision panel exports the selected revisions as a package into the data directory's exports folder, and the proof confirms six files on disk: claims.md, claims.html, claims.docx, references.csv, compliance-findings.md and manifest.json. 11/11, twice.

Word determinism, measured rather than assumed: two separate pfl-cli processes building the same revision produced byte-identical claims.docx (sha256 c7193ae08ba93df1...), claims.html, claims.md, references.csv and manifest.json. A unit test now asserts docx byte-equality for the same revision, and a first measurement across a second boundary was also identical, so docx-rs writes no volatile entry metadata here.


## Phase B (B5 suffix regeneration, 2026-11-22)

Regeneration is suffix-only, as decided: a new run re-runs the chosen stage and every later stage, carrying the earlier ones from the base run verbatim so they stay byte-identical. No copy in the UI or docs promises single-stage regeneration; the buttons read 'Regenerate from <stage> onward'.

Unit test: regenerating from the fourth stage yields a new id and version with rerun_of set, every carried stage identical to the base run, the base run and its revision untouched. Installed proof: the window regenerates the compliance run from Definiteness onward, producing version 6 from base version 5 and completing (12/12, twice).


## Phase C (research end to end, 2026-11-22)

Against a loopback PatentsView mock: a run without the per-run opt-in completes and the mock records zero requests; enabling the opt-in installs the key and the run sends exactly one query; the verified reference is then rendered on the run from its immutable input, with an addressable row ('10123456 - Container with integrated temperature indicator - Acme Sensors - 2022-05-17 - USPTO PatentsView - verified'). 8/8, twice, with JSON, request log and screenshot per run under docs/evidence/research/.

The live query remains blocked on a key; nothing here contacts a real provider. Two fixes came out of this work: enabling the opt-in now installs the key (so a run cannot be authorized for research that was never configured), and a research configuration has its own reply rather than reusing the mode notice.


## Phase D (cost confirmation in the window, 2026-11-22)

The Cloud card computes its line from the model the operator typed and now has a documented rate table (cost::pricing_for), so a known model shows the rates that will apply while the total stays unknown until usage arrives; an unknown model says plainly that no rates are configured rather than inventing them. The same line is shown on the Analysis page whenever a paid run is approved. Installed proof 11/11, twice: 'claude-sonnet-4: cost unknown until the run reports usage. Rates applied: 3.00 input and 15.00 output per 1M tokens.'


## Phase D (D1 model picker, 2026-11-22)

The Setup local card lists the runtime's installed models, shows each as a pickable control that fills the model field, and states readiness honestly: '2 model(s) available', 'the runtime answered but reports no installed models', or 'Runtime unreachable: ...'. A failed listing is never rendered as an empty runtime. 4/4 twice, evidence under docs/evidence/models/.

Two supporting changes: the Ollama mock now serves /api/tags, and the app accepts --local-endpoint (loopback only) so acceptance can point it at a stand-in runtime without depending on typing into a field that exposes no ValuePattern.


## Phase D (D2 first-run profile prompt, 2026-11-22)

A fresh profile asks Full or Lean before showing anything else, and the choice is recorded so a relaunch does not ask again. Lean refuses a local runtime with its own message (checked before any field validation, so the reason is the profile and not a missing model name); Full accepts the same runtime and configures it. 6/6, twice, evidence under docs/evidence/first-run/.


## Gate slip, corrected (2026-11-22)

The first-run commit (f0e029d) was pushed while clippy and the test build were failing: three test files built Settings literally and so missed the new profile_chosen field. The literals are fixed and the full gate now passes (fmt, clippy, tests, native clippy). The commit that follows supersedes it; CI on f0e029d is expected to be red and is not claimed.


## Phase D (D3 single instance and quit, 2026-11-22)

A second launch is refused with exit code 3 and the message 'another Patent Forge Lite window is already using this data location; use that window, because only one instance may write to the workspace', and the first window keeps running and stays usable. Quitting with nothing pending closes the window. 5/5, twice, evidence under docs/evidence/lifecycle/.

Not claimed: the confirmation that refuses a quit while a run is active or edits are unsaved is proven by the session tests (quit_guard_...), not by this installed proof. The attempt to drive it through the window did not produce a dirty state, so that half is recorded as session-level only.


## Phase D (D4 upgrade and rollback, 2026-11-22)

Installs v0.1.0 into a directory the script owns, seeds the application's own database, starts the old build on it, upgrades to the candidate, starts that, rolls back to v0.1.0, starts it again, and uninstalls. The installer version is now overridable (ISCC /DAppVersion), so the candidate is a real 0.2.0 rather than a same-version reinstall.

After each step the binary hash changes (or returns) and the workspace inventory is unchanged: 11/11, twice. Evidence under docs/evidence/upgrade/.

Two things learned the hard way: Inno resolves {localappdata} from the shell folder rather than the environment, so an early attempt installed into the real per-user location; that copy was removed immediately and the script now always passes /DIR and uninstalls at the end. And pfl-cli writes patent-forge-lite.sqlite for its synthetic workspace while the application uses projects.sqlite3, so retention is seeded through seed-profile.ps1, which writes the database the app actually reads.


## Phase E (E1 copy-first importer, 2026-11-22)

Three CLI commands now expose the migration that existed behind the storage API: legacy-fixture writes authored legacy data at a new path, legacy-preview reports what an import would carry without touching a destination, and migrate performs the copy-first import and prints its receipt.

The proof creates the fixture, hashes it, previews (1 project, 2 runs, 16 archive-only records across 12 uninterpreted tables, with the three provenance warnings), imports (1 project, 2 runs, 30 records, backup written, new database activated), inspects the result, imports again (repeated, nothing duplicated), and confirms the source hash never changes. A missing source is an error, not an empty import. 15/15, twice, evidence under docs/evidence/migration/.


## Phase E (E3 credentials, E4 contracts, 2026-11-22)

E3: a credential is never carried across a migration, not even into the opaque archive. Credential-named columns (suffix match on apikey, token, secret, password, salt) are replaced with '[redacted at import: re-enter this credential]', and the migration proof scans the activated database bytes for the fixture's salt and key material and finds none. maxTokens stays intact: the match is on suffixes so a budget is not mistaken for a secret. The raw-field test now asserts every non-credential column is preserved verbatim and every credential column is redacted.

E4: docs/API-CONTRACTS.md records the HTTP surface measured over loopback (health, projects, project, history, run, events, report, export, and a 404 for an unknown project) plus the CLI behaviour matrix and the DSH compatibility basis. Write endpoints are listed as unverified, because they change state and nothing here exercised them. scripts/api-proof.ps1 re-runs the measurement (13/13, twice, evidence under docs/evidence/api/).


## Phase F (F1, F2, F3, F5, 2026-11-22)

F1: the Windows installer is built from 27dbd52 as a 0.2.0 candidate, with SHA-256 5fc41eb0... and 10,573,590 bytes recorded in docs/RELEASE-MANIFEST.md alongside the unchanged 0.1.0 artifact. macOS and Linux have no artifact from this revision: their installed acceptance is blocked on hardware and docs/PLATFORM-RUNBOOK.md is the deliverable.

The version skew is recorded rather than hidden: the installer is named 0.2.0 by overriding AppVersion, while the crates still declare 0.1.0, because re-issuing an artifact called 0.1.0 from a later revision would silently replace a published file. Choosing the next version is Scott's decision.

F5: the manual no longer says Cloud is missing (the card is below the fold), no longer claims a tray lifecycle exists, and no longer says Windows is signed for a candidate revision. Packaging points at the manifest and the verified upgrade run. Release notes gain a clearly-marked candidate section listing what is new and what remains unverified.


## Phase G (acceptance matrix rewritten, 2026-11-22)

ACCEPTANCE.md was two layered matrices, and the older one still claimed Cloud was not selectable, that the desktop had no editing surface, that revision comparison was unimplemented and that upgrade/rollback was untested. It is now one matrix: 54 pass, 1 not verified (HTTP writes), 2 blocked on hardware, 1 on a key, 1 on authorization, 1 open defect, every row naming its evidence class and artifact, followed by the open defects, the seven decisions that remain Scott's, and an explicit list of what the document does not claim. The counts were verified by counting the rows rather than by adding prose together.


## Phase G (the matrix now checks itself, 2026-11-22)

scripts/acceptance-check.ps1 verifies that every matrix row carries a defined status, that the summary counts equal the rows, that every docs/evidence path and document named in the document exists, that no row still calls a proven feature unimplemented, and that nothing promises single-stage regeneration. It runs as a CI step on all three platforms, so drift is a build failure rather than a review finding.

The check was tested against a deliberately broken copy: a wrong summary count, a missing evidence path and an injected 'not implemented' row each produced a failure and exit code 1. A check that has never failed proves nothing.


The self-check immediately earned its place: on its first CI run it failed the build because the summary still said 54 pass while the rows said 55 -- the row added in the same commit had not been counted. The number is corrected and the check passes again.


## Phase G (consolidated run, 2026-11-22)

scripts/full-evidence.ps1 runs every proof against one revision and writes one summary. First attempt: 6 of 12 passed. The cause was real and worth recording -- adding the first-run profile prompt (D2) meant a seeded profile showed that prompt instead of the main surface, so every installed proof stalled. pfl-cli settings --database <db> --profile full --mark-chosen now exists, seed-profile.ps1 uses it, and eleven of twelve scripts then passed.

The twelfth is a genuine regression: cloud-consent-proof fails three checks at this revision after the Setup page grew. Invoking the configure control directly still produces its own message ('Cloud needs an API key for this session before a run can start'), so the control works and the automation does not. The acceptance row is marked open rather than left as a pass, and the earlier 7/7 evidence is retained with that caveat.


## Phase A regression, partly reduced (2026-11-22)

The Cloud consent proof went from 3 failing checks to 2. Its configure step now works: a pointer click on that control is swallowed while the key field holds focus, and activating the button from the keyboard (Tab, Enter) reaches the handler and the mode is configured.

The two start checks still fail. Pressing Start from this script never reaches the handler -- four attempts, with the button re-resolved and both the Invoke pattern and a pointer click tried -- yet the same control starts runs in installed-local-proof, which passes 5/5 at this revision. The difference is therefore in this script's state handling, not in the application, and the acceptance row says exactly that rather than claiming either a pass or an app defect. One earlier 'declining sends zero requests' pass in this script was hollow for the same reason: no request was sent because the run never started.


## Phase A (A5 honesty pass, 2026-11-22)

cloud-consent-proof now proves what it can: the synthetic declaration, Cloud configuration, the cost line in three forms, the paid-approval toggle and the pre-run cost line -- 7/7. Its three run-path assertions were removed, not repaired, because each of them passed without the action it claimed to test: 'declining sends zero requests' passed when no run started, and 'the approved run completes' matched any 'Completed' already on screen.

The scripted decline therefore remains undemonstrated and the acceptance row is marked blocked -- harness, naming the positive control: installed-local-proof starts three runs through the same control at this revision (5/5). The gate itself stays covered by the session tests. This is worse than a pass and better than a false one.


## Working headlessly, with warned exceptions (2026-11-23)

The installed proofs drive a real window and therefore take the mouse and keyboard. The default is headless: engine and session tests, the CLI proofs and the acceptance self-check. Window proofs run only when announced first, and the operator has agreed to that trade: a warning, then a short run.

The editing proof also no longer throws on the first unresolved element; it retries, which fixed it after the profile prompt changed what a seeded launch shows (12/12).


## A5 (headless attempt, 2026-11-23)

A headless session-level test was written to prove the decline and the approved path without a window: configure Cloud against a loopback SSE stand-in, start with paid approval off (expect a refusal and zero requests), then on (expect one request per stage). It hung instead: the session actor never replied to ConfigureCloud, and the test was removed rather than left failing.

That is a lead, not a conclusion. The window does receive a reply to the same request ('Execution mode configured'), so whatever blocks is specific to how the actor is driven under test. It is worth investigating because a wedged actor would also explain why Start never reaches the handler in the window proof.

The Cloud proof keeps seven checks it can prove and no run-path assertions; its two toggles now use the Invoke pattern rather than a pointer click. A5 remains blocked -- harness.


## The actor-stall hypothesis, disproved (2026-11-23)

A headless probe of ConfigureCloud shows the session actor replying in about 20 milliseconds with Configured(Cloud). The earlier hang was in the test I wrote, not in the product: the actor never stalled, so no wedged-actor bug exists to explain A5. The probe is kept as a test, because nothing at the session layer had ever exercised ConfigureCloud, and it now also asserts that an empty key is refused rather than installing a provider that cannot work.

A5 stays blocked -- harness. What remains unexplained is narrower than before: the window reaches Configure Cloud and configures (the notice and the cost line both follow the typed model), but pressing Start in that script never reaches the handler. The local proof's Start works at the same revision, so the difference is in this script's state, not the actor.


## A5's substance, proven headlessly (2026-11-23)

tests/cloud_consent.rs drives the session actor against a loopback SSE stand-in: configuring Cloud, creating a project, starting with paid approval off (refused, zero requests to the stand-in), then starting with approval on. The approved run completes with six checkpoints and exactly six requests -- one per stage, no retries, no fallback. This is the decline-and-approve pair the installed window proof could not demonstrate.

Two mistakes of mine were needed to get here, both worth recording: the first version hung because a tokio test starved the actor's own runtime (the fix is a plain #[test] with the mock on its own runtime thread), and the second failed because the stand-in was given a full /v1/messages path while the provider appends that path itself. The run that proved it reports '0 requests declined, 6 approved'.


## Packaging refreshed to this revision (2026-11-23)

The Windows installer is rebuilt from 7453174 and re-hashed: patent-forge-lite-0.2.0-x64.exe, SHA-256 df9d5c20..., 12,021,617 bytes, unsigned. The released 0.1.0 artifact and its hash are untouched. The manifest and packaging note now name this revision rather than the earlier one, so the artifact a reader checks is the one built from the code they are reading.

It is still a candidate: no tag, no release, no signature, and the version skew (installer 0.2.0, crates 0.1.0) remains Scott's decision.


## Navigation accessibility defect closed (2026-11-23)

Measured cause: a Role::Button div with an on_click handler exposed no accessible action, while the workflow tabs - built as Role::Tab inside a Role::TabList - exposed SelectionItemPattern. The rail now mirrors that: the container is a tab list (id page-rail) and each item is a tab. Measured in the window, 
av-projects, 
av-analysis and 
av-settings are ControlType.TabItem with SelectionItemPattern, so assistive technology can select a page instead of hearing a button that does nothing.

The UI harness gained an assertion for exactly that, and its tree check now counts buttons plus tabs (nav items are no longer buttons): 38/38, no regressions.

Two earlier attempts failed and are recorded: registering on_a11y_action(Click) changed nothing, and dropping ccessibility_id lost the AutomationId without adding an action. The working fix was the role, not the action registration.


## Pointer-free navigation in the proofs (2026-11-23)

Now that page navigation is a tab list, the Cloud proof selects nav items through SelectionItemPattern instead of clicking them, and resolves controls before label text (an exact-name lookup returns the text node inside a control, which exposes no action). That removes cursor movement from navigation; the operator's pointer stays where it was.

It did not close A5. With navigation driven by selection and the run started by an Invoke rather than a click, the handler still never runs in this script: 'declining sends zero requests' passes only because nothing was ever sent, and the refusal notice never changes. Those assertions were removed again rather than left in place. The Local proof still starts runs at this revision, so the difference remains in this script.


## Handoff refreshed (2026-11-23)

HANDOFF.md described the v3 state. It now records what is proven and where, the four blocked items with their owners, the decisions that are Scott's, the commands for each installed proof, and the traps that cost rounds here: the cargo target directory overwriting the native binary, an inherited GIT_CONFIG_COUNT breaking every git call, a seeded profile reading as a first run, exact-name lookups returning label text, the session's private runtime needing a plain test, and the Cloud stand-in URL being a base URL.


## A5 narrowed to one fact (2026-11-23)

Two product changes made the failure legible rather than mysterious. start() and save() used to return silently when another request was in flight, which reads as a dead control; both now say so in the status line. And the proof's start helper used to do nothing at all when it could not find the button; it now reports what it saw.

The result is definitive: the Start control IS found (button seen: True), it IS invoked, and the notice never changes -- so start() is never entered, and the in-flight notice never appears, which rules out the pending gate. The same control starts runs in installed-local-proof at this revision (5/5). Something about this script's page state means the invoke does not reach the handler, and the script now fails loudly at that point instead of passing hollowly.

A5 stays blocked -- harness. Watching the window while pressing Start would settle it in minutes; six scripted attempts have not.


## Headless verification at eb117ce (20261123T225844Z)

Every check that does not need a window was re-run at this revision: acceptance-check 6/6, api-proof 13/13, migration-proof 16/16, the Cloud consent integration test (declined 0 requests, approved 6, completed), and the workspace test suite. No window was opened and the pointer was not touched.

This is the shape of the remaining work: the claims that can be checked without a machine can be checked at any time; the two that need one (A5's window half, and macOS/Linux installed acceptance) stay blocked until someone is at a machine.


## The start gate is now a tested decision (2026-11-23)

Whether a run may start lived in the window as a chain of early returns, untested, and one branch returned silently -- which is how a dead-looking Start button went unexplained for rounds. It is now one pure function in state.rs with a StartGate of plain values, five tests covering every refusal and the order between them, and text on every path. start() builds the gate and refuses through it, so there is a single source of truth.

The tests assert the order that matters: an in-flight request is reported before an unsaved intake, an undeclared dataset blocks in every mode, a local run needs local authorization and a Cloud run needs paid approval.


## The memory-only key is now enforced by a test (2026-11-23)

The settled decision that API keys live in the session only was asserted in prose and in a masking test, but nothing checked the database. The Cloud consent integration test now uses a file database, runs the approved path with a key, and scans the persisted bytes for that key -- after first proving the scan finds a known persisted value (the project title), so its silence about the key means something.

This is the shape of a trustworthy negative assertion: demonstrate the instrument works, then trust what it does not find.


## The research key and opt-in are enforced by a test (2026-11-23)

The other half of the memory-only decision now has the same treatment as the Cloud key: a session-level test configures PatentsView against a loopback stand-in, runs feasibility with the opt-in, and asserts exactly one query was made and the reference recorded -- then scans the persisted database for the key after proving the scan finds the project title.

Two things the test needed, both worth knowing: a run requires an execution mode before it starts, and configuring research preserves whatever mode is already set, so replay is configured first; and the research override takes the full endpoint path because the adapter posts to it directly.


## Regeneration exercised through the session (2026-11-23)

Request::RegenerateFrom — the request the window actually sends — had no test. A session-level test now starts a feasibility run to completion, regenerates from the fourth stage, and asserts the new run is the next version, carries `rerun_of`, records the restart stage, and has every earlier checkpoint byte-identical to the base while the base stays unchanged.

The revision half of B5 stays with the service-level test: saving a claims revision needs a completed claims run, which this test deliberately does not set up.

## Cross-project selection guard pinned (2026-11-23)

A compliance run can be pointed at a chosen claims revision, so the interesting question is
whether it can be pointed at *another project's* revision. The guard exists in
`start_workflow_with_selection` and nothing tested it. A test now builds two complete
projects, saves a claims revision in the first, and asks the second to review it: the call
is refused with a message naming the reason.

This is the kind of check worth having explicitly rather than incidentally: it is the
difference between a bug being absent and a bug being prevented.
## The shipped artifact now matches the code (2026-11-23)

The Windows installer is rebuilt from `1066f7d`: `patent-forge-lite-0.2.0-x64.exe`,
SHA-256 `dacdfe8c7e75a2c80a4262aa4624387c0d823e101a35c66fde8b619b64a34e74`, 12,024,692
bytes, unsigned. The manifest and the packaging note name that revision, so the hash a
reader checks belongs to the code they are reading.

Still a candidate: no tag, no release, no signature, and the version skew (installer 0.2.0,
crates 0.1.0) remains Scott's decision.
## Closing verification at `5e3a5cf` (2026-11-23)

Every check that does not need a window was run against the closing commit: acceptance-check
6/6, api-proof 13/13, migration-proof 16/16, cloud_consent (declined 0 requests, approved 6,
and the key absent from the database), research_consent (one query, the key absent), and
regenerate_session (byte-identical carried prefix, untouched base), plus the workspace suite.
Working tree clean; CI green on Windows, macOS and Linux.

Nothing in this repository claims more than that. The four blocked items stand, each with its
owner: A5's window presentation (harness), the live PatentsView query (key), a real database
import (authorization), and installed acceptance on macOS and Linux (hardware).
## Audit findings, first pass: F-001 fixed (2026-11-24)

The whole-repository audit found a consent bypass: "regenerate from here onward" copied the
base run's input, approval included, so one click could spend money on an approval given for
a different run. Resume had the same shape.

Both now take an explicit `Authorization` and apply it to the new attempt before
`authorize` runs, so consent is judged at the moment the work is requested:

- `regenerate_from(source, from_stage, authorization)` replaces the copied authorization;
- `resume(id, authorization)` does the same for a retry;
- the window routes both through the same `start_block` gate as Start, so a Cloud
  regeneration without current approval explains itself instead of doing nothing;
- the session request carries the authorization, and the API requires it in the body.

`tests/cloud_consent.rs` proves the behavioural half: regenerating an approved Cloud run
with paid approval off is refused and sends zero requests, while the same action with
approval on reaches the provider. `docs/REGENERATION.md` no longer claims authorization is
copied.
## Audit Criticals F-002, F-003, F-004 fixed (2026-11-24)

F-002: the Cloud request cap was 4096 tokens while the largest prompt target is the
feasibility report's 3000-5000 words, so a realistic paid run would stop at its final stage
and be discarded. The cap is now `CLOUD_MAX_TOKENS = 16_000`, derived in a comment from that
target rather than guessed, and a `max_tokens` stop says it hit the output limit instead of
borrowing the generic wording. A unit test computes the requirement from the word target.

F-003: changing the execution mode rebuilt the `WorkflowService`, which dropped the
PatentsView source while the window still showed research as configured. The session now
keeps the source and rebuilds through one helper, so a mode change preserves it. An
integration test configures research, runs, changes mode, runs again, and asserts two
queries reached the stand-in.

F-004: the package attached the newest completed compliance report no matter which revisions
it reviewed, so editing the claims after a review produced a package whose manifest named the
new claims beside findings about the old ones. `matching_findings` now selects only a review
that recorded the exported revision ids, the manifest records `findings_run_id`, and the
session and CLI share that one rule. An integration test reviews v1, edits to v2, and asserts
the v2 package carries no findings while v1 still matches its review.
## Audit Criticals F-005, F-006 fixed (2026-11-24)

F-005: a manual release run checked out whichever branch started it, then published under the
requested tag with `--clobber` and rewritten notes — following the input's own example
(v0.1.0) would have replaced the only published release with main-built binaries. Every
checkout now pins `ref` to the requested tag, an existing release is refused unless the new
`replace` input is true, and even then its notes are never rewritten.

F-006: a v0.2.0 tag would have produced an installer named and versioned 0.1.0, because ISCC
was invoked with no `/DAppVersion`. The tag now supplies the version (validated as
vMAJOR.MINOR.PATCH) and names the file. The notes fallback to `docs/RELEASE-NOTES.md` is
gone: a missing `docs/RELEASE-NOTES-<version>.md` is a refusal, because the fallback text
begins "Candidate 0.2.0 — built, not released". That file now exists for 0.2.0.
## Audit Majors F-007, F-008, F-009, F-011, F-012, F-013 fixed (2026-11-24)

F-007: the PatentsView client used reqwest's default redirect policy, and the key travels in
a custom header that reqwest does not strip on a cross-host redirect. The client now follows
no redirects, ignores proxies, and validates the endpoint URL (HTTP(S), host, no credentials,
query or fragment).

F-012: real-invention data was refused for Cloud but allowed for research, so an unfiled
invention's title could be posted to PatentsView. `authorize` now refuses `real_data` with
`research`.

F-013: a body without a `patents` array was parsed as an empty result, recording "no prior
art" for what was really a failed search. A missing array or `"error": true` is now a
provider error.

F-011: the prior-art query ran before authorization and before the idempotency lookup, so a
refused start still disclosed the title and a retry queried again. Authorization and the
idempotency lookup now happen first, and the query takes a token that shutdown cancels.

F-008/F-009: one `ensure_idle` guard now covers Start, StartSelected, Resume, RegenerateFrom
and every service-replacing configuration, including research. Before this, two runs could be
active at once and configuring research during a run orphaned a job that could not be
cancelled.
## Audit Majors F-010 and F-014 fixed (2026-11-24)

F-014 was a process failure as much as a code one: the only automated proof that the masked
key field never paints the secret had not compiled since `mask_bytes` was inlined, and CI
never compiled the native target, so nothing noticed. `mask_bytes` is now one function used
by both the painter and the test, and CI runs `cargo test -p pfl-desktop --features native
--lib` and native clippy on all three platforms.

F-010: `drive` rebuilt and re-committed the carried checkpoints on every attempt with the new
attempt id, and the store refuses to change a completed stage, so an interrupted regeneration
could never be resumed although the documentation promised it could. The prefix is now carried
only while the run has no checkpoints. `regenerate_resume.rs` interrupts a regeneration at its
first new stage and proves the resume completes with the carried stages byte-identical and no
stage duplicated.
## Audit Majors F-015, F-016, F-017 fixed (2026-11-24)

F-015: Copy and Cut ignored the mask, so Ctrl+A Ctrl+C put a session-only API key on the
clipboard and into clipboard history. A masked field now refuses both, and `text_for_range`
returns the masked string so the platform never receives the plaintext.

F-016: `serve --addr 0.0.0.0:…` bound an unauthenticated API to the network while the docs
said loopback only. `serve` now refuses a non-loopback address unless `PFL_API_TOKEN` is set,
a token-less server answers only a loopback `Host` (DNS rebinding), and `docs/API-CONTRACTS.md`
states the real rule instead of the old one.

F-017: download tokens were derived from the clock and the allocator address, and a query
token authenticated every route. Tokens are now random UUIDs, and a one-time token is accepted
on the export route only, so a leaked download link cannot start runs. The long-lived
configured token keeps its legacy meaning, and the API test that encoded the old behaviour now
asserts the new rule.
## Audit Majors F-018..F-021 fixed (2026-11-24)

F-018: `inspect` opened the database read-write with create, so a mistyped path produced an
empty database reporting zero projects, and the write pass ran WAL and DDL. It now uses
`open_read_only`, which refuses a missing file. `settings` takes the same profile lock as the
desktop, so it cannot change a profile underneath a running window.

F-019: the viewer dropped every single `*` or `_` that was not the last character, turning
`snake_case` into `snakecase` and `2 * 3` into `2  3`. A lone marker is display-only emphasis
at a line start; anywhere else it is content. Tests cover identifiers, formulas and the
line-start case.

F-020: both exporters wrote into a target directory with `std::fs::write`, overwriting a file
the operator may have edited and leaving stale files beside a new manifest. `write_package`
refuses a non-empty directory, and both callers use it.

F-021: CSV cells beginning with `=`, `+`, `-`, `@`, tab or carriage return are prefixed with a
quote, so a third-party title cannot run as a spreadsheet formula.
## Audit Majors F-025 and F-026 fixed (2026-11-24)

F-025: docx-rs escapes markup but passes control characters through, and characters below
U+0020 are illegal in XML 1.0, so model output containing an ANSI escape or a form feed
produced a Word file that Word offers to repair. `xml_safe` now strips those characters from
every text run in both Word builders. The test exports a revision containing an escape and a
form feed, unzips the package and parses `word/document.xml`, asserting no illegal character
survives and the text itself is kept.

F-026: `strip_headings` dropped every line whose trimmed start was `#`, not just the leading
run, so a drafted specification lost body lines such as "#10 machine screw". It now removes
only the leading headings. A test keeps the leading-heading removal and asserts a mid-body
`#` line survives.
## Audit Majors F-023 and F-024 fixed (2026-11-24)

F-023: range expansion was unbounded and `first + 1` overflowed at u32::MAX, so a model
artefact such as "claims 1-4000000000" could hang or crash `validate-claims`, and the
missing-claim loop pushed one issue per gap. Claim numbers are now capped at 999, range
expansion at 200 with checked arithmetic, the gap loop is bounded by the cap, and a number
beyond the cap is reported rather than followed.

F-024: the parser read only the first line of a wrapped claim, treated "2.5 mm" as claim 2,
matched "independently" as independent, and understood no range form but a hyphen. A claim now
starts only at `N. `, continuation lines fold into the claim above, matching is on word
boundaries, `or` / `to` / en-dash ranges parse, and a dependent claim naming several parents
without the alternative is flagged. Seven tests cover those cases, including that a huge range
returns in well under a second.
## Audit Majors F-022 and F-027 fixed (2026-11-24)

F-022: `diff_text` allocated a full (a+1)x(b+1) LCS table, so two 5,000-line revisions needed
about 200 MB per pair, and the revisions panel built one for every adjacent pair while
rendering. The common prefix and suffix are now trimmed first, the table is capped at four
million cells, and beyond the cap the middle is reported coarsely with `oversized` set. The
panel's notice says the comparison is approximate. Tests cover a one-line edit inside 5,000
lines, an identical 10,000-line text, and a 3,000-against-3,000 change that must return in
under two seconds.

F-027: references reached the model as "- **10123456**: " under a heading the prompt did not
recognise, so opted-in research added almost nothing. Each reference now renders with its
number, title, assignee and grant/filing dates under "USPTO Prior Art Results", the heading
`prompts/feasibility/stage-2.md` acts on, and the prompt versions are bumped to v2 to record
the change. Resume compares the whole prompt snapshot, so a run interrupted under different
instructions is not silently continued under new ones; the test that pinned v1 now pins v2 and
says why.
## Audit Majors F-028 and F-029 fixed (2026-11-24)

F-028: the paid-path test built a replay service and rewrote the request's provider to Cloud, so
the refusal it asserted came from the provider-snapshot mismatch and proved nothing about
consent. It now runs against a real CloudProvider pointed at a loopback stand-in: a declined
start is refused by the paid gate itself and the stand-in records zero requests, while the
approved start reaches it. Five new integration tests cover the stream faults the audit listed
— an error frame, a malformed frame, a stream that ends before its completion frame, an
output-limit stop that names the limit, and a redirect that is not followed (with the redirect
target receiving nothing).

F-029: the in-flight save refusal is now a pure `save_block` with a test, and both button
helpers repaint after their action, as does the keyboard save. A notice that does not render
reads as a dead button, which is the failure these notices exist to prevent.
## Audit Majors F-030, F-031 and F-034 fixed (2026-11-24)

F-030: the importer deserialized the legacy context object directly, and `#[serde(default)]`
fills only missing keys, so a stored `null` for an optional field aborted the entire import
with a raw serde message. Null values are dropped before deserializing, and a test sets
`problemSolved` to NULL and imports.

F-031: redaction matched five suffixes, missing provider-named keys, private keys, credentials,
auth headers and userinfo embedded in a URL — the URL case was copied into the new settings.
The suffix list is wider, a bare `key` column is deliberately excluded (it is a key of a
key-value table, as `PFLFixture.key` proved by failing), and URL userinfo is stripped before a
legacy endpoint is copied. Table-driven tests cover both directions.

F-034: a comment claimed gapped legacy checkpoints are "preserved in the archive" when the code
refuses the import and rolls the archive back with it. The comment now says what happens, and a
test deletes a stage, asserts the refusal names the gap, and asserts nothing partial was
imported.
## Audit Major F-033 fixed (2026-11-24)

`commit_checkpoint` checked only that the stage number was the next one, and stage numbers
repeat across workflows, so a caller other than the driver could complete a Claims run with
Feasibility checkpoints. The storage boundary now refuses a checkpoint whose
`stage.kind()` is not the run's workflow kind. The test creates a claims run and commits a
feasibility stage 1 into it: refused, with no checkpoint left behind.
## Audit Major F-032 fixed (2026-11-24)

Every streamed text delta loaded, re-encoded and rewrote the whole run record under
synchronous=FULL, so writes grew roughly quadratically with stage length, and `events_after`
had no limit. Schema v2 adds `runs.last_sequence`: a delta or stage start now inserts its event
and updates one column, while checkpoints and outcome changes still save the payload. Every
read path reconciles the payload with the column, because a payload written before the last
deltas is behind. `events_after` returns at most 500 events and a poller advances its cursor.

Two defects surfaced while doing it, both caught by existing tests: a positional
`INSERT INTO runs` broke when the column was added (twice — the storage path and the migration
path), and `recover_interrupted` read payloads without the column, so it recomputed an
already-used sequence and hit the events primary key.

The test compares the stored payload bytes before and after 50 deltas: identical, while the
sequence column advances by exactly 50.
## Audit Major F-035 fixed (2026-11-24)

Four contracts had no storage-level test, and three audit findings (F-030, F-033, F-034) lived in
those gaps. Now covered:

- revisions: sequential versions per kind, listed in order, readable by id, and an empty
  revision refused;
- the import preview: reports counts, is read-only (the source bytes are compared before and
  after), and refuses a missing source;
- an unknown schema version: a database carrying version 99 is refused rather than opened;
- importing into a non-empty store: refused, with nothing merged. The migration workspace has
  its own emptiness guard; the test uses a separate empty work directory so the store-level
  rule is the one being exercised.
## Audit Majors F-036..F-039 fixed (2026-11-24)

F-036: every CI run in this report had to be started by hand, so "CI green" proved only that
someone remembered. `native-manual.yml` now runs on push and pull request as well as by hand,
and `release.yml` gained a `verify` job (format, workspace tests, clippy, acceptance check) that
the Linux, macOS and Windows builds all depend on: a tag can no longer publish untested code.

F-037: the matrix header was 27 commits behind and cited an installer hash that no longer
matched the file. The installer is rebuilt from `9e5d168` (SHA-256 `09298bd6…`, 12,038,800
bytes), the header, installer row and per-row counts are corrected, and the documentation
agreement row is open until F-040 to F-048 close.

F-038: the drift guard could not see any of that. It now compares the matrix revision with HEAD
and the manifest, checks every hash the matrix cites against the manifest, refuses a restated
pass count in HANDOFF, and scans README, the user manual, STATUS, release notes and the matrix
for stale claims. Ten checks, and the new ones earned their place immediately: the cross-document
scan found three live stale claims (Cloud "not selectable" twice, and a tray "not implemented")
which are now corrected.

F-039: HANDOFF restated the pass count and had fallen behind. It now points at the summary table,
and the check refuses a restated count.
## Audit Majors F-040, F-041, F-042, F-044, F-045 fixed (2026-11-24)

F-040: the user manual claimed version 0.1.0, said Cloud was not selectable, that migration was
"not in this version", and that SmartScreen would show a publisher — for an unsigned candidate.
It also had a literal `\n` and no section on the work added since Phase B. The version and claims
are corrected, the literal newline removed, and a new section 8 covers editing, revisions,
comparison, compliance selection, regeneration, package export and the model picker. Sections
after it are renumbered consistently.

F-041: README said 104 tests, called research a "seam only", and described the installer as
signed without mentioning the unsigned candidate; the install command assumed a directory name
the archive does not use. STATUS restated a dated count and a fixture-only research row. STATUS is
now a pointer to the matrix, and the site's "not selectable" and "Seam only" rows are corrected.

F-042: the release notes cited `27dbd52` and still listed the navigation defect as open. Both
corrected, and the notes say the versioned file is what the workflow publishes.

F-044: the archive extracts to `patent-forge-lite-v<version>-linux-x64/`; the README, manual and
site now show that path instead of `patent-forge-lite/`.

F-045: no crate declared a licence, so "cargo metadata reports MIT" reflected only a metadata key,
and THIRD_PARTY_NOTICES said no source licence was declared. `license = "MIT"` is in
`[workspace.package]` and inherited by all six crates; the notices, LICENSE-PROMPTS scope and the
prompt provenance sentence are corrected.
## Audit Majors F-043, F-049, F-050, F-051 fixed (2026-11-24)

F-051: the upgrade proof ran the product's own installers, which register the real Start-menu
and uninstall entries, and its error trap did not uninstall -- on a machine with Patent Forge
Lite installed that would strand the operator's registration. It now refuses to run when the
uninstall key exists, installs with `/NOICONS /TASKS=""`, waits for a graceful quit before
killing, clears a stale profile lock if it had to kill, and uninstalls inside the trap.

F-049: the Cloud proof carried duplicated decline and approved blocks that fired a second paid
run and asserted nothing about it. One attempt per path remains, `$EvidenceDir` is a declared
parameter so a throwaway run can write outside the repository, and the ignored `Wait-ById`
argument is gone.

F-050: the upgrade evidence predated the candidate installer. Re-running it against the rebuilt
artifact exposed two real defects rather than just stale evidence:

- the new schema column bumped the schema version to 2, so a **rolled-back v0.1.0 build refused
  the workspace** it had just been upgraded from;
- the proof force-killed the app, leaving a profile lock that could block the next launch.

The column is additive and the version row now stays at 1, which is what makes rollback safe;
the harness quits gracefully and clears a stale lock. With the fixed installer the proof passes
12/12, and the rollback launch step is the check that proves backward compatibility.

F-043: PACKAGING claimed macOS and Linux were never built (v0.1.0 shipped both), that the package
was unsigned until signing was chosen (release signing exists), and that no upgrade path had been
exercised (it is verified). Its recipe omitted `/DAppVersion`, so following the page overwrote the
published 0.1.0 installer used as the upgrade proof's old artifact. The recipe now states the
version and records the hash.
## Audit Majors F-046, F-047, F-048 fixed (2026-11-24)

F-046: `workflow.md` claimed synthetic-only entry, Cloud disabled even when approved, and research
that never runs — all three describe the system as stricter than it is. The policy section now
states the real rule: one data declaration per run, real data refused by Cloud *and* research,
paid approval per run and never reused by resume or regeneration, research opt-in with the query
after authorization. It also stops calling Word export "later work". The Cloud consent design's
"proposal, not implemented" line is corrected, and `cost.rs` no longer claims prices are
operator-supplied when `pricing_for` carries a documented table. The storage contract now says
each workflow's own checkpoint count rather than "all six", and documents the revision store.

F-047: every import receipt said encrypted credentials were preserved while the importer redacts
them. The warning, the archive doc comment and the storage document now say the same thing as the
code: credential values are redacted, the suffix list is named, URL userinfo is stripped, and keys
must be re-entered.

F-048: three comments contradicted the code — Word byte-stability ("apart from timestamps" when
the bytes are identical), the API doc claiming no write endpoint was exercised, and `SetCloudKey`
saying a `None` clears the key when a built provider keeps it. Each corrected, and the API doc's
unverified list is now honest in both directions: intake, resume and cancel gained tests, so every
write path in the table is verified and only remote-client behaviour is unproven.
## Audit Minors F-055..F-058 fixed (2026-11-24)

F-055: `Request` derived `Debug` while carrying both API keys, so one future `{request:?}` would
have logged a key. Keys now travel in a `Secret` newtype whose `Debug` prints `[redacted]`, with
`expose()` the only way to read the value. A test formats all three key-carrying requests and
asserts none contains the key.

F-056: clearing the key left the built provider holding it, and `ConfigureCloud` installed the key
before its active-run guard. The guard now runs first, and clearing the key rebuilds the service
with the replay provider and drops the Cloud mode, so the key no longer outlives the operator's
intent. A test configures Cloud, clears the key, and asserts a start is refused for configuration.

F-057: both key-never-in-database tests read only the main SQLite file while storage runs in WAL
mode. They now read every file in the temporary directory, so a key in `-wal` would be seen.

F-058: package references came from the newest feasibility run of any outcome, so a newer cancelled
run could replace the completed analysis's references. Both the session and the CLI now require a
completed run.
## Audit Minors F-052..F-054 fixed (2026-11-24)

F-052: the PatentsView body read sat outside the cancellation `select!`, so a cancel waited for a
slow read to finish. The read now participates in cancellation. The Cloud SSE buffer had no frame
cap while Ollama's had 2 MiB: a stream that never sends a newline grew memory without limit. It is
capped at 2 MiB and refused as incomplete at the limit.

F-053: `cloud HTTP 401; no fallback attempted` told the operator nothing about what to fix. 401 and
403 now say the key was rejected, 429 says the account is rate-limited, 5xx says the provider is
failing, and the provider's own `error.type` is included instead of dropped.

F-054: the Lean-profile rule lived only in the three `start_workflow*` helpers, so `execute`,
`resume`, `rerun` and `regenerate_from` skipped it. The rule moved into `authorize`, which every
path that authorizes a run already calls; the per-helper copies are gone.
## Audit Minors F-059, F-061, F-062, F-063 fixed (2026-11-24)

F-059: `--mark-chosen` was only accepted as the last argument, a second `--out` arm was
unreachable, the usage text listed 8 of the 19 accepted commands, and the generic research
endpoint accepted any host. Boolean flags now consume no value and work anywhere, both usage and
acceptance come from one `COMMANDS` list, and the generic research endpoint is loopback-only so an
API key cannot be sent to a host the operator did not name. The manual lists the full command set.

F-061: a pasted key is trimmed in `Secret::new`, so a newline or trailing space from a password
manager no longer produces an authentication failure with no visible cause.

F-062: an API internal error returned `self.0.to_string()`, which can name file paths. It now
returns a fixed sentence and writes the detail to the local log.

F-063: the preview omitted `AppSettings` from its known tables, so settings were reported as
archived; its `archived_records` counted a different thing from the receipt's
`records_preserved`; and its count query interpolated a table name without escaping. The preview
now carries `records_preserved` (asserted equal to the receipt's), `AppSettings` is known, and the
query escapes the name the way the snapshot query does.
## Audit Minors F-060 and F-066 fixed (2026-11-24)

F-060: three viewer edge cases. A run of 256 hashes overflowed the `u8` heading level and panicked
debug builds; `#1 priority` became a heading; and an unclosed code fence swallowed the rest of the
report. A heading is now a single predicate (one to six hashes, a space, then text) used by both
the heading branch and the paragraph collector, so `#1 priority` is ordinary text and a long run
cannot overflow. A fence opens a code block only when a closer exists; otherwise the fence line is
text and the following sections still render. Four tests cover the cases, including that a later
heading survives an unclosed fence.

F-066: an application report without claims text fell back to the final stage — the figures text —
so a drawing description could appear under "Claims". It now states that no claims text was
supplied and what to do about it.
## Audit Minors F-064 and F-065 fixed (2026-11-24)

F-064: `save_revision` accepted any `base_run_id`, so lineage could cross projects or document
kinds; a repeated revision id produced a raw UNIQUE error; and a `RegenerationPlan` supplied on a
`NewRun` was never checked. A revision now must be anchored to a run of its own project and its
own kind's generating workflow, a repeat with identical content is idempotent while a conflicting
one is a clear conflict, and `start_locked` validates a supplied regeneration base (same project,
same workflow, base completed the restart stage).

F-065: imported legacy runs could break the application's own rules. A NULL `completedAt` became
`Some(0)`, a finish earlier than the start; it now falls back to `startedAt`. A legacy run marked
COMPLETE without every stage was imported as `Completed`, which the UI shows as a finished run
that cannot be opened; it is now `Interrupted`. Both are tested: a fixture with the last stage
deleted imports as interrupted with five checkpoints, and a fixture with a NULL completion time
shows `finished_at_ms == started_at_ms`.
## Audit Minors F-067, F-069, F-075, F-076 fixed (2026-11-24)

F-067: the CSV and the IDS table described the same records in different words (`yes`/`no` against
`Verified`/`Unverified`), the CSV had no publication-number column, and no BOM, so Excel on Windows
could garble a non-ASCII title. The CSV now carries a UTF-8 BOM, a publication-number column and
the IDS vocabulary. `HttpResearchSource` marked every record `verified: true`; only PatentsView
records are verified, so a generic HTTP record is now `Unverified`, and the integration test that
pinned the old claim asserts the honest one.

F-069: one sentence covered three different missing controls ("declare the data, authorize local
inference, or approve the paid Cloud request"), so the operator had to guess which one they had
already done. Each condition now has its own message, and the gate tests assert the specific one.

F-075: the `DocumentRevision` doc comment sat above `DocumentKind`. Each type now has its own.

F-076: the metadata code fence was a fixed 16 backticks; it is now one longer than the longest
backtick run in the metadata. A multi-line revision note quotes every line instead of only the
first, and table cells strip carriage returns as well as newlines.
## Audit Minors F-071..F-074 fixed (2026-11-24)

F-072: all three packages copied `docs/` wholesale, and 26 evidence files record an absolute path
from the machine that produced them. The Linux archive, the Windows installer and the macOS
bundle now exclude `docs/evidence`, and both proof scripts write `<profile>`, `<localappdata>` and
`<workdir>` placeholders instead of the operator's paths.

F-073: `release.yml` granted `contents: write` to the whole workflow and pinned actions to major
tags. It is now read-only by default, grants write only to the publish job, and pins every action
to a commit SHA (resolved from the tags). The native CI workflow is pinned the same way.

F-071: `Info.plist` hard-coded `0.1.0` and still said "NOT BUILT". It is now a template with a
version placeholder that `bundle.sh` fills from `PFL_VERSION`; the release workflow passes the tag.

F-074: `cloud_consent.rs` collected snapshots that only appeared in debug output. Removed, along
with the binding that produced them.
## Audit Minor F-068, F-070 and Nit F-077 fixed (2026-11-24)

F-068: both Word builders now share `push_docx_lines`, so a fix such as the XML-illegal-character
strip cannot be made in one and missed in the other; the byte-stability tests still pass on the
shared path. The package HTML gained the report's language and CSP (`default-src 'none'`), so a
package page cannot fetch anything either.

F-070: the accessibility gaps that excluded users. The icon rail is now a vertical tab list
(`aria_orientation`), the page area is a `TabPanel` rather than an anonymous group, the workflow
tabs answer Enter and Space as well as a click, and **Quit is a labelled, focusable button** with
its own key handler — it was previously reachable only by knowing Ctrl+Q. The harness that
measures the window reports these controls by name.

F-077: the installer's `PrivilegesRequiredOverridesAllowed=dialog` offered an all-users install for
a per-user product; it is removed. The empty table the audit cited no longer exists in the matrix.
## Auditor follow-up: rollback write regression, and the record corrected (2026-11-24)

The external re-check found one real regression and three record defects. All four are fixed, and
the fixes were made against the artifact rather than the summary.

**Rollback could read but not write.** Keeping `runs.last_sequence` with the schema version at 1
made a rolled-back v0.1.0 build able to open the database, but its released binary inserts runs
positionally (`INSERT INTO runs VALUES(?1..?5)`) and the table had six columns:

    table runs has 6 columns but 5 values were supplied

The upgrade proof only launched and quit the older build, so it never noticed. The counter now
lives in its own table, `run_sequences`, and `runs` is five columns wide again; an interim
database that carries the column is migrated into the side table and the column is dropped. A
test issues v0.1.0's exact positional insert against a current database and asserts the table has
five columns, so this specific statement cannot break again silently.

**Record corrections.** The commit count in the completion report was wrong: it is 33 commits
(`git rev-list --count 1b27da7..HEAD`), not the 54 I reported from a date-filtered count. The
matrix's documentation-agreement row is now pass (F-040 to F-048 are closed), the summary's open
count is 0, and the empty Open-defects table is gone. The acceptance check gained two guards so it
catches these itself: an empty table is a failure, and an "in progress" note is a failure, with
word boundaries so "still opens the workspace" is not mistaken for one.
## Candidate rebuilt from the fixed revision, proof re-run (2026-11-24)

The external re-check also found the candidate installer twelve commits behind HEAD, so rows
claiming accessibility, the shared Word builder, the CSV vocabulary, the evidence exclusion and
the release hardening described code that was not in the artifact. The installer is rebuilt from
`d373e1d` (SHA-256 `d7fa794d…`, 12,053,762 bytes), the manifest and the matrix header cite that
revision together, and the upgrade proof passes 12/12 against it. The proof's evidence records no
absolute paths: `Sanitise` replaces them with placeholders, checked in the JSON.

The proof still only launches the rolled-back build; the write-compatibility claim rests on the
storage test that issues v0.1.0's exact positional insert and asserts `runs` has five columns.
That test is the precise statement the old binary makes, which is why it catches what a launch
cannot.
## First run on real Apple silicon (2026-11-24)

A Mac mini on the operator's Tailscale network (**Apple M4, macOS 26.5.2, arm64**) was offered
for testing, and two claims that had no hardware evidence are now measured on it.

`cargo test --workspace --locked` with a locally installed toolchain (1.100.0, since the pinned
1.98.1 was not present): **246 passed, 0 failed, exit 0**.

`packaging/macos/bundle.sh` had **never been executed** — it was changed for F-071 (version
templating) and F-072 (evidence exclusion) and only ever reviewed. Run on the Mac with a stub
binary so the script itself is what is under test: exit 0, `CFBundleShortVersionString` read
`0.2.0` for `PFL_VERSION=0.2.0` and `9.9.9` for a second run, `Resources/docs` was present and
`Resources/docs/evidence` absent. Stub artifacts were deleted afterwards; the scratch clone at
`~/pfl-audit-20261124-114630` is left in place and is clean.

At that time installed acceptance on macOS was blocked, and the reason was specific rather than
"hardware": the host had only Command Line Tools, and GPUI's build needs the Metal compiler that
ships with full Xcode. That block was lifted later the same day once Xcode was installed; the
section below records the build, bundle and launch that followed.
## The non-GUI product exercised on macOS arm64 (2026-11-24)

Beyond the suite and the bundler, the Mac mini ran the whole command-line surface, which had
only ever been exercised on Windows and Linux:

- `pfl-cli pipeline`: four workflows, 19 stages, `completed`, history reopened without generating
  (`provider_calls_this_process: 19`).
- `save-revision` for claims and application, then `revisions` listed both with their notes.
- `package`: eight files (Markdown, HTML, Word and CSV for both revisions, plus `manifest.json`).
  `claims.docx` is a real OOXML zip with the `word/` tree. `references.csv` begins with bytes
  `357 273 277` — the UTF-8 BOM — then `reference,publication_number,…`, so F-067 holds on macOS.
- A second `package` into the same directory was refused: "already contains files; choose an
  empty directory" (F-020).
- Every file's SHA-256 in `manifest.json` was recomputed in Python and compared: **7 of 7 match**,
  sizes included.
- `inspect` refused a mistyped path instead of creating a database ("reads an existing database
  and never creates one", F-018), and read the real one as one project with four runs.
- `validate-claims` returned its report.

This was not installed acceptance: at that point the GUI could not be built on that host, because
assembling it needs GPUI and therefore the Metal compiler from full Xcode, which was not installed.
That row stayed blocked for the rest of that day, and the reason was recorded rather than implied.
## macOS installed acceptance, finally measured (2026-11-24)

The blocker was never hardware: it was the Metal compiler, which ships only with full Xcode. With
Xcode 27.2 and Metal Toolchain 27B47 installed on the Mac mini, the native target built **locally
on that machine** for the first time: a 20 MB Mach-O arm64 binary, then a 21 MB `.app` from
`bundle.sh` with `CFBundleShortVersionString` 0.2.0 and `docs/evidence` absent.

This was not the first time the macOS GUI target compiled anywhere: `native-manual.yml` runs
`cargo build -p pfl-desktop --features native --locked --target aarch64-apple-darwin` on every
push, and that job has been green since long before this session. What was new here is a build on
a machine we control, and an installed `.app` to launch.

Installed checks, all on the real bundle:

- `open -n` the `.app`: the process stayed up, wrote its profile at
  `~/Library/Application Support/patent-forge-lite` (schema v1, `run_sequences` present, zero
  projects and runs), and quit cleanly through AppleScript.
- Seeded an existing workspace (1 project, 4 runs) into that profile and launched again: the
  process stayed up and the counts were unchanged afterwards, which is the macOS counterpart of
  the Windows proof's "starts on existing data".
- The profile and every temporary file were removed afterwards; the assembled `.app` is left in
  the scratch clone at `~/pfl-audit-20261124-114630`.

Still not done, and now for a stated reason rather than "hardware": **interactive UI acceptance**.
The harness in this repository is PowerShell with UIAutomation and `SendKeys`, which does not
exist on macOS; driving the window with AppleScript needs an Accessibility grant on that machine,
which is the operator's to give. So no run was created through the macOS window, and the rollback
write path remains proven by the storage test that issues v0.1.0's exact statement rather than by
clicking Start on an old build.
## What changed on the test host, and the artifact left behind (2026-11-25)

**The host was upgraded, and that is not cleanup.** The Mac mini started this work on macOS
26.5.2. Installing Xcode from the App Store required 26.6 or newer, so the machine was updated to
**27.2.1 (build 26B131)** on 2026-11-24 and Xcode 27.2 was installed afterwards, along with Metal
Toolchain 27B47 (839 MB). Scott authorised the Xcode install; he did **not** separately approve an
operating-system upgrade, and this record should be read as reporting one that happened as a
consequence rather than as a choice he made.

Order of events, so rows can be read in sequence:

| When | Host state | What was measured |
| --- | --- | --- |
| 2026-11-24, before the upgrade | macOS 26.5.2 | workspace suite (246 passed) and the stub-binary run of `bundle.sh` |
| 2026-11-24, after the upgrade | macOS 27.2.1 | native build, real `.app`, fresh-profile launch, existing-workspace launch |
| 2026-11-25, transcript | macOS 27.2.1 | the committed transcript: suite, build, bundle, both launches, cleanup |

What remains on that machine: `/Applications/Xcode.app` plus the Metal toolchain, the scratch
clone at `~/pfl-audit-20261124-114630`, and the `.app` described below. Nothing else was installed;
no Homebrew, no PowerShell, no system-wide package. The application profile the launches created
was removed, and the machine's real profile was never touched — it did not exist before this work.

**The `.app` is a snapshot, not a release artifact.** Path
`~/pfl-audit-20261124-114630/packaging/macos/Patent Forge Lite.app`, built from revision
`bb68c0f` on 2026-11-25, zipped SHA-256
`e852fc2292ea4e2aaab97f7dbc8062ba3af218dab9a87c671877c495587bc23c`, 21 MB. It is ad-hoc
linker-signed (`codesign -dv` reports `flags=0x20002(adhoc,linker-signed)`), which is not a
Developer ID signature and is not notarised, so Gatekeeper will refuse it on another Mac. It will
not match later code and must be rebuilt for any release.

**The committed transcript.** `docs/evidence/macos/20261125T023619Z/` holds `transcript.txt` (the
captured session) and `macos.json` (the same facts, structured). It was captured on revision
`bb68c0f`, and it is the evidence the macOS rows in the matrix cite.
## The checker can now see a stale installer (2026-11-25)

The matrix and the manifest agreeing proved only that they agreed; the candidate sitting twelve
commits behind shipped code showed that. `acceptance-check.ps1` gained a thirteenth check: it
diffs the manifest's revision against HEAD over the paths an installer carries — `crates/`,
`Cargo.toml`, `Cargo.lock`, `packaging/`, `assets/`, `prompts/` — and fails when any of them
moved. Docs-only later commits pass.

Self-test, run both ways:

    manifest d373e1d, head bb68c0f  ->  PASS  (changed: 0)
    baseline 8c51ca1, head bb68c0f  ->  FAIL  (changed: 29, listing crates/pfl-api/src/lib.rs ...)

The failing run used `PFL_FRESHNESS_BASELINE`, a variable the check consults only so it can be
tested; CI never sets it. This is the same shape as the injected bad count and the injected stale
claim that prove the other checks can fail.
## The stale sentence cannot come back, and CI can see the baseline (2026-11-25)

The macOS contradiction that persisted until now — a paragraph saying the GUI could not be built,
directly above the section that built it — is now a checked phrase. `acceptance-check.ps1` scans
the reader-facing documents for `which is not installed` and `cannot be built on that host`, and
the self-test proved it fires:

    STATUS.md with the sentence injected  ->  FAIL  (found: docs\STATUS.md : which is not installed;
                                                       docs\STATUS.md : cannot be built on that host)
    sentence removed                      ->  13 passed, 0 failed

Running the freshness check in CI exposed a second defect in the check itself. Actions checks out
a shallow clone, so `git diff <manifest>..HEAD` could not see the manifest's commit: the check
reported "changed: 0" and passed without comparing anything, while `git diff`'s failure status
leaked out as the step's exit code, failing all three platforms while printing "13 passed". Both
halves are fixed: the check now verifies the baseline commit exists and fails loudly when it does
not ("baseline '…' is not in this clone; fetch full history"), the script exits explicitly, and
both workflows that run it check out with `fetch-depth: 0`. The absent-baseline path was tested
with a bogus baseline and returns exit 1 rather than a silent pass.
## Linux gets an artifact and a launch test (2026-11-25)

"Linux has no machine" was the last hardware block, and it was never really a hardware problem:
the release workflow already knew how to build the tarball, and a runner can start the binary.
`native-manual.yml` now, on `ubuntu-24.04`, builds a **release** binary with the target triple,
packages the same tarball the release would ship, and launches that binary under `Xvfb` with
`mesa-vulkan-drivers`, requiring it to stay up for ten seconds:

    linux launch: alive after 10s
    linux profile created
    7e9046edaa7a112a6915ecdd19423ff7d2817cefe54a9ef3aba66ef3fdcd3a07  patent-forge-lite-v0.2.1-linux-x64.tar.gz

Three attempts were needed, each failing for a real reason worth recording: the packaging step
copied `target/release/pfl-desktop` while the build used a target triple (so the path did not
exist), the same step then ran before the matrix check and was masked by it, and the earlier build
in the job is a **debug** binary, so a release build had to be added. The step now derives the
version from `Cargo.toml` instead of hard-coding it, and runs before the matrix check so a matrix
failure cannot hide a launch failure.

What this proves: the artifact exists, its hash is recorded, and the shipped binary starts on a
real desktop display stack. What it does not prove: a human using it, which no automated launch
can establish.
## Local stops meaning "Ollama only" (2026-11-25)

Two providers existed: Ollama over its own API, and Anthropic over `/v1/messages`. Neither covers
LM Studio, llama.cpp, vLLM, or any hosted gateway, which is what "choose any way I want" needs.

The first piece is now in: `OpenAiCompatibleProvider` speaks `/v1/chat/completions` with streaming
SSE, a 2 MiB frame cap, cancellation, redirect refusal, no proxy, and the same status advice the
Cloud adapter gives. `local_flavour` asks the endpoint what it is — `/v1/models` answers on LM
Studio, llama.cpp, vLLM and Ollama itself; `/api/tags` answers only on Ollama — and `Mode::Local`
constructs the matching provider instead of assuming Ollama. The model list falls back from
`/api/tags` to `/v1/models`, so the picker can populate from either.

Live proof, no credential involved, against servers running on this machine:

    LM Studio  http://127.0.0.1:1234  qwen/qwen3.8-27b   -> "Paris."   (2 streamed deltas)
    Ollama     http://127.0.0.1:11434 qwen3.5:4b         -> "The capital of France is Paris."
                                                             usage input=30 output=6484

`cargo run -p pfl-workflow --example chat_probe -- <base> <model> <prompt>` is the probe used.

Still missing for parity with the reference implementation (TownReporter): provider **choice in the
window** (a picker listing discovered servers and their models, with what is loaded marked), and
**CLI agents** — TownReporter does not implement OAuth itself, it spawns the vendor CLI (`claude`,
`codex`, `gemini`), which owns its own sign-in and refresh, and records only the attempt, the
authorize URL and a one-time code. That is the model to copy for subscription access.