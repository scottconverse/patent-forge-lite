# Native desktop

Applies to the **0.2.2 source and public Windows x64, Apple Silicon and Linux x64 release**.
Source capability, historical native acceptance and exact-release
interactive acceptance are different things. See [STATUS.md](STATUS.md)
and [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md) for current evidence and immutable artifact scope.

**2026-12-02 shipped repair:** bounded searchable model selection, explicit
configuration and textual locality/route status are in 0.2.2. An installed v0.2.1
remains unchanged, with the Ollama cloud-on-loopback gap and
historical first-rung fallback attribution. A mode pill is configured policy, not
proof of the actual provider or network path. See
[current status](STATUS.md#shipped-model-picker-and-locality-repair).
No native window or real model/service was opened to validate this repair.

### Source-repair picker and route display

The Local model field is one control for both the pending name and case-insensitive
substring filtering. The list has an eight-row-height scroll viewport, not an
eight-model inventory limit. It renders up to 200 matches with an explicit cap/count
message for larger inventories. An exact listed name restores the inventory view.
Click/Enter fills the field; only **Configure existing local runtime** applies it.
Arrow, Page Up/Down, Home/End and Escape handling is scoped to the focused list.
Cloud/Unverified entries are labelled in text and cannot be selected in Local mode.

The applied baseline compares endpoint and model together. Lists remain bound to
their requested endpoint rather than certifying an edited address. Setup's baseline,
saved/next-run selections, the allowed plan and recorded successful stage providers
are shown as separate facts. Recorded historical routes carry the first-rung and
unknown-kind-to-Replay caveat; a Local answer is not an all-attempts privacy receipt.

Ollama's conservative model-metadata policy is different from the adapter/address
trust used for distinct generic loopback servers. Neither is network-path attestation.
See [PROVIDERS.md](PROVIDERS.md#the-rules-that-are-enforced-and-where) for exact
metadata requirements and intentionally blocked older/non-GGUF cases. Final
workspace tests, native-feature unit tests, strict Clippy and a Windows native dev
build passed; see the [source verification record](evidence/models/2026-11-30-locality-picker/summary.md).
None of those checks observes native interaction.

## Brand

The desktop follows the PatentForge visual identity guide:

| Element | Use |
| --- | --- |
| Ink `#102B40` | Application background, panels, and document text. |
| Paper `#F5F1E8` | Primary text on dark surfaces, and the **report document** itself: the guide requires ink on paper for documents, so saved reports render as a paper sheet. |
| Copper `#B65A32` | Primary actions, active navigation, links, and the symbol's fold. |
| Hot copper `#F08F56` | Highlights, hover states, and the LITE wordmark accent. |
| Barlow | All type. Bold for headings, Regular for body and captions, loaded from `assets/fonts` at start-up. |
| Symbol | Anchors the left rail: paper body with the hot-copper fold, drawn as two tinted SVG layers. The wordmark pairs PatentForge with a hot-copper LITE. |

`assets/brand/` holds the guide's masters (symbol reverse and primary, the body
and fold layers used by the rail, framed icon and Windows `.ico`); `assets/fonts/`
holds Barlow with its OFL licence. Everything is embedded at compile time, so
there is no runtime asset directory.

Implementation note: GPUI rasterizes SVG with `usvg` and tints the result with the
element's `text_color`, so an SVG with no text colour paints nothing. Multi-colour
artwork is therefore split into one layer per colour — the rail composes the paper
body and the hot-copper fold as two absolutely positioned layers.

The window title keeps the descriptive product name "Patent Forge Lite" while the
in-app wordmark is set in the brand style.

## Visual design

The interface is a layered dark theme built entirely from GPUI primitives — no
HTML, no CSS, no webview. The design language lives in
`crates/pfl-desktop/src/native/theme.rs`:

- **Surfaces**: four elevation levels (`BG` → `RAIL` → `SURFACE` → `SURFACE_2`) with
  1px borders and real box shadows (`BoxShadow` with blur and negative spread), so
  cards lift off the background instead of sitting flat.
- **Type scale**: `text_2xl` page titles, `text_lg` section titles, `text_sm` body,
  `text_xs` metadata, with `SEMIBOLD`/`MEDIUM` weights and muted colour tiers
  (`TEXT` / `MUTED` / `FAINT`).
- **Components**: an 84px icon rail with hand-drawn geometric icons (no icon font
  or SVG asset pipeline), segmented workflow tabs, status pills coloured by run
  outcome, a segmented checkpoint progress bar, label/value metadata rows, and
  primary/secondary/ghost button variants — each with hover state styling via
  GPUI's `hover()` helper.
- **Layout**: fixed top bar (identity + live mode + provider), scrolling content
  column, fixed status bar. Pages use flex rows/columns and wrap grids.

Keyboard reachability: `Ctrl+1`–`Ctrl+6` select Projects, Intake, Analysis, History,
Report and Setup; `Ctrl+S` saves; `Ctrl+Q` quits; `Tab`/`Shift+Tab` traverse fields.

## Accessibility and automated acceptance

The interface publishes an AccessKit tree for Windows UI Automation and compatible
assistive technology, rather than only an opaque window. Source roles include:

- Navigation, action buttons, project cards and history rows expose
  `Role::Button` with accessible names and stable `AutomationId`s (`nav-analysis`,
  `input-Invention title`, `run-summary`, `status-notice`).
- The nine optional fields and the three core fields are `Role::TextInput` with
  labels; the workflow selector is a `Role::TabList` of four `Role::Tab` items
  with `aria_selected`.
- Page titles are `Role::Heading`. Run state is a `Role::Status` region that
  announces outcome, checkpoint progress, version and stages remaining. The
  status-bar notice is a second `Role::Status`.

Consequence: `scripts/ui-acceptance.ps1` drives the real window through the
accessibility tree — navigation, disclosure of the nine optional fields, recorded
execution mode, starting a run, waiting for completion, history selection and the
report pane — and asserts the results. It is a regression test for the UI, not a
mock: it clicks real controls and reads real durable state.

Two notes for anyone extending this:

1. GPUI publishes the tree on the first repaint *after* a client attaches. A UIA
   client that enumerates immediately after launch may see an empty tree once;
   the script warms up and re-queries.
2. Only elements with an explicit role appear. Plain text is invisible to
   assistive technology unless it sits inside a role'd element, which is why run
   state and notices carry explicit `Role::Status` labels.

## Report rendering

Saved reports render as a document, not raw Markdown: headings keep their
hierarchy, `**Label:** body` pairs keep the bold lead-in while the body wraps
inside the column, pipe tables become bordered header/row layouts, fenced blocks
stay monospaced, and rules become dividers. `**View source**` switches to the
selectable text editor, so copy/select behaviour is preserved.

The reader is `crates/pfl-desktop/src/markdown.rs` — a small, dependency-free
parser with no GPUI in it, unit-tested headlessly (headings, wrapped paragraphs,
bullets, numbered items, fenced code, pipe tables, rules, emphasis runs, unknown
syntax preserved). Rendering lives in `report_document()` and is deliberately
block-level: layout risk stays low and text always wraps.

## Launch options

```
pfl-desktop --replay             select synthetic recorded responses (starts nothing)
pfl-desktop --page analysis      open directly to projects|intake|analysis|history|report|setup
pfl-desktop --select-latest      open the most recent project and its latest run
pfl-desktop --help
```

`--select-latest` together with `--page report` is the fastest way to inspect real
seeded content without clicking.

## Implementation and evidence boundary

The desktop is a GPUI application, not a browser shell. Rust 1.98.1 and official GPUI/platform revision `2f808b3c2de049ecfdbad0fdb26763cebfcaa3b4` are pinned centrally. The workspace retains Windows x86_64, macOS arm64 and Linux x86_64 targets. A target declaration is not a successful native build, available runner or installed result.

Desktop source currently provides:

- Project list/create/open, saved intake and all nine optional invention-context controls.
- A custom native text input using the portable Unicode/grapheme editor, UTF-16 IME handling, selection, clipboard, undo/redo, focus and native wrapped text.
- Explicit replay, existing-local-runtime and session-only Cloud/PatentsView configuration.
  No startup inference or legacy scan. Models → Refresh probes servers/sign-ins and can start an
  installed-but-stopped Ollama server; no runtime installation or model pull/load/unload.
- An application-lifetime async session around the shared SQLite store and `WorkflowService`. It serializes UI commands while workflow-owned jobs continue independently.
- Durable event replay, stage/status/stream display, cancellation, explicit matching-provider resume, saved reports and version history.
- Native save dialogs for selected-run Markdown/HTML/Word export; revisions/diffs, package export
  and suffix regeneration. Existing destinations are rejected, never silently overwritten.
- Models catalogue, workflow choice/fallback, one-run override, final-report-stage assignment,
  and basic saved-connection name/URL controls. Credentials/picker and live-routing evidence
  remain limited as described in [PROVIDERS.md](PROVIDERS.md).

The actor and profile-lock tests run without the native feature; they use the real shared core.
Windows has historical native/UIA evidence. Exact-release silent host setup/removal passed
without launching the app, and after publication the v0.2.2 installer installed over v0.2.1 on
Windows 11 with matching app hash, valid signature and correct HKCU registration/shortcuts;
input, GPU, dialogs, interactive upgrade/rollback and live-provider checks remain unverified.
The public v0.2.2 Mac bundle has build/package/ad-hoc seal checks and launched under App
Translocation for 26 seconds, with no Gatekeeper acceptance, Finder double-click or browser
download. Linux reuses the exact-tag CI identical ELF; the restaged archive ran headless on
Mint 22.3 with no window, and no fresh clean-desktop test ran. Historical Mac app-launch and
older Linux records remain separate dated proofs, not current-release interactive acceptance.
Dated logs retain their recorded revision, not an
implied rerun after these source-document changes.

## Safe entry point and execution

The native binary is `pfl-desktop`, built with the `native` feature. The default feature set is headless-testable and does not claim to be a desktop executable.

After an authorized native build, the intended launch command is `cargo run -p pfl-desktop --features native`. This opens a window and is **not** an instruction for an agent to bypass the interactive-launch gate. `--replay` explicitly configures synthetic recorded responses; it still does not create a project or start a run. `--help` prints usage without starting GPUI.

Normal startup opens only the dedicated Lite data profile, takes its OS-backed lock and performs startup-only interrupted-run recovery. The application ID is `com.scottconverse.patentforgelite`; the product directory is `patent-forge-lite`:

| OS | Data base |
| --- | --- |
| Windows | `LOCALAPPDATA` |
| macOS | `HOME/Library/Application Support` |
| Linux | `XDG_DATA_HOME`, otherwise `HOME/.local/share` |

The database is `projects.sqlite3`; its sibling lock is held for the process/session lifetime and released by the OS on death. A second owner cannot mark a live owner's runs interrupted. No legacy data/configuration, locks, credentials, ports or processes are reused.

Choose a baseline mode in **Execution setup**. Replay requires synthetic input; on-machine Local
requires loopback/model and explicit authorization. Remote Ollama is refused; a remote
OpenAI-compatible gateway is Cloud-classified. Hosted APIs and subscription CLIs refuse real data;
metered APIs require paid approval. Configuring/probing is not generation. Configured workflow
fallback ladders are implemented; single-provider mode does not silently select another destination.
Full/Lean are setup policies in this one application: Lean refuses Local, Full permits it.
They are not separate verified installer packages.

Research is separate from generation mode. Configured, opted-in synthetic feasibility research
queries PatentsView before creating the run, including with replay generation. For offline replay,
disable research and avoid discovery/configuration probes. Real-invention research is refused.

## Editing, navigation and reports

1. Create a project, edit title, technical field and description, then expand optional context as needed.
2. The nine controls follow the canonical legacy labels/order. Collapsing them does not clear their values.
3. Save intake before explicitly starting an analysis. Switching views must not start, resume, cancel or duplicate execution.
4. Analysis shows durable checkpoints separately from transient streaming. Cancellation and resume go to the owned runner, not a view-owned task.
5. History selects a run/version. Report display and export use that exact identity, not "whichever run completed most recently."

The read-only report surface supports selection/copy and Page Up/Down/document-edge navigation. Editing controls support the platform's primary-modifier shortcuts for select/copy/cut/paste/undo/redo/save, plus Tab/Shift-Tab focus traversal. Actual OS clipboard, IME composition, focus geometry and wrapped-line behavior still need native validation.

Legacy synthetic import is a separate explicit harness operation, never an ordinary startup side effect. Reconstructed historical request metadata is not proof of original prompt inputs. Resume must retain compatible saved provider/model/prompt identity; an incompatible imported run needs an explicit new version instead.

The app closes when its last window closes and asks the core to shut down its jobs. There is no
tray-resident background mode. Quit/interruption leaves committed stages recoverable and does
not terminate independently owned Ollama, PatentForge or DSH. The explicit discovery-started
Ollama server is also left running.

The quit guard counts every job this application still owns, in any project or historical run, not only the run the current view shows; navigation never cancels work, so leaving a running analysis behind a different view still warns. `ApplicationSession::active_jobs()` is that app-wide count, and it is covered by a headless test that starts a job, opens an unrelated project, and then asserts the count only drops once the run is terminal.

## Headless checks and interactive gate

Portable checks use `cargo test -p pfl-desktop --locked --offline`; the actor tests no longer require the `native` feature. The shared build owner schedules Cargo commands; workers must not compete for memory/disk. Actor tests exercise the real store/workflow with synthetic controlled replay, not a live provider.

The intended real-service checks cover safe startup/configuration, serialized/idempotent starts, reopen without generation, cancellation/resume without repeating durable checkpoints, selected older-version export during newer progress, exclusive profile ownership and child-process crash release. A passing mock input test is not OS-level IME evidence.

Before an indispensable interactive session, identify the exact integrated candidate, native target and isolated desktop. Request approval to exercise:

- First launch and project reopen without provider traffic.
- Every basic/optional field, Unicode/IME, mouse selection, keyboard traversal, clipboard, undo/redo and unsaved-edit safety.
- Synthetic replay, progress, navigation away/return, cancel/resume, saved-history selection and long-report scrolling/copy.
- Native file-dialog cancellation, explicit destination export, Unicode/version content and rejection of existing files.
- Explicit quit/restart and profile-lock recovery without touching other applications.

Real local inference follows synthetic acceptance and separately authorized endpoint/model/data use. macOS/Linux native runner/interactive evidence and all clean installed/package checks remain separate gates. No signing, tag, release, paid call, private migration or old-system cutover follows implicitly.
