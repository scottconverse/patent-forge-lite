# PatentForge Lite

**A standalone, native patent research and drafting workspace.** Point it at an invention,
and it walks four analyses in order: feasibility, claims, compliance and a full application
draft. Runs, prompts and reports are saved in your local workspace. Off-machine inference and
prior-art research are intended for separately authorized synthetic data; read the locality warning below.

Rust core · GPUI desktop · Windows, macOS and Linux · no browser shell or legacy services.
Replay/local use needs no product account; optional off-machine providers need your own credentials.

> **Fixed in v0.2.2; an installed v0.2.1 still has the gap:** an Ollama server on
> `localhost` can run a cloud-backed model. The 0.2.1 Local label does not prove
> inference stays on this machine, and its older fallback history can name the first
> configured provider rather than the provider that answered. Version 0.2.2 refuses
> missing, ambiguous or non-GGUF Ollama metadata before every native and `/v1`
> generation, stops a locality refusal from advancing fallback, and records the
> provider that answered per stage. That is a code-level refusal, not a network audit:
> an arbitrary local proxy can still forward traffic or misreport metadata. Upgrading
> is a separate action, old runs are not rewritten, and no installed copy is replaced
> automatically. See [shipped repair status](docs/STATUS.md#shipped-model-picker-and-locality-repair).

**Version 0.2.2** is the [public stable release for Windows x64, Apple Silicon and Linux x64](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.2).
Windows has a separately signed app and installer. The Mac ZIP is **ad-hoc signed, not
Developer ID signed or notarized**; the Linux tarball has **no package signature**.
Publication is not equal platform acceptance. The [release manifest](docs/RELEASE-MANIFEST.md)
pins each archive, source revision and proof boundary. The previous
[v0.2.1 release](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.1)
and every v0.1.0 asset remain published and unchanged.

Published archives, their tagged snapshots and bundled docs remain immutable. The 0.2.2 Windows
installer and macOS bundle carry their documentation from `55a9f00`; the Linux archive pins its
52 user resources at `f1d74e5`. Those bundled copies were packaged before the documentation flip,
so the bundled README and manual still call 0.2.2 a release candidate and describe v0.2.1. Use the
[current online manual](https://github.com/scottconverse/patent-forge-lite/blob/main/docs/USER-MANUAL.md)
for current downloads and setup; this page and the repository documentation are canonical. This
update does not rebuild, replace or recertify any earlier package or its six offline figures.
Historical v0.2.1 and v0.1.0 assets are unchanged.

---

## What it does

PatentForge Lite runs **four analyses**, each building on the last:

| Analysis | Stages | What you get |
| --- | --- | --- |
| **Feasibility** | 6 | Technical restatement, prior-art landscape, patentability (§102/§103/§112), deep dive, IP strategy, consolidated report |
| **Claims drafting** | 4 | A claim strategy, up to 20 claims (broad/medium/narrow independents plus dependents), an examiner pass, and a revision |
| **Compliance review** | 4 | Written description, definiteness, formalities and eligibility findings |
| **Application drafting** | 5 | Abstract, background, summary, detailed description, drawings list — assembled with claim set and an information-disclosure statement |

Dependent analyses refuse to start until the ones they consume have finished, and each run
snapshots the exact upstream text it read. Re-running feasibility later never changes a claims
run you already have.

Everything ends in a saved report you can export as **Markdown, HTML or Word (.docx)**.

## Architecture at a glance

```mermaid
flowchart LR
    UI[GPUI desktop] --> SVC[Application service]
    CLI[pfl-cli] --> SVC
    API[HTTP API, opt-in] --> SVC
    SVC --> RUN[Workflow runner]
    RUN --> PROV[Providers<br/>replay, local, subscription CLIs, HTTP]
    RUN --> DB[(SQLite workspace)]
    SVC --> EXP[Markdown, HTML, Word]
```

The runner owns jobs and writes a checkpoint per stage, so an interrupted run resumes where it
stopped. Providers are chosen per project and can be overridden per run; see
[docs/PROVIDERS.md](docs/PROVIDERS.md) for what each kind means and
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the boundaries.

## What it looks like

![Projects](https://raw.githubusercontent.com/scottconverse/patent-forge-lite/main/docs/images/projects.png)

The interface follows the PatentForge identity: ink surfaces, paper documents, copper actions,
Barlow type. Reports open as a document — not raw markdown.

## Requirements

- **Windows 10/11 x64**, **Apple Silicon (arm64)** or **Linux x64**, with suitable desktop/graphics support.
  The Mac plist/Mach-O floor **13.0** is metadata, not validated runtime support; it was built
  on macOS 27.2.1 without launching the app. Linux needs **glibc 2.39+**, an Ubuntu 24.04-class
  baseline, not Ubuntu 22.04 or Debian 12. See the [platform runbook](docs/PLATFORM-RUNBOOK.md).
- **An inference runtime or recorded fixtures:**
  - *Recorded replay* — bundled synthetic outputs. No model calls, instant. With research
    left off, it needs no network. Best for
    learning the interface and for verifying behaviour deterministically.
  - *Local* — an existing [Ollama](https://ollama.com) installation. You choose the endpoint and
    model; Lite never downloads a model. Models discovery can start an already-installed
    Ollama server; selecting configuration alone does not.
  - *Cloud* — an Anthropic key and a paid-call authorization. Available in the desktop: enter the key
    in Execution setup (session-only, never persisted), approve the paid request for each run, and the
    cost line states that the figure is unknown until the run reports usage.

## Install

### Windows x64: public stable v0.2.2

Download [patent-forge-lite-0.2.2-x64.exe](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-x64.exe)
and its [.sha256](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-x64.exe.sha256).
Verify the checksum and expected valid publisher before running it. Installation is per-user,
with no administrator rights. The user-data directory is separate from the installed program.

The installer is **7,846,968 bytes**, SHA-256
`85dda07dfe29811f6b5a5a5225669da2d0f550a1ca2d02202f23a70739b4aa00`.
Its embedded app is **22,625,040 bytes**, SHA-256
`6402c6a88ea64e42805a83ea0523a7d4629b6b72904bc42548c5097b2254a759`.
Both are Authenticode-signed and timestamped with publisher **Scott Converse**.
The [release](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.2)
and [`docs/RELEASE-MANIFEST.md`](docs/RELEASE-MANIFEST.md) record provenance and remaining limits.
The manual CI builder produces only unsigned diagnostics, never a public release. Do not bypass
an invalid or unexpected publisher.

Nonexecuting extraction found the expected **53-file payload** and no maintainer evidence.
After publication the signed installer was run over an existing v0.2.1 installation on
Windows 11. The installed `pfl-desktop.exe` matched SHA-256
`6402c6a88ea64e42805a83ea0523a7d4629b6b72904bc42548c5097b2254a759` with Authenticode `Valid`;
HKCU registration read 0.2.2, and both the Start-menu and desktop shortcuts were correct.
Rollback, uninstall, other Windows versions, a clean guest and interactive input/GPU passes
remain untested. Back up the existing installation and its data before upgrading. The earlier
v0.2.1 silent setup/removal result (exit `0`/`0`, no app launch, user-data folder presence only)
belongs to those older bytes and does not transfer to 0.2.2.

### Apple Silicon: public stable v0.2.2

Download [patent-forge-lite-0.2.2-macos-arm64.zip](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip)
and its [checksum](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-macos-arm64.zip.sha256).
This is a **`.app` ZIP, not a DMG**, and not an Intel/universal build.

```sh
shasum -a 256 -c patent-forge-lite-0.2.2-macos-arm64.zip.sha256
unzip patent-forge-lite-0.2.2-macos-arm64.zip
open "Patent Forge Lite.app"
```

The bundle's **ad-hoc** seal verifies local integrity, not an Apple-trusted publisher.
It is **not Developer ID signed or notarized**. Gatekeeper can block the download; a
successful launch or Gatekeeper approval is not promised. Verify its provenance before
using an OS-provided approval path; do not disable Gatekeeper. The encoded macOS **13.0**
floor is metadata, **not validated runtime support**, even on the macOS 27.2.1 build host.

After publication the ZIP was verified on macOS 27.2.1 (26B131) arm64 and carried a
browser-form quarantine attribute on all 68 entries. `open` launched the app under App
Translocation; it ran 26 seconds and quit cleanly. `spctl` rejects the bundle and no
notarization ticket is stapled, so Gatekeeper acceptance is not claimed. A Finder
double-click and a real browser download were not tested.

### Linux x64: public stable v0.2.2

Download [patent-forge-lite-0.2.2-linux-x64.tar.gz](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz)
and its [checksum](https://github.com/scottconverse/patent-forge-lite/releases/download/v0.2.2/patent-forge-lite-0.2.2-linux-x64.tar.gz.sha256).
The archive is a deterministic restage of the exact-tag CI ELF and Git-blob resources under
the 0.2.2 name; it is not a recompile. The extracted directory is
`patent-forge-lite-0.2.2-linux-x64/`.

```sh
sha256sum --check patent-forge-lite-0.2.2-linux-x64.tar.gz.sha256
tar xzf patent-forge-lite-0.2.2-linux-x64.tar.gz
./patent-forge-lite-0.2.2-linux-x64/pfl-desktop
```

This is a dynamically linked portable directory, not an AppImage or distro package.
It needs **glibc 2.39** — Ubuntu 24.04-class or newer; nothing older — plus a working
display/driver stack. The exact-tag CI job kept the **identical ELF** alive for ten seconds under
Xvfb/Mesa and observed a fresh profile.

After publication the archive was downloaded anonymously, checksum-verified, extracted and
executed on Linux Mint 22.3 x86_64 (kernel 7.0.0-44-generic). With an isolated data directory it
started headless, created its workspace and stayed alive 90 seconds. No virtual display was
available on that host, so no window was rendered or interacted with. That is still not a
desktop-session test: **no fresh clean-desktop test** or interactive pass ran.
Menu/PATH/icon integration is not installed by extraction; see the bundled Linux README and
[platform runbook](docs/PLATFORM-RUNBOOK.md).

> **Platform support is not equal.** After publication Windows installed over v0.2.1 on
> Windows 11 with a matching app hash and valid signature, and Linux ran headless on Mint 22.3
> with no window rendered. Mac launched under App Translocation without Gatekeeper acceptance
> and remains ad-hoc, not notarized. None of this establishes native input/GPU, rollback,
> uninstall, a clean guest, a Finder double-click or live-provider acceptance.

### Historical deliveries

The original private 47-file beta remains private and immutable. The separately verified
53-file documentation-refresh installer remains the public Windows v0.2.1 asset; the 0.2.2
installer is a different 53-file payload built from the repair. Do not confuse their labels
or hashes. The v0.2.1 macOS/Linux archives and the historical
[v0.1.0 release](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.1.0),
including its Windows installer and older Mac/Linux archives, are unchanged and historical.
The [current manual](docs/USER-MANUAL.md#2-set-up-install-and-what-ready-means) and
[manifest](docs/RELEASE-MANIFEST.md) distinguish these deliveries.

## First five minutes

1. Launch. You land on **Projects**.
2. **New project** → fill in the title and a description of at least 50 words (the counter turns
   green when you meet it) → **Save intake**.
3. Open **Execution setup** → *Use synthetic recorded replay* → tick **Synthetic test data**.
   The other declaration, **Real invention data**, is for Local mode and is refused by replay.
   Version 0.2.2 labels it **Real invention data (local-only required)**, a restriction,
   not an attestation that a network path was verified.
4. Back to **Analysis** → pick a workflow → **Start new version**. In replay this is instant.
5. Open **Report** → read it → **Export Word**.

That replay path works offline with no model when research is off and no provider probes are invoked.
Do not treat the 0.2.1 Local declaration, a loopback address, a model name or an old provider
receipt as proof that confidential invention data stayed on-machine. The declaration records
intent, not a network audit. Version 0.2.2 adds the fail-closed metadata check, but the download
is a separate upgrade and does not replace an installed copy by itself.

Use **Models** for provider discovery, connections, workflow/stage assignments, approved fallback
and “Next run only.” Off-machine providers refuse real-invention data; hosted APIs also require
paid approval. Configuring a provider does not authorize a run.

The complete walkthrough, including provider-specific limits, is the
**[user manual](docs/USER-MANUAL.md)**.

## Keyboard

| Keys | Action |
| --- | --- |
| `Ctrl+1` … `Ctrl+6` | Projects · Intake · Analysis · History · Report · Setup |
| `Ctrl+S` | Save intake |
| `Ctrl+Q` | Quit (warns about unsaved edits and running analyses) |
| `Tab` / `Shift+Tab` | Move between fields and controls (every control shows a focus ring) |

## Where your data lives

One SQLite file per user, never shared with the old PatentForge:

- Windows: `%LOCALAPPDATA%\patent-forge-lite\projects.sqlite3`
- macOS: `~/Library/Application Support/patent-forge-lite/projects.sqlite3`
- Linux: `${XDG_DATA_HOME:-~/.local/share}/patent-forge-lite/projects.sqlite3`

A sibling `.lock` file guarantees a single owner: two copies cannot run against one profile.
Back up by copying that directory. See [coexistence](#coexistence-with-patentforge).

## Coexistence with PatentForge

Lite is a **separate application with its own identity, data directory and lock**. It never opens,
modifies or migrates an existing PatentForge installation, and shipping it does not retire anything.
Real-data migration is a later, opt-in, copy-first operation.

## Development

```bash
cargo test --workspace            # the suite; the count is in docs/ACCEPTANCE.md
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p pfl-desktop --features native
cargo run   -p pfl-cli -- pipeline --workspace ./synthetic
python scripts/check-documentation.py --self-test
```

Crates: `pfl-domain` (contracts), `pfl-storage` (SQLite), `pfl-workflow` (four workflows, providers,
research with per-run opt-in), `pfl-api` (compatibility HTTP surface), `pfl-desktop` (GPUI), `pfl-cli` (harness:
`replay`, `import-replay`, `pause-fixture`, `resume`, `pipeline`, `serve`, `live`, `inspect`).

`pfl-cli` is **not included in the desktop downloads**. Build it from source with
`cargo build -p pfl-cli --release`. `serve` exposes the compatibility API over **recorded replay
only** — it cannot reach a live provider.

These surfaces share a service, not every exposed capability. The CLI is a synthetic
replay/local-inference harness plus inspection/settings tools; HTTP start/resume/cancel/export
routes are not `run`, `cancel` or `export` CLI subcommands.

Toolchain is pinned to Rust 1.98.1 and GPUI to a single Zed revision; both are recorded in
`Cargo.toml` and `docs/BUILD-EVIDENCE.md`. CI compiles, tests and lints on Windows x64, macOS arm64
and Linux x86_64.

### Automation and testing

`scripts/ui-acceptance.ps1` drives the real native window through Windows UI Automation — 26 checks
covering navigation, field disclosure, execution mode, a recorded run to completion, history,
report rendering and shortcuts. `scripts/preflight.ps1` verifies a build before you trust it.

The dependency-free doc/version/link and offline-figure source checks run in CI.
With the installed Mermaid/Playwright stack configured as described in
`scripts/render-mermaid.cjs`, run `node scripts/check-docs-page.cjs --self-test` for windowless
local-page rendering, desktop/mobile layout and navigation checks. External requests are blocked;
this is not proof that the deployed site's Mermaid CDN loads or renders identically.

## Honest status

| Area | State |
| --- | --- |
| Core, four workflows, storage, exports, CLI, API | Implemented and tested |
| Windows desktop | Historical builds launched/driven by hand and automation; exact v0.2.2 interactive input/GPU checks remain unverified |
| macOS / Linux desktop | v0.2.2 packages published; Mac launched under App Translocation without Gatekeeper acceptance, Linux ran headless on Mint 22.3 with no window; neither adds interactive acceptance |
| Windows installer, v0.1.0 (published) | Built, installed, uninstalled and verified — **signed with Azure Trusted Signing** |
| macOS / Linux packages, v0.1.0 (historical) | Older archives preserved; their proof does not transfer to v0.2.1 or v0.2.2 |
| macOS arm64 / Linux x64 packages, v0.2.1 | Published as-is; Mac ad-hoc, not Developer ID/notarized; Linux no package signature; installed/interactive acceptance remains unverified |
| Windows installer, v0.2.1 (published) | Signed app and installer; 53-file payload verified; silent host setup/removal exit 0/0, no app launch or clean-guest pass |
| macOS arm64 / Linux x64 packages, v0.2.2 | Published as-is; Mac ad-hoc, not Developer ID/notarized, launched under App Translocation with `spctl` rejecting it; Linux no package signature, executed headless on Mint 22.3 with no window; no interactive acceptance |
| Windows installer, v0.2.2 (published) | Signed app and installer; 53-file payload verified by nonexecuting extraction; installed over v0.2.1 on Windows 11 with matching app hash and correct HKCU/shortcuts; rollback and uninstall not exercised |
| Live local inference | Historical verification on one model (`phi4-mini`), all four workflows; not rerun on the exact three-platform release bytes |
| Anthropic hosted inference | Fail-closed; verified against a mock, not a live paid endpoint |
| Live prior-art research | USPTO PatentsView with a per-run opt-in; verified against a loopback stand-in, no live query yet |

The full inventory is [docs/STATUS.md](docs/STATUS.md); every check and its evidence is
[docs/BUILD-EVIDENCE.md](docs/BUILD-EVIDENCE.md).

## Legal

Patent analysis output from this tool is **research assistance, not legal advice**, and the
generated drafts are **not for filing**. Models can invent prior-art references; verify everything
before relying on it, and have a registered patent attorney review any filing.

Licensing: see [LICENSE](LICENSE) for the source, [LICENSE-PROMPTS](LICENSE-PROMPTS) for the
prompt text (upstream prompts are CC-BY-SA 4.0), and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
for Barlow (SIL OFL) and the GPUI dependency. Product disclaimers are reproduced in
[LEGAL_NOTICE.md](LEGAL_NOTICE.md).

## The manual

[docs/USER-MANUAL.md](docs/USER-MANUAL.md) is the full manual, with five reader entry points:

| Part | Section | What is there |
| --- | --- | --- |
| New user | [§0](docs/USER-MANUAL.md#0-new-here-the-ten-minute-path) | the ten-minute path through a real analysis with no model |
| Set-up | [§2](docs/USER-MANUAL.md#2-set-up-install-and-what-ready-means) | install per platform, and the four checks that mean "ready" |
| Day to day | [§4–§12](docs/USER-MANUAL.md#4-projects-and-invention-intake) | intake, execution mode, runs, reports, revisions, exports, backups, every refusal message |
| Technical user | [§13](docs/USER-MANUAL.md#13-for-technical-users-command-line-and-api) | CLI and HTTP API, including the token and origin rules |
| Architecture | [§16](docs/USER-MANUAL.md#16-architecture-for-technical-readers) | diagrams and the run lifecycle |

The source manual retains all six canonical Mermaid blocks and links readable offline SVG
figures in `docs/figures/`. A text-only viewer still shows Mermaid source; a Markdown reader
that supports local images can show the figures without loading a CDN.

## Documents

- **[User manual](docs/USER-MANUAL.md)** — how to actually use it
- [Product status](docs/STATUS.md) · [Build evidence](docs/BUILD-EVIDENCE.md)
- [Architecture](docs/ARCHITECTURE.md) · [Workflow execution](docs/workflow.md) ·
  [Storage and migration](docs/storage-and-migration.md)
- [Compatibility API](docs/API.md) · [Native desktop notes](docs/native-ui.md)
- [Packaging](docs/PACKAGING.md) · [Interactive checklist](docs/INTERACTIVE-CHECKLIST.md) ·
  [First-slice acceptance](docs/FIRST-SLICE-ACCEPTANCE.md)
