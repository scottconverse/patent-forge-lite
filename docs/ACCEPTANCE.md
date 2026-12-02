# Acceptance

Evidence inventory, not acceptance of every current artifact. One row per requirement,
grouped by phase. Historical installed/mock/hardware rows retain their original scope.

**Shipped repair, 2026-12-02:** the model-picker/locality/attribution work ships in
0.2.2. An installed v0.2.1 still has the Ollama
cloud-on-loopback gap and historical first-rung fallback attribution. The Local
label and old checkpoint metadata are not privacy proof. No source test closes
installed/native-window acceptance or recertifies those immutable binaries.
The candidate runtime-source check rejects runtime drift; its failure is a
stale-release boundary, not permission to move the old revision/hash pins.

**Release status:** stable v0.2.2 is public for Windows x64, Apple Silicon and Linux x64.
The v0.2.1 release and historical v0.1.0 archives remain published and unchanged. The
documentation refresh corrected the audit's
D01–D11 and added six offline manual figures. The Windows source package has 53 files; the immutable original signed
beta has 47 files and older docs. [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md) separately records
original versus the independently verified refreshed 53-file installer and the 0.2.2
installer/archives.
Newer online publication wording does not change bundled docs: `55a9f00` docs in the 0.2.2
Windows installer and macOS bundle, `f1d74e5` Git blobs in the 0.2.2 Linux archive, and the
older `d814613` snapshots in the v0.2.1 Mac/Linux packages.
A passing matrix check establishes neither current payload equality nor interactive acceptance.
The exact payload gate must refuse changed source-doc bytes; verify a public installer from
its own clean release snapshot, without exemptions.

**Evidence classes are not interchangeable.** `unit` is a test; `run` is a command whose
output is recorded; `installed` is the packaged application driven on this machine;
`mock` means a loopback stand-in stood in for a provider; `CI` is a build on a hosted
runner. A row is `pass` only when the evidence named in it exists in this repository.
Historical installed harness runs write JSON and, where relevant, request logs under
`docs/evidence/<area>/<timestamp>/`. The later bounded silent host setup/removal has a
separate maintainer summary below; it is not an application UI run.

| Field | Value |
| --- | --- |
| Revision | `ef84e79` |
| Candidate version | 0.2.2 — declared in `Cargo.toml` and named by the installer, so there is one version, not an override |
| Published release | Windows x64, Apple Silicon and Linux x64 stable v0.2.2; exact hashes and distinct trust/proof are in the manifest |
| Prior release | v0.2.1 remains published and unchanged, with its own historical hashes and proof |

The revision above is the runtime-source baseline for the 0.2.2 release: the
0.2.2 runtime sources are identical to `ef84e79`, and the later commits are documentation
only. It is not a binary-build attestation. The historical v0.2.1 executable sources remain
pinned separately to tag `519ad6b` in the manifest. Publication adds no pass rows to the
historical matrices below.
Windows 0.2.2 has a signed app and installer with a verified 53-file payload. After publication
the installer was run over v0.2.1 on Windows 11 with the installed app hash matching, a valid
signature, HKCU registration at 0.2.2 and both shortcuts correct; rollback, uninstall, a clean
guest and interactive input/GPU passes were not run. The older v0.2.1 silent host
setup/removal remains historical.
Mac has build/package/ad-hoc seal checks. After publication the bundle launched under App
Translocation for 26 seconds and quit cleanly, but it is not Developer ID signed or notarized,
`spctl` rejects it, no Finder double-click or real browser download was tested, and floor 13.0
is metadata, not validated runtime support.
Linux needs glibc 2.39+ / Ubuntu 24.04-class. After publication the archive was extracted and
executed headless on Linux Mint 22.3 with no window rendered; exact-tag CI exercised the identical
ELF, not the restaged archive, with no fresh clean-desktop test. See
[PLATFORM-RUNBOOK.md](PLATFORM-RUNBOOK.md).

## Post-publication verification

These checks ran after publication and changed no asset, tag or signature.

| Check | Record |
| --- | --- |
| Windows 11 install over v0.2.1 | Installed version 0.2.2; `pfl-desktop.exe` SHA-256 `6402c6a88ea64e42805a83ea0523a7d4629b6b72904bc42548c5097b2254a759`, Authenticode `Valid` with the Scott Converse publisher; HKCU registration 0.2.2; both shortcuts correct. No rollback or uninstall. |
| Linux Mint 22.3 x86_64 | Archive downloaded anonymously, checksum verified, extracted and executed headless with an isolated data directory; workspace created; alive 90 seconds; no window rendered or interacted with. No GPU, input or distribution-matrix test. |
| macOS 27.2.1 (26B131) arm64 | Bundle verified; quarantine attribute on all 68 entries; launched under App Translocation for 26 seconds, quit cleanly; `spctl` rejects it and no ticket is stapled. No Finder double-click or real browser download. |

## Summary

| Status | Count |
| --- | --- |
| pass | 173 |
| not verified | 2 |
| blocked — hardware | 0 |
| blocked — key | 1 |
| blocked — authorization | 4 |
| blocked — harness | 2 |
| open defect | 1 |

## Phase A — Cloud correctness and consent

| Item | Evidence | Result |
| --- | --- | --- |
| Published/installed v0.2.1 enforces Ollama model locality and trustworthy actual-route history | tagged runtime versus source-only repair contract in `docs/PROVIDERS.md`; current `docs/STATUS.md` | **open** — cloud-backed Ollama can pass a loopback Local label, fallback history can stamp its first rung, and unknown stored kinds can normalize to Replay. The 0.2.2 repair ships those checks but is not in the installed 0.2.1 binaries; no old snapshot is recertified, and no installed/native-window acceptance row is claimed |
| Split UTF-8 across SSE chunks reassembles; invalid UTF-8 is an error, not U+FFFD | unit, 3 tests including the old defect | pass |
| Terminal frame required; a stream without one is `Truncated` | unit, installed run | pass |
| Stop-reason allowlist (`stop` / `end_turn` / `stop_sequence`) | unit | pass |
| Output-limit stop becomes `Truncated` with no report | unit, installed run | pass |
| Malformed or mid-frame stream is an error | unit | pass |
| Cloud mode at the session layer; key held in memory for the session only | unit, session tests | pass |
| Cloud start refused without explicit paid approval | unit, session tests | pass |
| The Cloud output cap clears the largest prompt target, and a limit stop names the limit | unit (`providers`) | pass — cap 16,000 vs 5,000-word target |
| Research survives a mode change: an opted-in run still queries after the service is rebuilt | integration (`research_consent`) | pass — 2 queries across a mode change |
| Findings in a package are those of the exported revisions; the manifest records their run | integration (`revisions`) + unit (`matching_findings`) | pass |
| Regenerate and resume carry a fresh authorization: a Cloud regeneration without current paid approval is refused and sends nothing; with it, it runs | integration (`cloud_consent`) | pass — 0 requests refused, then reaching the provider |
| Paid approval control present in the window; run refused without it | installed | pass |
| Declining sends zero requests; approval reaches the provider | installed + mock | **blocked — harness** — the scripted decline cannot be demonstrated: pressing Start through this script never reaches the handler, while the same control starts runs in `installed-local-proof` (5/5 at this revision). Its three run-path assertions were removed rather than left passing vacuously; the gate itself is proven by the session tests, and the earlier 7/7 evidence remains in `docs/evidence/cloud-consent/`. |
| No fallback: a failed Cloud call makes exactly one request and leaves no checkpoint | unit, `consent.rs` | pass |
| Loopback-only verification hook; a non-loopback Cloud endpoint is refused | unit | pass |
| Lean refuses a local runtime with a clear message | unit, `consent.rs` | pass |
| Lean permits Cloud past the profile gate (fails at the provider, not the gate) | unit, loopback 503 | pass |
| Masked key field: the mask preserves byte offsets, never paints the secret, and neither copies nor cuts | unit (`masking_tests`, compiled and run in CI with `--features native`) | pass — F-014 |
| Configuring Cloud answers without contacting a provider; an empty key is refused | unit (`cloud_probe`) | pass |
| Whether a run may start is one pure decision with text for every refusal, tested in order | unit (`gate_tests`, 5 tests) | pass |
| Both Word builders share one paragraph builder, and the package HTML carries the report's CSP and `lang` | unit + code | pass — F-068 |
| The rail is a vertical tab list, the page area is a TabPanel, workflow tabs answer Enter/Space, and Quit is a labelled focusable button | installed harness (window measure) + code | pass — F-070 |
| The installer offers no all-users override, and the matrix has no empty table | review | pass — F-077 |
| The Windows recipe allowlists user docs, excludes all evidence by construction, and its content checker rejects extra files or stale bytes | source policy + positive/negative payload tests (`check-windows-package.py`) | pass — supersedes F-072's incorrect wildcard-exclusion claim; historical packages did contain evidence |
| The manual candidate workflow has only read permissions, no secrets/signing/publish job, and SHA-pinned actions | YAML semantics + unsafe-workflow negative cases (`check-candidate-workflow.py`) | pass — F-073, no public tag/release trigger |
| The macOS bundle derives its product version from Cargo, ignores the retired version override and uses the selected target binary | fixture behavior (`scripts/test-macos-bundle.sh`) + source (`bundle.sh`) | pass — F-071; not a new real Mac build or notarization |
| The CSV carries a UTF-8 BOM, a publication-number column and the IDS vocabulary; only PatentsView records are marked verified | unit (`package`, `research_http`) | pass — F-067 |
| A start refusal names the one control that is missing | unit (`gate_tests`) | pass — F-069 |
| The revision doc comment sits on the revision type, the metadata fence outgrows any backtick run, every note line is quoted, and cells strip carriage returns | unit + code | pass — F-075, F-076 |
| A revision must be anchored to a run of its own project and kind, a repeated revision id is idempotent, and a supplied regeneration base is validated | unit (`persistence`, `workflow`) | pass — F-064 |
| An imported legacy run that claims completion without every stage is Interrupted, and a NULL completion time falls back to the start | unit (`migration`) | pass — F-065 |
| The viewer clamps long hash runs, requires a space after `#`, and never lets an unclosed fence swallow later sections | unit (`block_edge_tests`) | pass — F-060 |
| An application report without claims text says so instead of printing the figures section as claims | unit + code | pass — F-066 |
| CLI: one command list drives both acceptance and usage; a boolean flag works anywhere; the generic research endpoint is loopback-only | run (`pfl-cli`) + unit | pass — F-059 |
| An API internal error returns a fixed sentence and logs the detail locally | unit + code | pass — F-062 |
| The import preview and the receipt report the same preserved count, and preview queries escape the table name | unit (`migration`) | pass — F-063 |
| A pasted key is trimmed before it is stored | unit (`session`) | pass — F-061 |
| The PatentsView body read is cancellable, the Cloud frame buffer is capped at 2 MiB, and 401/403/429/5xx read differently | unit + integration (`cloud_frames`) | pass — F-052, F-053 |
| The Lean-profile rule lives in `authorize`, so start, resume, rerun and regenerate all honour it | unit (`consent`) + code | pass — F-054 |
| A request carrying a key prints `[redacted]` under `Debug`; clearing the key drops the Cloud provider; the key-never-in-database scans read every file in the directory, WAL included | unit (`session`, `cloud_consent`, `research_consent`) | pass — F-055, F-056, F-057 |
| Package references come only from a completed feasibility run | unit + code | pass — F-058 |
| The Cloud key never reaches the persisted database | integration (`cloud_consent`, byte scan proven against a known value) | pass |
| The workflow, consent and storage documents describe the shipped behaviour: per-run paid approval, opt-in research, per-workflow checkpoints and document revisions | review | pass — F-046 |
| Import receipts and the storage document say credentials are redacted and must be re-entered | unit + review | pass — F-047 |
| Every HTTP write path has a test: create, intake save, start, download-token, resume and cancel | integration (`api`) | pass — F-048 |
| `inspect` opens read-only and refuses a missing database; `settings` takes the window's profile lock | unit + code | pass — F-018 |
| The upgrade proof refuses to run where Patent Forge Lite is really installed, installs without shortcuts, and removes its test install on failure as well as success | run (`upgrade-proof`) | pass — F-051 |
| The schema change keeps `runs` at five columns and the counter in `run_sequences`, so a rolled-back v0.1.0 build both opens the workspace and can still insert a run | unit (`persistence`, positional insert) + installed rollback launch | pass — F-050, rollback-write regression |
| Revisions are versioned per kind, listed in order and readable by id; an empty revision is refused | unit (`persistence`) | pass — F-035 |
| The import preview reports counts and is read-only; a missing source is refused | unit (`migration`) | pass — F-035 |
| A database with an unknown schema version is refused; a fresh import into a non-empty store is refused | unit (`persistence`, `migration`) | pass — F-035 |
| A streamed delta advances a sequence column and leaves the run payload byte-identical; event reads are paged | unit (`persistence`) + schema v2 | pass — F-032 |
| A v1 database upgrades in place to v2 when opened | unit + reopen paths | pass |
| Storage refuses a checkpoint whose stage belongs to another workflow | unit (`persistence`) | pass — F-033 |
| A legacy row storing null for an optional context field imports instead of rolling back | integration (`migration`) | pass — F-030 |
| Credential redaction covers provider-named keys, private keys, credentials, auth headers and URL userinfo; a bare key column is not redacted | unit (`credential_tests`) | pass — F-031 |
| A gapped legacy run is refused with a named reason and nothing partial is imported | integration (`migration`) | pass — F-034 |
| The paid gate refuses with a real Cloud provider, sends nothing declined, and reaches the stand-in when approved | integration (`workflow`) | pass — F-028 |
| Cloud stream faults are each refused: error frame, malformed frame, mid-stream end, output-limit stop, and a redirect that is not followed | integration (`cloud_frames`, 5 tests) | pass — F-028 |
| A save refused because a request is in flight says so, and every button action repaints so the notice is visible | unit (`gate_tests`) + code | pass — F-029 |
| CI runs the gate on every push and pull request; the manual candidate builder is verified and cannot publish anything | workflow config + negative workflow policy tests | pass — F-036; publication remains a separate authorized operation |
| The acceptance check compares the matrix revision and hashes with the release manifest, refuses a restated HANDOFF count, and scans fixed stale phrases | run (`acceptance-check` structural checks) | pass — F-038; not semantic coverage of all docs or payload freshness |
| The user manual, README and STATUS distinguish public signed Windows v0.2.1 from older macOS/Linux v0.1.0 and immutable private betas; revisions, regeneration and migration limits are documented | review + documentation regressions | pass — F-040, F-041, F-042, F-044; source corrections do not change tagged installer docs |
| The revision diff trims the common prefix and suffix and caps the table, reporting an approximate comparison instead of allocating | unit (`bounds_tests`) | pass — F-022 |
| References reach the model with title, assignee and dates, under the heading the prompt acts on; the prompt version records the change | unit (`reference_tests`) + `providers` | pass — F-027 |
| The claim validator is bounded: a huge range cannot hang it and a claim number beyond the maximum is reported | unit (`parser_tests`) | pass — F-023 |
| The claim parser treats only `N. ` as a claim heading, folds wrapped lines, uses word boundaries, and parses `or`/`to`/dash ranges plus multiple dependencies | unit (`parser_tests`) | pass — F-024 |
| Word parts contain no XML-illegal control characters; parsed from `word/document.xml` after an export with an escape and a form feed | unit (`package`) | pass — F-025 |
| Only the leading run of headings is stripped, so a body line starting with `#` survives | unit (`heading_tests`) | pass — F-026 |
| A package is written only into an empty directory, so an existing package is never overwritten or left stale | unit (`write_package`) | pass — F-020 |
| CSV cells cannot start a spreadsheet formula | unit | pass — F-021 |
| The viewer keeps `snake_case` and `2 * 3`, stripping emphasis only at a line start | unit (`marker_tests`) | pass — F-019 |
| API download tokens are random and single-use, accepted on the export route only; a token-less server answers a loopback Host only | integration (`api`) | pass — F-016, F-017 |
| `serve` refuses a routable bind without `PFL_API_TOKEN` | unit + code | pass — F-016 |
| The PatentsView client follows no redirects, uses no proxy, validates its endpoint, and sends the key only to the configured host | unit + code | pass — F-007 |
| Real-invention data is refused with research, so text never leaves the machine | integration (`research_run`) | pass — refused start makes zero queries |
| An error-shaped PatentsView response fails the run instead of recording an empty set; a repeated idempotency key does not query again | integration (`research_run`) | pass |
| Every start and reconfigure path shares one idle guard; a second run cannot start beside the first | integration (`cloud_consent`) + code | pass |
| The PatentsView key never reaches the persisted database; an opted-in run makes exactly one query and records the reference | integration (`research_consent`) | pass |
| Cloud decline and approval through the session actor: declined run sends nothing, approved run completes with one request per stage | integration (`cloud_consent`), loopback SSE stand-in | pass — 0 requests declined, 6 approved |
| Cost line states *unknown* plus the rates, never a fabricated total | unit, `cost.rs` | pass |
| Cost line displayed in the window before a paid run | installed + mock, 7/7 twice | pass — the consent proof asserts `3.00 input / 15.00 output` |

## Phase B — a product a person can use

| Item | Evidence | Result |
| --- | --- | --- |
| Revisions versioned and anchored to immutable runs | integration | pass |
| Compliance reviews a selected revision rather than the latest | integration | pass |
| A selection from another project is refused, naming the reason | unit (`revisions`, cross-project) | pass |
| Claim structure validation (numbering, dependencies, references) | unit, CLI run | pass |
| Edit → validate → save → package chain | run | pass |
| `SaveRevision` / `ListRevisions` session commands, anchored to the latest completed run | unit, reply-draining helper | pass |
| Editing surface: revision field, Load run text, Save revision, List revisions | installed, harness 38/38 | pass |
| Editing end to end: load text, save v1, edit, save v2, both listed | installed, 4/4 twice | pass — `docs/evidence/editing/` |
| Deterministic line diff (LCS) | unit, 6 tests | pass |
| `pfl-cli diff` between two stored revisions | run | pass |
| Revision rows with a compare action and an inline diff | installed, 5/5 twice | pass — announces `Diff v1 to v2: 1 added, 1 removed` |
| Select revisions for compliance from the window; the run records them | installed, 8/8 twice; session test for the recorded id | pass — new run `v5 · compliance, Completed` |
| Export selected revisions (Markdown, HTML, Word, CSV, manifest) | installed, 11/11 twice | pass — six files written and listed |
| Word export byte-stability | two separate processes | pass — identical `claims.docx` and every other file |
| Regeneration semantics and plan validation | doc + unit, 5 tests | pass — `docs/REGENERATION.md` |
| Execute "regenerate from here onward"; earlier stages byte-identical | unit + session (`regenerate_session`) + installed, 12/12 twice | pass — v5 regenerated as v6, Completed |
| An interrupted regeneration resumes without re-committing its carried prefix | integration (`regenerate_resume`) | pass — F-010 |
| `pfl-cli revisions list` (id, kind, version, base run, note) | run | pass |

## Phase C — research

| Item | Evidence | Result |
| --- | --- | --- |
| References supplied to feasibility reach the dependent workflows | integration | pass |
| IDS assembled only from recorded records | integration | pass |
| Manual references through the CLI (`--references`) | run | pass |
| USPTO PatentsView adapter, records marked verified | unit, 3 tests against a loopback mock | pass |
| Opt-in records verified references; opt-out queries nothing | integration | pass |
| Denied opt-in sends zero requests | unit | pass |
| Research end to end in the window: opt-out sends nothing, opt-in sends exactly one query, the reference is shown | installed + mock, 8/8 twice | pass — `docs/evidence/research/` |
| A live PatentsView query | — | **blocked — key** (never claimed as passing) |

## Phase D — setup and lifecycle

| Item | Evidence | Result |
| --- | --- | --- |
| Projects, intake, optional context fields | installed | pass |
| Local endpoint and model configuration | installed | pass |
| Model picker from the runtime's own list, with readiness stated as count / empty / unreachable | installed + mock, 4/4 twice | pass — `docs/evidence/models/` |
| Usage records; unknown is not zero | unit, run | pass |
| First-run profile prompt; the choice persists; Lean refuses Local, Full accepts it | installed, 6/6 twice | pass — `docs/evidence/first-run/` |
| Single instance refused with exit code 3 and a stated reason | installed, 5/5 twice | pass — `docs/evidence/lifecycle/` |
| Quit closes when nothing is pending; the busy-quit guard | installed for the first half; session tests for the guard | pass — the window half is not claimed |

## Phase E — migration

| Item | Evidence | Result |
| --- | --- | --- |
| Copy-first importer: fixture, preview counts, provenance warnings, preserved archive, re-runnable, source untouched, missing source refused | run, 16/16 twice | pass — `docs/evidence/migration/` |
| Credentials redacted at import (column recorded, value never carried); re-entered per session | unit + run | pass — the proof scans the activated database bytes for the fixture's key material |
| Read API contracts verified over loopback; CLI matrix and DSH compatibility documented | run, 13/13 twice | pass — `docs/API-CONTRACTS.md`, `docs/evidence/api/` |
| HTTP write endpoints | integration (`crates/pfl-api/tests/api.rs`), workspace CI; same runtime source baseline | pass — create/intake/start/download-token/resume/cancel and auth refusal paths; not an installed API cutover |
| A real PatentForge database | — | **blocked — authorization and a copy** |

## Phase F — packaging

| Item | Evidence | Result |
| --- | --- | --- |
| Windows app build provenance and packaging provenance are distinct; hashes identify exact bytes, not a later HEAD | reviewed manifest + source equivalence check | pass — `docs/RELEASE-MANIFEST.md`; no installer is relabeled as built from a later documentation commit |
| The candidate builder is manual/read-only and labels unsigned diagnostics; the pre-publication check requires intended tag/version/source agreement | YAML semantics + policy tests | pass — F-005, F-006; no automatic tag or release publishing |
| Signing uses CivicCast's established intake; independent run/asset/unsigned and signed hash/size pins, exact publisher, timestamp and checksum line are required | receipt policy tests; scope `docs/evidence/signing/README.md` | pass — policy coverage is separate from exact-byte acceptance; no Azure setup here |
| Public Windows v0.2.1: silent setup/removal on the host, without app launch | installed (silent only); `docs/evidence/install/2026-11-29-windows-host/summary.md` | pass — setup/uninstall exit 0/0, installed app hash/signature and removal checked; user-data folder presence only, not project-content comparison or clean-guest acceptance |
| Public double-signed Windows release: interactive install, upgrade, rollback, uninstall and retained project contents | interactive verification skipped at publication; silent-host scope is separate | **not verified** — host setup/removal does not close this row; historical 12/12 is scoped by `docs/evidence/upgrade/HISTORICAL-20261129.md` to superseded single-signed `612ab07a…` |
| Signature status recorded truthfully | exact-run signatures/checksums; original `docs/evidence/signing/2026-11-29-clean-beta/verification-summary.json` and refresh `docs/evidence/signing/2026-11-29-docs-refresh/verification-summary.json` | pass — original `ed2a1f36…` preserved; public refreshed `61a14231…` has 53 verified payload files and the same exact signed app; signatures are not interactive acceptance; published v0.1.0 unchanged |
| Licence metadata agrees with the committed licence | run, `cargo metadata` reports MIT for every crate (`license` field, not only a metadata key) | pass — F-045 |
| Historical macOS artifact, separate from this Windows candidate | — | **blocked — authorization** — an unsigned, unnotarised `.app` of `bb68c0f` exists locally (`e852fc22…`); no publication or current-Windows equivalence is implied |
| Historical Linux artifact, separate from this Windows candidate | run in CI (`ubuntu-24.04`): release build, tarball, SHA-256 | pass — `patent-forge-lite-v0.2.1-linux-x64.tar.gz`, `7e9046ed…`, source `3535022`, uploaded as a build artifact |
| Linux headless launch only, not a real interactive desktop | run in CI under Xvfb with `mesa-vulkan-drivers` | pass — process alive after 10 s; a human has still not used it interactively |
| One provider registry defines every provider, its budget and its lists; a stored kind this build does not know opens as Replay instead of failing | unit (`registry`, `provider_kind_compat`) | pass — 13 tests, including list/registry agreement, slug round-trips and a captured 0.2.1 payload |
| Per-surface provider assignment (three ranks), per-install provider overrides and operator connections persist; a connection row stores no credential; an older database opens unassigned | integration (`assignments`, 10 tests) | pass — CRUD, rank refusal, cascade, reopen, and a payload grep for credential shapes |
| Effort reaches the provider: low/medium/high become an Anthropic thinking budget, and an unknown word is refused before any request | integration (`anthropic_effort`, 4 tests) | pass — 1024/4096/8192 in the body; no field when unset; unknown effort refused |
| The operator's own Claude CLI runs as a provider: spawn, parse the result envelope, kill the tree on cancel or timeout, never store a credential | unit (`claude_cli`, 10 tests) + one live call on this machine | pass — captured envelope with its warning line, error/empty/timeout/exit-code cases, redaction, effort in argv; live call returned "ok" with usage 10/81 |
| The operator's own Codex CLI runs as a provider: JSONL events parsed to the last agent message, usage from `turn.completed`, a failed turn's nested reason unwrapped, prompt on stdin | unit (`codex_cli`, 8 tests) + one live call on this machine | pass — captured stream parsed; live `gpt-6.1-sol` call returned "ok" with usage 24845/5; the account's default model fails with model_not_found and that is a test case |
| The operator's own Gemini CLI runs as a provider: one JSON object parsed, the auth refusal named, prompt on stdin | unit (`gemini_cli`, 6 tests) | pass — success, auth refusal, empty answer, non-JSON, fake program, missing program |
| Gemini live call | — | **blocked — authorization** — the installed CLI (0.71.1) reports "Please set an Auth method"; Google sign-in or `GEMINI_API_KEY` is the operator's to give |
| Sign-in state is asked of the installed CLIs, with no model call: `claude auth status` JSON and `codex login status` (which prints its sentence to stderr) | live probe on this machine (`cli_login`, ignored test run once) | pass — both report signed in |
| Login attempts record the authorize URL, one-time code and expiry, never a credential; a finished or expired attempt is not open | unit (`cli_login` parsers, 5 tests; `assignments` login rows, 3 tests) | pass — URL read from the sentence, banner version rejected, ANSI stripped, expiry honoured |
| A sign-in can be started, polled and cancelled: URL and code surfaced while it waits, outcome from the program's own exit, one attempt per provider, cancel kills the tree | unit (`login_manager`, 5 tests) | pass — URL then finish, redacted failure, cancel, one-at-a-time, late URL |
| A real re-authentication completed end to end | — | **blocked — authorization** — both CLIs are already signed in here; re-auth opens a browser, which is the operator's to complete |
| Local servers are discovered with what each has loaded: LM Studio `state`, Ollama `/api/ps`, and a plain OpenAI server honestly reports unknown | unit (`local_discovery`, 6 tests) + live probe on this machine | pass — LM Studio 15 models, Ollama 36, none loaded; a dead address is absent, not an error |
| "Use whatever is loaded" is the lowest loaded non-embedding model; nothing loaded picks nothing | unit (`local_discovery`) | pass — deterministic choice, embeddings excluded, idle models never chosen |
| Automatic tries rungs in order and advances only on quota, unavailable, lapsed sign-in, timeout, no output or unreadable answer; a refusal or unrecognised failure stops and is shown | unit (`ladder`, 6 tests) | pass — the quota-then-success path records `skipped: claude / quota`, a refusal is not retried elsewhere, an unbuildable rung is recorded |
| The ladder can answer as a single provider, so a failing stage moves to the next rung without the service knowing about ladders | unit (`ladder_provider_tests`, 3 tests) | pass — a quota failure returns the second rung's text and records it answered; a refusal does not walk the ladder; an empty ladder is an error; and the session now builds this ladder from a surface's ranked assignments |
| A run records what it asked for, what answered, the effort and which rungs were skipped and why | unit (`ladder`, receipt fields) | pass — `requested`, `actual`, `effort`, `skipped[{rung, reason}]` |
| One catalogue joins the registry, the discovered servers and the CLI sign-in states; every provider appears once with a reason when it cannot be used | unit (`catalog`, 5 tests) + live `pfl-cli models` on this machine | pass — claude/codex signed in, gemini installed not signed in, LM Studio 15 models, Ollama 36, llama.cpp silent |
| The Models page renders every provider with its availability and reason, and refreshes on demand | installed, driven on this machine; screenshot `docs/evidence/models/20261126T1130Z/` | pass — 8 rows: Claude/Codex available, Gemini not signed in, Anthropic/OpenAI not configured, LM Studio 15, Ollama 36, llama.cpp silent |
| A model assignment can be read and written per project and surface: rank 0 is the choice, 1–2 the fallbacks, and an empty provider clears the surface | unit (`assignments`, storage) + session request/reply | pass — the reply carries the record, so the page redraws from what was stored |
| A provider can be chosen from the Models page: one control writes rank 0 for every workflow, the page redraws from the record, and unavailable providers offer nothing | installed, driven on this machine; screenshot `docs/evidence/models/20261126T1130Z/` | pass — choosing Claude wrote four `workflow-*` rows (verified in the database) and the button read "In use" |
| Automatic is a choice that clears the record rather than pinning something | installed, driven on this machine | pass — Automatic removed all four workflow rows; the database held zero afterwards |
| A run uses the assigned loopback provider, and an off-machine assignment falls back to the configured mode until consent covers it | unit (`assigned_tests`) + start path | pass — the mapping accepts the three local servers and refuses claude, codex, gemini, anthropic and openai by name |
| One consent rule covers every provider kind: off-machine refuses real-invention data, hosted APIs need paid approval, subscriptions do not, local and replay keep their own rules | unit (`data_rule_tests`, 4 tests) | pass — the matrix is tested by kind, including the five off-machine kinds |
| An assignment naming Claude, Codex or Gemini builds that program for the run; hosted key kinds still fall back to the configured mode | unit (`assigned_tests`) + consent matrix | pass — mapping accepts the three subscriptions and the three local servers; anthropic/openai deliberately not yet wired |
| A provider can be named as the fallback (rank 1) from the Models page, and the page reads it back | installed, driven on this machine | pass — choosing a fallback wrote four rank-1 rows and the button read "Is fallback" |
| A provider can be assigned to one stage, not only a workflow, and read back | run (`pfl-cli models --set-surface stage-prior-art --provider claude --rank 0`) | pass — the database held stage-prior-art rank 0 claude and rank 1 codex |
| A reader can learn what the provider layer does, what it refuses, and what is missing, from `docs/PROVIDERS.md` | review | pass — kinds, consent, authorized fallback, Models controls and the remaining wiring/live-verification limits are stated there |
| An installed-but-stopped Ollama is started; a server that answers is never spawned; a spawn that never serves is a failure | unit (`ollama_supervision`, 5 tests) + wired into discovery | pass — every branch by fake probe/spawn; on this machine Ollama was already running and was left alone |
| The Automatic order this machine would try is shown, not implied | run (`pfl-cli models` now reports `automatic`) | pass — this machine reports `automatic: ["claude"]`, which is the registry ladder filtered to what is reachable |
| A run can carry the provider plan behind its choice, and an older run without one still parses and permits only its own provider | unit (`provider_plan_tests`, 3 tests) | pass — plan membership authorizes, a non-member is refused, an older payload parses with an empty plan |
| A checkpoint persists an optional provider snapshot; an older checkpoint without the field still reads | `Checkpoint.provider` (serde default) + legacy migration sets `None` | pass — serialization/compatibility only; before the 0.2.2 repair a ladder could stamp its first rung instead of the answering rung. Historical snapshots are not corrected or certified by this row |
| A service's runs carry the provider plan the service was given, and an empty plan keeps today's behaviour of permitting exactly the named provider | unit (workspace regression, `permits`) | pass — all three run constructions use the service's plan; empty is the default |
| The plan can be declared on a service before it is shared, so a caller outside the workflow crate can set it | `set_provider_plan` (public API) + workspace regression | pass — the setter is exercised by the full suite through the default empty plan |
| A run's stages can be served by different providers: the session precomputes a stage→provider map, gives the service a resolver, and declares the plan before sharing | run-level test (`a_resolver_serves_every_stage_and_each_request_names_who_answered`) | pass — a resolved run names its answering provider on every request; a second test proves two providers answering two different stages, each recorded, with both in the plan |
| An `anthropic` assignment builds the hosted provider from the session key, and falls back to the configured mode when no key is set | workspace tests + native clippy at this revision | pass — the key comes from the session, never the database; no key is configured here, so no hosted run was observed |
| A saved custom connection can serve a run: an assignment naming `conn-<id>` uses exactly that endpoint and model | workspace tests + native clippy at this revision | pass — the connection is looked up by id, its own model is the fallback; a keyed connection waits for the connection UI |
| A provider can be named for the next run only; that run spends it and the project's assignments are untouched | workspace tests + native clippy at this revision | pass — the control is on the Models page and the start path spends the override with a plan of exactly its own snapshot |
| The Models page lists the project's assignments (surface, rank, provider) as a record, not only as an "In use" marker | workspace tests + native clippy at this revision | pass — the list renders from the stored rows after a refresh |
| The Models page lists saved connections (name, id, endpoint), so an endpoint used as `conn-<id>` is visible | workspace tests + native clippy at this revision | pass — the panel renders from the stored rows after a refresh |
| A connection can be added: the record is saved, listed, addressable as `conn-<id>`, carries no credential, and nothing is contacted by saving one | session tests (`tests/connections.rs`, 2 tests) | pass — saved and listed; a nameless or URL-less connection is refused and nothing is stored |
| A provider can be assigned to the final report stage alone, from the page | workspace tests + native clippy at this revision | pass — writes `stage-final-report` rank 0 for the open project and marks the control when it is set |
| A run uses a stage-level assignment | — | **not verified** — the resolution path and the two-provider run are proven (see the row above), but no run has been observed reading a stage-level assignment from the store: no local model is loaded here and a subscription run would spend the operator's quota |
| Any OpenAI-compatible server works as a provider — LM Studio, llama.cpp, vLLM, Ollama's own `/v1` — detected from the endpoint instead of assuming Ollama | live probe + unit (`openai_frames`, 11 tests) | pass — streamed answers from both servers here; frames, key header, error shapes, catalogue and cancellation pinned against a loopback stand-in |
| Whole test suite on Apple silicon hardware — measured **before** the host upgrade, macOS 26.5.2 (2026-11-24), re-run on 27.2.1 | run over SSH on a real Mac mini; transcript `docs/evidence/macos/20261125T023619Z/` | pass — 246 passed, 0 failed, exit 0 on both OS versions |
| macOS bundle script: version templated from `PFL_VERSION`, `docs/evidence` excluded — macOS 27.2.1 (2026-11-25) | run on the same Mac: `bundle.sh`, recorded in `docs/evidence/macos/20261125T023619Z/` | pass — plist `0.2.0`; `Resources/docs` present, `docs/evidence` absent |
| The non-GUI product on macOS arm64 — macOS 27.2.1 (2026-11-25) | run on the Mac mini: pipeline, revisions, package, inspect, validate-claims; transcript `docs/evidence/macos/20261125T023619Z/` | pass — 4 workflows/19 stages; 8 package files, 7 manifest hashes matched; CSV starts with the UTF-8 BOM |
| macOS native build and app bundle on real hardware — macOS 27.2.1, Xcode 27.2 (2026-11-25) | run: transcript `docs/evidence/macos/20261125T023619Z/` | pass — Mach-O arm64 binary; 21 MB `.app`, version `0.2.0`, `docs/evidence` absent, ad-hoc linker-signed (not Developer ID, not notarised) |
| The bundled macOS app launches, creates its profile and quits cleanly — macOS 27.2.1 (2026-11-25) | installed: `open -n`; transcript `docs/evidence/macos/20261125T023619Z/` | pass — schema v1 with `run_sequences`, 0 projects/runs, quit via AppleScript |
| The bundled macOS app opens an existing workspace — macOS 27.2.1 (2026-11-25) | installed: seeded 1 project / 4 runs, launched; transcript `docs/evidence/macos/20261125T023619Z/` | pass — process alive, counts unchanged; profile removed afterwards |
| Interactive UI acceptance on macOS (driving the window) | — | **blocked — harness** — the UI harness is PowerShell/UIAutomation and does not run on macOS; AppleScript automation needs an Accessibility grant on that machine |
| Current source documentation checks, not historical installer freshness | focused positive/negative checks (`scripts/check-documentation.py`), semantic review + local `scripts/render-mermaid.cjs` | pass — D01–D11 source corrections; six offline figures. Local render is not proof of deployed Mermaid 10 loading or visual quality, and the old signed beta retains older docs |
| This matrix checks itself in CI: row counts/evidence paths, fixed stale phrases, suffix wording, nonempty tables, matrix/manifest versions and candidate runtime-source equivalence | run (`scripts/acceptance-check.ps1`) + CI step | pass — negative cases reject bad counts, evidence paths, claims and runtime drift; this is not installer-doc freshness or publication approval |

## Open defects

This section once read **"None. F-001 to F-077 are closed."** That was false. An independent review of
that revision reported seven defects with locations; each was then fixed, and each is **closed by a
test that was run with its fix removed and failed**, with the command and the output in the closure
commit's body. The seven rows below are the evidence, not a list of open items:

- **Closed at `c6e6546`:** `Resume` calls `ensure_idle("resuming")`, and `WorkflowService::resume` refuses while any job is owned. Tests: `resuming_while_another_run_is_in_flight_is_refused_and_sends_nothing` (desktop) and `resuming_is_refused_while_any_run_is_in_flight` (workflow); each was run with its guard removed and failed, with the output in that commit's body. The desktop test also asserts the provider call count and the run outcome are unchanged.
- **Closed at `98ecef5`:** Copy writes the selection and Cut writes then deletes it, both through `clipboard_payload` in `crates/pfl-desktop/src/editor.rs`, which returns `None` for a masked field or an empty selection. Tests: `editor::clipboard_tests` (masked, empty, ordinary); the masked one was run with the mask gate removed and failed (`left: Some("sk-ant-session-only")`, `right: None`), output in that commit's body.
- **Closed at `e306416`:** both children of the report label branch take their colour from `report_label_color()`, which is `theme::DOC_TEXT` and is not `theme::DOC_BG`. Test: `native::report_colour_tests::report_labels_are_not_drawn_in_the_page_colour`; it was run with one child reverted to `theme::TEXT` and failed (`left: 1`, `right: 2`), output in that commit's body. The test also requires exactly two uses of the helper and no `theme::TEXT` inside `report_runs`.
- **Closed at `e0f11be`:** `StartGate` carries `mode_chosen`, `start_block` refuses with the session's words, and the compliance button goes through `gate_blocks`. Tests: `state::mode_gate_tests::a_start_with_no_mode_is_refused_in_the_same_words_as_the_session` and `compliance_start_without_a_mode_is_refused_and_creates_no_run`; both were run with their guard removed and failed, outputs in that commit's body. The session test also asserts no run row and no provider call.
- **Closed at `c03502e`:** `SqliteStore` records whether `run_sequences` exists (probed once at open through `sqlite_master`), and the two read queries plus `sequence_of` fall back to the payload's own counter when it does not; the read-only path still never migrates. Tests: `a_v0_1_0_database_reads_read_only_and_is_not_modified` and `the_read_write_path_migrates_the_same_file_and_agrees` (`crates/pfl-storage/tests/v01_read.rs`). The first was run with the probe disabled and failed with `Storage("no such table: run_sequences")`; the test also compares the file's bytes before and after the read.
- **Closed at `46771a2`:** the cross-argument rules are `validate_args`, a pure function, and `serve` may omit `--addr` (the loopback default is taken). Tests: `tests::serve_without_addr_is_accepted_and_other_commands_may_not_pass_one`, `tests::pause_fixture_still_requires_a_stage_and_the_others_still_refuse_it`, and `serve_takes_the_loopback_default_when_no_addr_is_passed`, which starts the binary and requires a 200 from `127.0.0.1:4330/api/health`. With the old condition restored the unit test failed (`left`/`right` on the refusal) and the integration test failed with "serve did not answer on 127.0.0.1:4330 within 20s"; outputs in that commit's body.
- **Closed at `c6e6546`:** the `Resume` comment is finished. A comment, not behaviour; no test applies.

All seven are closed, so the `open defect` count reads 0 because the work is done, not because the
list was deleted. A zero is still not evidence on its own, and neither is the checker's rule against
describing unfinished work: that rule is **pattern-based**, rejecting four fixed phrases
(`scripts/acceptance-check.ps1`), so satisfying it says nothing about completeness. What is evidence
is the seven entries above, each naming a test that was run with its fix removed and failed, at the
commit quoted.

The navigation defect is closed: the rail is a tab list, each item is a tab, and the UI
harness measures it as `TabItem` with `SelectionItemPattern` (38/38).
### Decision: one run at a time, in one process (recorded at `5f013c0`)

`start_locked` now refuses while any job is owned, not only while the same project owns one, so two
paid runs cannot be in flight at once through the CLI or the API either. The consequence is that
**concurrent projects are not supported by this build**: starting a run in project B while project A
is mid-run is refused with "another run is still active; finish or cancel it before starting one".
The window already behaved this way through `ensure_idle`; this makes the service agree with it.
Test: `a_second_project_cannot_start_while_a_run_is_in_flight` (crates/pfl-workflow/tests/workflow.rs),
run with the project-only guard restored and failed with `a second project must not start while a run
is in flight`, output in that commit's body.

### Part 3 dispositions (the secondary list from the review)

Each item is fixed with a test or carries its reason. A list, not a table: a table here was read
by the checker as matrix rows and its status words were rejected.

- **Long-lived token accepted as `?token=` on every route** -- **fixed at `afd44ca`** -- honoured on GET reads only, refused on anything that mutates. Test: `a_query_string_token_is_accepted_on_reads_and_refused_on_writes`; run with the rule removed and failed (`left: 422, right: 401`), output in that commit's body.
- **Download token not bound to a run or format** -- **fixed at `65e6c5c`**: the token is stored and checked as (run_id, format, expiry), the mint endpoint refuses without both names, and the export route compares what it names. Test: `a_download_token_opens_only_the_run_and_format_it_names`; run with the binding removed and failed (`left: 200, right: 401`, "a token for markdown must not open html"), output in that commit's body.
- **No Origin/Sec-Fetch-Site check on cancel** -- **fixed at `ad5ef2e`**: a mutating request is refused when `Origin` names another host or `Sec-Fetch-Site` says cross-site/same-site; no Origin, `same-origin` and `none` are allowed, so the CLI and a direct navigation still work. Test: `a_foreign_origin_cannot_reach_a_mutating_route`; run with the check removed and failed (`left: 404, right: 403`), output in that commit's body.
- **`pfl_api::serve` has no loopback guard** -- **fixed at `b6fb908`**: `check_bind` refuses a non-loopback address unless `allow_remote` is passed, and `serve` is `serve_with(..., false)`. Test: `bind_tests::a_non_loopback_bind_is_refused_unless_allowed`; run with the guard removed and failed ("0.0.0.0:4330 must be refused without allow_remote"), output in that commit's body. The CLI keeps its different rule -- remote allowed when `PFL_API_TOKEN` is set -- unchanged and recorded here as a decision.
- **"Approve paid Cloud request (this run)" is not per-run** -- **closed at `c9d0f09`**, after being false from `80f93be` until then: that commit cleared the approval before building the request, so every Cloud start from the window carried `paid_provider: false` and was refused, and `Regenerate` never consumed the approval at all. All three spending paths now go through `consume_approval`, which captures then clears. Test: `native::approval_tests::one_approval_is_carried_once_and_then_cleared`, a state test that replaces the source scan which passed while the behaviour was broken; run with the ordering bug restored and failed (`left: (false, false)`, `right: (true, false)`), output in that commit's body. Intended consequence: the cost confirmation panel disappears as a paid run begins, because it is a pre-run disclosure. Second consequence: the approval is consumed on the click, so a start the session then refuses — a run that began in another view, a store error — leaves the operator unapproved and they must approve again; it fails toward not spending, and the window says which refusal it was.
- **`send()` leaves `pending` set on failure** -- **fixed at `37aaf78`**: the failure path clears `pending`, matching what the `Reply::Error` arm already did when a reply does arrive. Test: `native::pending_tests::a_request_that_cannot_be_queued_does_not_leave_the_window_pending`; run with the clear removed and failed ("the failure path of send must clear pending"), output in that commit's body. Source-level, like D3.
- **Vertical navigation ignores soft wrap** -- recorded, not fixed. `vertical` moves by logical line, and moving by display line needs the renderer's wrap width, which the input computes at paint time and does not keep in a form a headless test can drive. A pure wrap model of my own invention would move the cursor by a rule the screen may not follow -- a quieter version of the same bug -- so it is left as it is rather than guessed at.
- **Editor gaps (paste cap, IME redo, Tab/Enter, aria_value)** -- **partly fixed at `bb708d6`**: an insertion is capped at `MAX_INSERT_CHARS` on a grapheme boundary, and an empty replacement of an empty range no longer clears the redo stack. Tests: `editor::clipboard_tests::a_paste_is_capped_at_a_grapheme_boundary` and `an_empty_replacement_keeps_the_redo_stack`; both were run with their fix removed and failed (`105000` vs `100000`; `""` vs `"hello"`), outputs in that commit's body. **Recorded, not done:** the Tab/Enter asymmetry and exposing `aria_value` both need the accessibility layer, which this session cannot drive.
- **Cost rates by family substring** -- **fixed at `e073809`**: the table lists exact model ids with the date the rates were recorded (2026-11-27) and returns `None` for anything else, which the window renders as "no rates are configured". Test: `cost::tests::a_model_that_is_not_listed_is_refused_rather_than_given_a_family_rate`; run with the family matching restored and failed (`left: Some(3.0/15.0), right: None` for `claude-sonnet-4-6`), output in that commit's body.
- **Rollback claim** -- **narrowed at `b6c31f3`** to what the proof covers: `runs` keeps five columns so an older build can read and insert the rows it knows, and a run left mid-stage is read at the newer of the payload's counter and the side table's. Test: `a_rollback_read_takes_the_newer_of_payload_and_side_table` (`crates/pfl-storage/tests/rollback_claim.rs`); run with the newer-of-two replaced by the payload's value and failed (`left: 0, right: 4`), output in that commit's body.
- **Harness honesty (`scripts/ui-acceptance.ps1`)** -- fixed: the header now says that SendKeys is used for controls with no pattern and that those steps need focus, and the check that followed a force-kill no longer calls it a clean exit.
- **Real-data research refusal test measured another rule** -- fixed in this commit: `a_refused_start_makes_no_research_call` asserted only `is_err`, and its replay provider cannot carry real-invention data at all (`recorded replay produces synthetic output`), so the replay rule answered first and the research rule was never reached. The fixture now uses a local provider under the Full profile, where real data is permitted and the research question is the only one left, and the assertion names the refusal it expects. Run with the research rule disabled, the start is not refused at all: it runs and queries PatentsView, recording a verified reference against text that must not leave the machine -- the guard is load-bearing, not decorative.
- **Exit-code sentence (`docs/API-CONTRACTS.md:80`)** -- fixed: it now states both, 3 (desktop) and 1 (CLI), and adds that the desktop uses 1 for other failures and 2 from a non-native build.

### Closure record for the seven defects

Each closure above was verified twice: the test was run with its fix removed and failed (command and output in the
commit body), and then run again with the fix in place and passed. **Strength differs and the record says which:** D1, D5
and D6 rest on behaviour-level tests; D2 and D3 rest on value-level unit tests, with the handler and
the rendered branch respectively confirmed by reading the diff; D4 has a state test for
`start_block` plus a session test, with the button wiring read from the diff; D7 is prose. The suite stood at 380 passing tests
with 0 failing and 2 ignored when the last defect closed (`b6c31f3`), the checker passed 13/13, and CI was green at run 46078046563 -- which is
the chore commit `e790a05`, not `b6c31f3` itself; the code that run tested is `b6c31f3`. The Part 3 list above is complete: ten items
fixed with tests, two recorded with their reasons.

> **Where this record was wrong, 2026-11-27.** The approval work landed at `80f93be` and was reported as fixed. It was not:
> the flag was cleared before the request was built, so paid Cloud starts from the window were refused with
> `paid_provider: false` from that commit until `c9d0f09`, and `Regenerate` never consumed the approval at all. No test in that
> batch could see it, because the test was a source scan -- the same hazard its own commit message had described. An
> independent review found it by reading the order of three statements. The scan was deleted and replaced by a state test;
> the record for that item now says what went wrong rather than only that it is closed.

## Decisions that remain Scott's

1. **Version — decided: 0.2.1.** The crates, the installer's `AppVersion`, the manifest and
   `docs/RELEASE-NOTES-0.2.1.md` all say 0.2.1, so the artifact name is no longer an override.
2. **Signing route — decided.** CivicCast signs the app first and the rebuilt installer second.
   No credentials or setup are required from Scott or in this repository. Exact runs/hashes and
   any rejected candidate are in `docs/RELEASE-MANIFEST.md`; macOS has no Developer ID certificate.
3. **Publication — decided.** Windows, Apple Silicon and Linux x64 v0.2.1 are published
   as-is at Scott's explicit request, without new app tests. Older public v0.1.0 is preserved.
   The later silent host setup/removal is not a clean-guest or interactive application pass.
4. **PatentsView key.** One live query would close the last Phase C row.
5. **Migration authorization and a real database copy.** That closes Phase E2.
6. **Linux.** The public archive reuses the exact-tag CI identical ELF. The fresh archive
   has no launch or clean-desktop/interactive test; publication does not close that gap.
7. **The `impl/*` branches.** Keep or prune; deciding is not reversible without their SHAs.
## What this document does not claim

- That the candidate is installed acceptance on macOS or Linux.
- That this documentation refresh/final-beta validation contacted a live provider; historical probes retain their dated scope.
- That a real legacy database has been migrated.
- That HTTP integration coverage is an installed or live API cutover.
- That current source documentation is embedded in immutable Windows/Mac/Linux archives.
- That local Mermaid rendering proves the live site's CDN loaded or looks identical.