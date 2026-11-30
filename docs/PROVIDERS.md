# Providers: how this build chooses a model

Applies to the **0.2.1 source and public Windows x64, Apple Silicon and Linux x64 release**.
This describes controls and limits, not live verification of every provider on the exact
release bytes. See [STATUS.md](STATUS.md) and [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md);
source-doc updates do not rebuild or recertify immutable archives or bundled doc snapshots.

## The shape

- **Registry** — `crates/pfl-workflow/src/registry.rs`. Pure: no I/O, no environment reads. Eight
  entries, each with a label, a detail line, a budget, and whether it is available. A new provider
  is an entry, not a new branch in five files.
- **Transports** — one per family: `cli.rs` runs the operator's own Claude, Codex and Gemini
  programs; `providers.rs` speaks Anthropic's API and any OpenAI-compatible `/v1` endpoint;
  `local_discovery.rs` finds servers on this machine.
- **Catalogue** — `catalog.rs` joins the registry, discovery and the CLI sign-in probes into one
  view. The Models page and `pfl-cli models` use that catalogue, though availability can change
  between scans and the desktop may have session keys the CLI does not have.
- **Ladder** — `ladder.rs`: an order, a failure taxonomy, and a receipt.

## What each kind means

| Kind | Leaves the machine | Metered | Notes |
|---|---|---|---|
| `claude` / `codex` / `gemini` | yes | no | the operator's signed-in program; no credential is read, stored or logged |
| `anthropic` / hosted OpenAI-compatible gateway | yes | yes | Anthropic uses a session key; general saved-connection key resolution is incomplete |
| `local-lmstudio` / `local-ollama` / `local-llamacpp` | no | no | loopback server and usable model; discovery reports loaded state where supported |
| `replay` | no | no | recorded fixtures; cannot carry a real invention |

## The rules that are enforced, and where

**One consent rule** (`service.rs::data_rule_violation`) covers every kind, because the question is
not "is this Cloud" but "does this run leave the machine, and is this provider metered". A
subscription program runs locally but its prompt does not; a hosted API bills per token; a local
server does neither. Tests cover the matrix by kind; credential presence is not consent.

**Data never leaves by accident**: a run with real-invention data is refused for every off-machine
kind before the program is started.

**No model acquisition:** discovery reports `loaded` where the server says so. The application
issues no pull/load/unload request. Use a model already loaded by the operator; a server's own
behavior on a chat request is not an application-side readiness guarantee.

**Local means loopback:** Ollama refuses remote endpoints. An OpenAI-compatible remote URL is
Cloud-classified and cannot carry real-invention data. Subscription CLIs are also off-machine.
Research is a separate per-run opt-in and refuses real data, even with replay or local generation.

**Discovery has a bounded side effect:** Models → Refresh probes servers and CLI sign-ins. It
may start an installed-but-stopped Ollama with `ollama serve`; it leaves a running server alone,
never installs Ollama, and does not stop that server on application exit.

**One sign-in at a time**: two Codex device flows print two codes and only one works.

## Using it

- **Models page** — open a project, then Refresh. **Use for every workflow** stores rank 0 for
  each workflow; **As fallback** stores rank 1. **Report only** assigns feasibility's final-report
  stage. There is not a complete nineteen-stage picker in the window.
- **Next run only** — the one-shot override is implemented. The actor consumes it for the next
  start without rewriting project assignments; provider construction can still fail or be unavailable.
- **Automatic for every workflow** clears workflow assignments only, not stage assignments.
  It does not start a provider search or invoke the registry's planned ladder by itself.
  Without a constructible workflow assignment, the configured Setup mode remains the baseline.
- **Command line** — `pfl-cli models` prints the catalogue; `pfl-cli models --set-surface
  stage-prior-art --provider claude --rank 0 --database … --project …` assigns one stage.
- **Configured fallback** — constructible workflow assignments are ordered by rank and wrapped
  in `LadderProvider`. It advances on quota, unavailable, lapsed sign-in, timeout, no output or
  unreadable output; content refusal, cancellation and unrecognized failures stop it.
  A single configured provider has no automatic fallback. Saved choices and approval requirements
  are not permission to send a real invention to an off-machine alternative.
- **Connection UI** — Save connection accepts a name/base URL and lists stored endpoints.
  It does not provide complete model/key editing, an assignment picker, or OS-store key resolution.
  Technical assignments can address `conn-<id>` with a model. Do not put keys in URLs.

Stage assignments override a constructible workflow choice. The desktop currently resolves those
stage rows over the original feasibility stage list; do not infer working nineteen-stage routing
from the broader registry/store surface list alone. The configured baseline mode and its UI consent
gate must still be satisfied. End-to-end live routing/fallback verification remains unverified.

## Remaining verification and limits

- **Live per-stage/fallback journeys remain unproven for the exact release.** A run carries a
  `provider_plan`, the service takes a stage resolver and the session precomputes providers.
  Checkpoint/provider fields and ladder helpers have automated coverage, not blanket proof of
  every configured combination or a complete fallback receipt in the window.
- **Hosted `openai`-compatible assignment by name.** `anthropic` builds from the session key, and a
  saved connection is usable as `conn-<id>` with a model; a connection whose key lives in the OS
  store is not yet resolved by the run path.
- **Gemini live call.** The transport is tested against its documented JSON; the live call is
  blocked on a Google sign-in or `GEMINI_API_KEY`.
- **Live calls need separate authorization**, not implied by choosing an available
  catalogue entry. Gemini sign-in/live use and live PatentsView remain deferred.

## Source and regression references

These are source/test locations, not claims that this documentation pass reran them. Dated logs
retain their original revision and platform scope; do not copy old test counts into current status.

- `crates/pfl-workflow/src/registry.rs` — list/registry agreement.
- `crates/pfl-workflow/tests/openai_frames.rs` — loopback streaming/error cases.
- `crates/pfl-workflow/tests/claude_cli.rs`, `codex_cli.rs`, `gemini_cli.rs` — capture-derived
  fixtures and fake programs; dated live evidence is not exact-release acceptance.
- `crates/pfl-workflow/src/local_discovery.rs` — discovery parsing and loaded-model selection.
- `crates/pfl-workflow/src/ladder.rs` — taxonomy, ladder helpers and configured adapter.
- `crates/pfl-storage/tests/assignments.rs` — assignments, connections, login rows.
- `docs/evidence/models/20261126T1130Z/` — the page as it ran on this machine.
- `crates/pfl-workflow/tests/login_manager.rs` — URL then finish, redacted failure, cancel,
  one attempt per provider, a late URL.
- `crates/pfl-workflow/src/ollama_supervision.rs` — a running server is never spawned, a
  spawn that never serves is a failure, one that comes up is reported started.
- `crates/pfl-domain/tests/checkpoint_provider.rs` — the provider field round-trips, and an
  older checkpoint without it still reads.
- `crates/pfl-desktop/tests/` — session state tests, including checkpoint ordering.