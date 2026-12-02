# Cloud consent design

Status: **the window configures Cloud with a session-only key, and the service refuses a
paid run without per-run approval.** This is the configured Cloud-baseline contract,
not proof that an endpoint labeled Local cannot forward off-machine.
The published/installed v0.2.1 has the Ollama cloud-on-loopback gap and historical
first-rung fallback attribution. The 2026-11-30 locality/attribution repair is
unreleased working-tree work; see [current status](STATUS.md#unreleased-model-picker-and-locality-repair).

## What exists already

| Piece | State |
| --- | --- |
| Anthropic SSE adapter with terminal-frame and stop-reason validation | implemented, mock-verified |
| Engine refusal: `ProviderKind::Cloud` without `paid_provider` → error before any request | implemented, unit-tested |
| Engine refusal: real-invention data on Cloud | implemented, unit-tested |
| Usage records with unknown ≠ zero | implemented |
| Cost estimate from operator-supplied rates, with a stated basis | implemented |
| Model catalogue for local endpoints | implemented |

The desktop surface chooses Cloud, holds the session key and requires approval.
Configuration, the allowed provider plan and the provider that answers a stage
must remain distinct. A Local fallback answer does not prove an earlier approved
Cloud request sent nothing.

## Configured Cloud contract

1. **Mode selection.** Execution setup gains *Cloud* alongside Replay and Local. Selecting it does
   not send anything; it only records which provider family a later run may use.
2. **Key entry.** A masked field. Accepted on configuration only if non-empty and plausible
   (prefix and length sanity, no network check).
3. **Key storage.** The key must never appear in: run inputs, run snapshots, events, reports,
   exports, logs, or the package manifest. It is held in memory for the session and, if persisted at
   all, only in an OS credential store — never in the SQLite profile.
4. **Per-run confirmation.** Before starting, the desktop must state the model, the estimated cost
   and its basis (`Estimate::basis()`), or say *unknown* when usage cannot be priced. Proceeding
   requires an explicit affirmative action per run; a default is never paid.
5. **Refusal.** Declining sends **zero** requests and starts no run. Verified with the loopback mock
   by counting requests.
6. **Usage.** Recorded on the run as today, with unknown distinguished from zero.
7. **No implicit fallback.** A single Cloud provider has none. An explicitly
   configured ranked ladder can try consented alternatives for eligible failures;
   content/privacy/locality refusal must not advance it. The unreleased repair
   must include every rung in the permitted plan before generation and record the
   answering provider per call, without treating history as a network-attempt log.
8. **Profile interaction.** Lean permits Cloud and Replay but refuses Local.
   Full permits both subject to data/consent and model-locality checks.

## Key-retention policy

**Current policy: memory only; re-enter it each launch.** No profile/database
credential storage is authorized by this repair. The alternatives remain design
constraints, not implemented persistence claims:

| Option | Consequence |
| --- | --- |
| Memory only, re-entered each launch | Simple, no secret at rest, but annoying |
| Windows Credential Manager / macOS Keychain / Linux Secret Service | Convenient; requires platform code and a stated retention policy |
| Profile file | Rejected: the profile is copied to other machines and shipped in backups |

Saved connections do not imply complete OS-store key resolution or credential editing.
Subscription CLIs retain their own sign-ins; this application does not read their
credential files.

## Explicitly out of scope for this change

- No live paid call is made during development or acceptance. The refusal path and the request shape
  are proved against a mock; a real paid call needs separate authorization.
- No automatic model choice, no price scraping, no silent retry.
