# Architecture

Applies to the **0.2.2 source**, not to every historical artifact.
[Windows x64, Apple Silicon and Linux x64 v0.2.2 are public](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.2).
Older v0.2.1 and v0.1.0 archives are historical and unchanged. The original 47-file private beta and the
published 53-file Windows installers are distinct immutable artifacts. Source-doc updates
do not rebuild either. See [current status](STATUS.md), [packaging](PACKAGING.md) and
[exact-byte provenance](RELEASE-MANIFEST.md) for what was built, signed or actually exercised.
Protocol/foundation labels such as `CONTRACT-V0.md` are not application release versions.

**Shipped repair, 2026-12-02:** model selection/locality/attribution changes ship in 0.2.2.
An installed v0.2.1 still has the Ollama cloud-on-loopback gap and first-rung fallback
attribution. The Local label and historical snapshots are not an on-machine processing guarantee.

## Product and current boundary

PatentForge Lite is a separate application that coexists with PatentForge. `pfl-domain` owns
contracts, `pfl-storage` SQLite, `pfl-workflow` execution/providers/research/documents,
`pfl-api` the compatibility HTTP surface, `pfl-desktop` GPUI presentation and its session
actor, and `pfl-cli` the synthetic harness plus inspection/settings/document tools.

All four workflows are implemented: feasibility **6** stages, claims **4**, compliance **4**,
application **5**. Provider transports include replay, loopback Ollama/OpenAI-compatible servers,
subscription CLIs and hosted HTTP. PatentsView is an optional live-research adapter; a transport's
existence is not a successful live-model or live-query acceptance result.

Rust owns persistence, policy, reports, revisions and exports. GPUI is native, not a browser shell.
Windows x64, macOS arm64 and Linux x86_64 are build targets, not equally verified platforms.

## Logical boundaries

| Area | Responsibility |
| --- | --- |
| GPUI desktop | Projects, invention form, Models/assignments, setup/settings, workflow selection, progress, report reader, history and native editing/navigation. |
| Application service | Shared typed commands, queries and events for desktop and the compatibility API. Validation, authorization and idempotency live below the view layer. |
| Workflow runner | Own jobs independently of windows; immutable run inputs, upstream snapshots, cancellation, checkpointing, resume, attempts, rerun versions and terminal outcomes. |
| Storage | SQLite repositories, versioned schema, durable relationships, history, usage and transactional checkpoints. Keep secrets out of ordinary event payloads and logs. |
| Provider and research adapters | Replay; loopback Ollama/OpenAI-compatible inference; signed-in Claude/Codex/Gemini programs; hosted APIs; opt-in PatentsView. Generation and research are separate network decisions. |
| Import/export adapters | Authorized copy-first legacy import, Markdown/HTML/Word formats, Unicode and edit/version preservation. |
| Platform adapters | Application identity/paths, OS profile lock, dialogs, local discovery and explicit Ollama server startup. No tray-resident lifecycle or model installation/loading. |
| Compatibility API | Opt-in HTTP through the same service. `pfl-cli serve` hosts replay only; bearer/query/origin rules and non-loopback binding limits are described in [API.md](API.md). |

The portable desktop `editor` and `state` modules contain no provider execution. The session actor
owns a long-lived Tokio runtime and the real `WorkflowService`. Navigation changes presentation,
not runner ownership. The CLI shares the core but does not expose every desktop action as a command.

## Diagrams

System context: what sits outside the process and what stays inside it.

```mermaid
flowchart LR
    Operator[Operator] --> Desktop[GPUI desktop]
    Operator --> CLI[pfl-cli]
    Other[Another program or script] --> API[HTTP API, opt-in]
    Desktop --> Workspace[(SQLite workspace on disk)]
    CLI --> Workspace
    API --> Workspace
    Desktop -.authorized local.-> Local[LM Studio / Ollama / llama.cpp<br/>loopback server]
    Desktop -.synthetic, paid approval.-> Cloud[Hosted HTTP API]
    Desktop -.synthetic, own sign-in.-> Subscription[Claude / Codex / Gemini CLI]
    Desktop -.separate research opt-in.-> Research[USPTO PatentsView]
```

Component boundaries. An authorized feasibility start may query research before creating the run;
research is not a model-stage call beneath the runner.

```mermaid
flowchart TB
    View[View layer<br/>GPUI, no provider execution] --> Session[Session actor<br/>long-lived Tokio runtime]
    Session --> Service[Application service]
    Service --> Runner[Workflow runner]
    Runner --> Providers[Provider adapters]
    Service -.opt-in, before launch.-> Research[Research adapters]
    Runner --> Store[Storage]
    Service --> Exports[Exporters]
    Store --> Db[(SQLite)]
```

## Commands, events and recovery

The domain contract identifies project, run, version, attempt and stage. Snapshot invention input, prompt version, provider/model and research policy for each new run. Intake includes all nine legacy optional context fields, not only title/description; collapsed optional controls must preserve their values. Use secret references, not credential material.

Commands cover authorized idempotent start, cancellation, checkpoint resume, rerun-as-version,
suffix regeneration, revision selection and export. Usage-based cost estimates may be unknown.
Queries cover snapshots/history/artifacts; sequenced event polling never starts or resumes work.
The service checks consent/prerequisites and duplicate starts before optional research, snapshots
its references, creates the immutable run, then launches the owned attempt.

Completed checkpoint text, usage and checkpoint event commit together. Streaming deltas are not a
completed result. Reopening a project issues no generation. Outcomes distinguish cancelling,
cancelled, failed, interrupted, truncated and completed. A missing terminal frame or disallowed
stop reason is incomplete, not successful. Interruption before stage 1 is recoverable.

The current last-window close quits the app; there is no tray mode. Shutdown cancels and awaits
owned attempts, preserving committed stages. Quit warns about active work across all projects.
It does not terminate an independently managed Ollama/PatentForge/DSH process; even an Ollama
server started by Models → Refresh is left running.

## Desktop delivery

The desktop includes the four workflows, project intake, history, report rendered/source views,
Markdown/HTML/Word export, revisions/diffs, package export, suffix regeneration, Models,
assignments/one-run override and session-only Cloud/PatentsView configuration.

Native input uses `EntityInputHandler`, a grapheme-safe buffer, UTF-16/IME composition, undo/redo
and shaped/wrapped text. Reports render through a native Markdown block renderer; source view
uses the read-only text surface. Neither is an HTML iframe. Headless editor tests do not establish
OS input/clipboard/GPU behavior on the exact three-platform release bytes.

Full and Lean are implemented setup policies in the same application, not separate verified packages:

- **Lean:** refuses Local inference; replay and off-machine modes remain subject to normal consent.
- **Full:** allows Local and Cloud modes. Models → Refresh may start installed-but-stopped Ollama.

No profile installs runtimes or pulls, loads or unloads models. Discovery probes availability,
whereas starting a server is a side effect of the explicit Refresh action, not normal startup.
See [providers](PROVIDERS.md) for implemented assignment controls and remaining limits.

## Coexistence and data safety

Select distinct application/bundle identifiers, install destinations, writable directories and instance ownership. Select API binding deliberately; never reuse or change existing ports automatically.

The first desktop uses application ID `com.scottconverse.patentforgelite` and a dedicated `patent-forge-lite` directory under the platform's per-user data base. A held OS file lock, not a stale create-only sentinel, excludes another owner of the same Lite profile before startup recovery. It is unrelated to legacy locks and ports.

Legacy preview/copy-first migration and repeat/interruption protection are implemented and tested
on synthetic fixtures. Real-data import/cutover is not authorized by ordinary startup or these
tests. Reconstructed historical metadata is not proof of original per-run prompts/providers.

Existing integrations remain on PatentForge until an explicit compatibility/cutover decision. HTTP contract parity alone does not prove compatibility with launchers that expect legacy executables and multiple processes.

Synthetic migration fixtures can demonstrate imported projects/history without touching private installations. Legacy history may lack original per-run prompt/provider snapshots; reconstructed import metadata must not be presented as proof of the original request, and incompatible imported runs cannot be silently resumed with new prompts or destinations.

## Data/privacy policy

Exactly one synthetic/real declaration is required. The intended policy restricts real inventions to
on-machine Local inference: replay produces synthetic text, and off-machine APIs, subscription CLIs and
research refuse real data. Remote Ollama is refused; a remote OpenAI-compatible gateway is
Cloud-classified, not “remote Local.” Metered APIs need fresh paid approval per run/resume/regeneration.
Subscription CLIs own their sign-in state; application API keys remain session-only.

Loopback is insufficient to enforce that intent for cloud-backed Ollama models
in an installed v0.2.1. The 0.2.2 guard rechecks positive local GGUF metadata
without remote/ambiguous markers before native and equivalent `/v1` Ollama
generation. Cloud/unverified metadata refusal is below the view and cannot advance
a fallback ladder. Metadata queries carry no invention prompt. A generic local
proxy remains a trust boundary, not a proven local inference runtime.

The repair's `ModelLocality` is discovered metadata; `ExecutionLocation` classifies
recorded provider kinds, including separate Cloud/off-device, Unverified and Replay.
Configuration/override, the complete consent plan, and a successful checkpoint's
per-call provider have distinct meanings. Old first-rung snapshots cannot be
recertified, and successful Local output is not an exhaustive attempted-route audit.
See [the provider contract](PROVIDERS.md#shipped-route-and-attribution-contract).

Replay generation is offline, **not an unconditional promise that selecting Replay prevents every
network action**. Separately opted-in synthetic research sends a title/technical field to
PatentsView; discovery/configuration probes can also contact endpoints. Turn research off and
avoid discovery/probes for a fully offline replay demonstration. Generic HTTP research is a
loopback-only verification adapter.

## Platform and distribution evidence

| Target | Current distribution and evidence boundary |
| --- | --- |
| Windows x64 | Public stable v0.2.2 has a separately signed app and installer with a verified 53-file payload; after publication the installer installed over v0.2.1 on Windows 11 with a matching app hash, valid signature, HKCU registration at 0.2.2 and correct shortcuts. Rollback and uninstall were not exercised. Historical v0.2.1 silent host setup/removal passed without an app launch. Folder presence only, not a clean-guest or interactive pass. Older v0.1.0/private-beta evidence remains separate. |
| macOS arm64 | Public v0.2.2 `.app` ZIP, not a DMG; ad-hoc, not Developer ID signed or notarized. Built on macOS 27.2.1; the bundle launched there under App Translocation for 26 seconds and quit cleanly, with `spctl` still rejecting it and no ticket stapled. Plist/Mach-O floor 13.0 is metadata, not validated runtime support. No Gatekeeper acceptance, Finder double-click, real browser download or interactive acceptance. |
| Linux x86_64 | Public v0.2.2 portable tarball, no package signature; requires glibc 2.39 — Ubuntu 24.04-class or newer. Exact-tag CI exercised the identical ELF under Xvfb/Mesa. After publication the restaged archive ran headless on Linux Mint 22.3 for 90 seconds with no window rendered. No fresh clean-desktop test or installed/interactive acceptance. |

Rust and GPUI are pinned in the repository. Target declarations and historical CI results do not
prove installed support. Use [the manual](USER-MANUAL.md#2-set-up-install-and-what-ready-means)
for actual archive names/layout; DMG/AppImage delivery is not the shipped package contract.
The [platform runbook](PLATFORM-RUNBOOK.md) separates exact release proof from historical
Mac launches and older CI results. Bundled docs remain immutable snapshots: `55a9f00` in the
0.2.2 Windows installer and macOS bundle, Git blobs from `f1d74e5` in the 0.2.2 Linux archive,
and the historical `d814613` set in the v0.2.1 Mac/Linux packages. Current online docs do not
rebuild or recertify those archives.

Windows signing ownership is established: the existing CivicCast intake signs the app first and
installer second. The repository's manual CI builder produces unsigned diagnostics only.
Publication/tagging is a separate authorized operation; source-document edits authorize neither.

## Offline diagrams and reproducible maintenance

The manual embeds six checked-in, self-contained SVGs under `docs/figures/manual-01.svg` through
`manual-06.svg` and retains their Mermaid source. The installer allowlists these user figures,
not maintainer evidence or the renderer/dependencies.

Use an existing Mermaid UMD bundle and Playwright/Chromium installation, with no online renderer:

```powershell
$env:MERMAID_BUNDLE = '<installed-mermaid>/dist/mermaid.min.js'
$env:PLAYWRIGHT_MODULE = '<installed-node_modules>/playwright'
$env:CHROME_PATH = '<installed-chromium>/chrome.exe'
node scripts/render-mermaid.cjs --self-test
node scripts/render-mermaid.cjs --check-figure-sources
node scripts/render-mermaid.cjs --write-manual-figures README.md docs/ARCHITECTURE.md docs/USER-MANUAL.md docs/index.html
node scripts/render-mermaid.cjs --check-manual-figures README.md docs/ARCHITECTURE.md docs/USER-MANUAL.md docs/index.html
```

Run from the repository root. The source check needs no browser; it checks source hashes, local
embeds/alt text and safety strings, not render geometry. Generation uses Mermaid 12.3.0 with
deterministic IDs and rough-shape seeds, text labels, fixed rendering settings, and no timestamps
or network requests. Use the same Mermaid/Chromium/font
versions to reproduce bytes; a deliberate tool upgrade may change layout and requires review.
The tool rejects unsafe SVGs, empty targets and render failures. It does not claim that the site's
separate CDN renderer or GPUI has been visually tested. A future diagram edit must regenerate and
check the six offline figures as well as render every active Markdown/HTML target.

## Validation and legal constraints

Use synthetic/recorded adapters first, then real authorized local inference through the same command path. Verify deterministic inputs, policy, event ordering, persisted records and document structure, not exact live-model prose. Paid calls and research opt-ins must be enforced in the core for every entry point, including resume, rerun and API requests. No silent Cloud fallback.

Keep core tests, native builds, native interaction, live providers, packages and installed results separately identified. Headless browser tests do not validate GPUI or OS integration. Do not turn renderer selection into a framework trial or GPU benchmark project.

The application source is **MIT** (`LICENSE`), prompt templates **CC BY-SA 4.0**
(`LICENSE-PROMPTS`), and Barlow fonts **SIL OFL**. Preserve separate attribution/notices and prompt
provenance. Output is research assistance, not legal advice; drafts are not for filing.
