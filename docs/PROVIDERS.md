# Providers: how this build chooses a model

Applies to the **0.2.2 source and public Windows x64, Apple Silicon and Linux x64 release**.
This describes controls and limits, not live verification of every provider on the exact
release bytes. See [STATUS.md](STATUS.md) and [RELEASE-MANIFEST.md](RELEASE-MANIFEST.md);
source-doc updates do not rebuild or recertify immutable archives or bundled doc snapshots.

> **Installed v0.2.1 warning.** An installed 0.2.1 copy can treat an
> Ollama cloud-backed model at a loopback address as Local. Its fallback history
> can also stamp the first rung rather than the answering provider. Those labels
> are not proof that prompts stayed on-machine. Version 0.2.2 adds the positive
> GGUF check and per-call attribution described below, but it has not replaced
> any installed app unless you upgrade. See
> [current status](STATUS.md#shipped-model-picker-and-locality-repair).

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
| `local-lmstudio` / `local-ollama` / `local-llamacpp` | not established by loopback alone | not established by an address | a local endpoint may proxy elsewhere; released Ollama classification has the warning above |
| `replay` | no | no | recorded fixtures; cannot carry a real invention |

## The rules that are enforced, and where

**One consent rule** (`service.rs::data_rule_violation`) covers every kind, because the question is
not "is this Cloud" but "does this run leave the machine, and is this provider metered". A
subscription program runs locally but its prompt does not; a hosted API bills per token.
A Local-classified server is treated as on-machine by that rule, subject to the trust
limits below. Tests cover the matrix by kind; credential presence is not consent.

**Consent checks declared provider kinds**: a run with real-invention data is refused
for an off-machine kind before its program/request starts. The released Ollama
classification gap can wrongly call a cloud-backed model Local; do not extend the
kind-level tests into a blanket guarantee for the published app.

**No model acquisition:** discovery reports `loaded` where the server says so. The application
issues no pull/load/unload request. Use a model already loaded by the operator; a server's own
behavior on a chat request is not an application-side readiness guarantee.

**Loopback is an address, not proof of local execution:** Ollama refuses remote
endpoints, but its loopback server can still offer cloud-backed models. The
0.2.2 repair requires confirmed local GGUF metadata without remote/ambiguous
markers before each Ollama generation, including equivalent `/v1` routes; refusal
does not silently fall back. A generic proxy can lie about metadata or forward
requests, so this is not cryptographic or network-path attestation.
An OpenAI-compatible remote URL is Cloud-classified and cannot carry real-invention
data. Subscription CLIs are also off-machine.
Research is a separate per-run opt-in and refuses real data, even with replay or local generation.

**Exact conservative Ollama policy in the repair:** `/api/show` must report
`details.format = "gguf"`, a nonblank `model_info["general.architecture"]` and a
positive integer `model_info["general.parameter_count"]`. `remote_host` and `remote_model`
must be absent or exactly empty strings. Nonempty strings identify remote execution;
null, boolean, array and whitespace-only markers are not evidence of absence and
are denied. Older/incomplete metadata and non-GGUF formats remain Unverified and
blocked even when the operator believes they are local. Names, loaded state and
loopback alone cannot pass this policy. Metadata requests carry only model identity,
use no proxy or redirect, and are repeated before generation.

Discovery checks at most four Ollama model records concurrently, within a four-second
classification budget; unfinished records stay Unverified. Listing does not authorize
generation. Configure checks the chosen model lazily, and generation checks it again.
Distinct trusted generic loopback adapters retain access under their adapter/address
classification, **not** Ollama GGUF verification. They and arbitrary forwarding
proxies remain a trust boundary, not a promise about the final inference location.

**Discovery has a bounded side effect:** Models → Refresh probes servers and CLI sign-ins. It
may start an installed-but-stopped Ollama with `ollama serve`; it leaves a running server alone,
never installs Ollama, and does not stop that server on application exit.

**One sign-in at a time**: two Codex device flows print two codes and only one works.

## Using it

### Shipped route and attribution contract

The repair keeps these facts separate rather than deriving them from one green badge:

| Record | Meaning | Not proof of |
|---|---|---|
| `ModelLocality` (`Local`, `Cloud`, `Unverified`) | Discovery policy result: positive local metadata for Ollama; trusted adapter/address classification for distinct generic loopback servers | GGUF verification of every adapter, an arbitrary proxy's trustworthiness or a future inference request |
| Configured Setup baseline | The default execution policy/provider | Which assignment, override or fallback will answer |
| Selected assignment / next-run override | Requested routing choice, subject to construction and consent | A completed generation |
| `RunInput.provider` | Immutable starting provider snapshot | Every provider actually tried or answering every stage |
| `RunInput.provider_plan` | Allowed provider snapshots, including configured fallback rungs in the repair | An attempted-route ledger |
| `Checkpoint.provider` | Recorded successful responder for that stage in the repair; absent in some older data | A guarantee about old first-rung snapshots or failed earlier attempts |
| `ExecutionLocation` (`Local`, `Cloud`, `Unverified`, `Replay`) | Recorded provider-kind classification; missing checkpoint provider is Unverified | Independent network-path attestation |

Subscription CLIs are **Cloud/off-device**, not Local just because their process runs
here. Replay is recorded output with no live model generation, not a local model.
A mixed-stage run must not inherit the last stage's location for the whole run.
Some older nonempty checkpoint snapshots name the configured first rung rather
than the actual responder; absence is not the only historical uncertainty.
Compatibility decoding also normalizes an unknown stored provider kind to Replay
so it cannot silently contact a new destination. That lossy historical fallback
is not proof the old run actually used fixtures or made no live request. A newly
configured explicit Replay mode is a separate, known no-model-inference choice.

`Provider::generate_with_attribution` returns the response and its per-call
provider snapshot without a second inference call. `Provider::plan` defaults to
one snapshot; a ladder supplies all its rungs. The complete plan is subject to
consent before execution. An explicit `Error::Locality` must stop before string
timeout/auth/malformed-output classification can trigger a fallback.

These are source-repair contracts under validation. They do not update the public
v0.2.1 app or reconstruct an old network-attempt history.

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

Stage assignments override a constructible workflow choice. The repair recognizes all nineteen
stage IDs, rather than only the original feasibility list, and constructs stage routes only
for the workflow being started. An unrelated workflow's stage choice is not part of this run's
plan. Both plain and selected-revision starts resolve routing afresh, so an expired one-shot
override cannot become a later baseline. That core routing support does not add a complete
nineteen-stage picker to the window. The configured baseline mode and its UI consent gate
must still be satisfied. End-to-end live routing/fallback verification remains unverified.

The repair's Local picker tag is **Local · allowed by current checks**, not a
per-model GGUF or network-path guarantee for every adapter. Catalogue requests and
success/failure replies carry the exact endpoint plus a request ID. The picker
discards superseded replies, including an older refresh of the same endpoint;
endpoint path case remains significant.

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