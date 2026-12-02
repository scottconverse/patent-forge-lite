# API contracts, CLI behaviour and DSH compatibility

**Applies to:** the 0.2.1 source tree on `main` (2026-11-29).
[Windows x64, Apple Silicon and Linux x64 v0.2.1 are published](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.1).
Version labels are not interchangeable:
`0.2.1` labels the app/source, `v0.2.1` the three-platform release, `v0.1.0` the historical
release, storage schema version 1 the database
format, and `CONTRACT-V0.md` the foundation history. None is an API protocol
version, and this document renumbers none of them. This file is a maintainer
reference and is not installed; `docs/API.md` is the installed protocol guide.
Editing either file in source does not alter the tagged API guide in the published
signed Windows installer or the `d814613` Mac/Linux doc snapshots. The CLI/API server is
not bundled in any desktop download. No archive is rebuilt or recertified for these corrections.

**2026-11-30 working-tree repair:** Ollama locality validation and per-call
attribution are under validation, not a new protocol/schema or published app.
The installed/public v0.2.1 still accepts a cloud-backed Ollama model through a
local address and can store first-rung fallback attribution. Loopback and old
snapshots are not privacy proof. The new contract rechecks positive local GGUF
metadata before each native/equivalent `/v1` Ollama generation and sends no
inference prompt when locality is Cloud or Unverified. Metadata probes carry
only model identity. Generic proxies remain outside any locality guarantee.
See [current status](STATUS.md#unreleased-model-picker-and-locality-repair).

## Current contract (2026-11-29)

### What is verified, and how

| Surface | Evidence | Scope |
| --- | --- | --- |
| Reads: health, projects, one project, history, run, events, report, markdown export, 404 for an unknown project | `scripts/api-proof.ps1` against a real `pfl-cli serve` over a file-backed synthetic workspace; JSON per run in `docs/evidence/api/` | Loopback, open mode (no token). The archived runs are 2026-11-22 to 2026-11-24, before the current query-token, download-token and origin changes: treat them as endpoint evidence, not as proof of today's auth. |
| The same read paths except history and the 404 case; exports in markdown, html and docx | `crates/pfl-api/tests/api.rs` | Real HTTP on an ephemeral loopback port, in-memory SQLite and the recorded-replay provider. |
| Writes: create project, save intake, start, resume, cancel, mint a download token | `crates/pfl-api/tests/api.rs` | Same scope: ephemeral loopback HTTP, in-memory store, replay provider. Not a real workspace, not a live provider, not a remote client, not a manual run. |
| Query token on GET accepted and on a write refused; download token limited to one run and one format; foreign `Origin` or cross-site hint on an authenticated mutation refused | `crates/pfl-api/tests/api.rs` | Same in-memory/replay scope; headers are set by the test client, not by a browser. |
| Process start, stdout banner, tokenless health/project reads | `crates/pfl-cli/tests/fresh_process.rs` | Real CLI process, ephemeral port, open mode; no writes. |
| Non-loopback bind refused | `check_bind` unit tests in `crates/pfl-api/src/lib.rs` | `0.0.0.0`, a LAN address and `[::]` are refused unless the caller passes `allow_remote`. The CLI applies its own rule: a routable bind requires `PFL_API_TOKEN`. |
| CLI command inventory and exit codes | `crates/pfl-cli/src/main.rs` | Source reading, not a recorded run. |

"Covered by an integration test" below means the handler and guard were exercised
over real HTTP. It does not mean anyone ran it against a real install, a
file-backed workspace, a live provider or a remote host; none of that is claimed.

### HTTP surface

Started by `pfl-cli serve --workspace <initialized synthetic dir> [--addr <host:port>]`;
the default address is `127.0.0.1:4330`. The route set is the one in
`crates/pfl-api/src/lib.rs` (`router`).

| Method | Path | Evidence | Notes |
| --- | --- | --- | --- |
| GET | `/api/health` | api-proof, fresh process, api.rs | Also behind the guard when a token is set. |
| GET | `/api/projects` | api-proof, api.rs | Projects with their intake. |
| GET | `/api/projects/{id}` | api-proof, api.rs | 404 for an unknown id. |
| GET | `/api/projects/{id}/history` | api-proof | Run snapshots, oldest first. |
| GET | `/api/runs/{id}` | api-proof, api.rs | One snapshot. |
| GET | `/api/runs/{id}/events?after=N` | api-proof, api.rs | Read-only cursor. |
| GET | `/api/runs/{id}/report` | api-proof, api.rs | `{runId, version, markdown}` for the saved report. |
| GET | `/api/runs/{id}/export?format=FORMAT` | api-proof (markdown), api.rs (markdown, html, docx) | `markdown` default; `md` and `word` aliases. |
| POST | `/api/health/download-token` | api.rs | JSON `{run_id, format}`; mints a single-use token, no other effect. |
| POST | `/api/projects` | api.rs | JSON `{intake}`. |
| POST | `/api/projects/{id}/intake` | api.rs | JSON `{intake}`. |
| POST | `/api/runs` | api.rs | Start a workflow; dependent workflows return 400 until their prerequisites complete. |
| POST | `/api/runs/{id}/resume` | api.rs | Body is the authorization object itself. |
| POST | `/api/runs/{id}/cancel` | api.rs | No body. |

Authentication, token scope, origin rule and error shapes are defined in
`docs/API.md`; the tested facts are: a bearer authorizes both reads and writes (the
same guard runs before routing), the long-lived token as `?token=` works on GET
only, a download token opens one export for its exact run and format, and a
foreign `Origin` or cross-site fetch hint on an authenticated non-GET is a 403
with `code: "cross_origin"`.

### CLI behaviour

Every accepted command is listed; the usage text is generated from the same list.

| Command | What it does | Live provider? |
| --- | --- | --- |
| `replay` | Feasibility workflow over a new or empty synthetic workspace; writes the report and HTML. | no — recorded replay |
| `resume` | Reopens a marked synthetic fixture and resumes its saved run. | no — recorded replay |
| `pause-fixture` | Runs the fixture paused at `--stage 1..6`, to exercise recovery. | no — recorded replay |
| `import-replay` | Migrates a synthetic legacy fixture, then runs a new analysis beside the preserved one. | no — recorded replay |
| `pipeline` | Runs all four workflows in dependency order over one synthetic project. | no — recorded replay |
| `serve` | The HTTP surface over an already initialized synthetic workspace. | no — recorded replay, no research source |
| `live` | All four workflows against an explicitly selected loopback Ollama endpoint/model, synthetic intake only; the unreleased guard must confirm model locality. | yes — inference, not proof of locality from an address alone |
| `inspect` | Read-only project/run inventory of an existing `--database`; refuses a missing file. | no |
| `validate-claims` | Structural claim checks on `--file`; exits 1 when errors are found. | no |
| `package` | Handoff package with a hash manifest for the selected revisions. | no |
| `save-revision` | Saves an edited claims/application document as a new revision. | no |
| `models` | Prints the provider catalog and what this machine can reach; with `--endpoint`, lists models from that loopback runtime; with `--set-surface`, `--provider`, `--rank`, `--project` and `--database`, writes a provider assignment. | no inference; server/model metadata and CLI sign-in probes |
| `usage` | Per-run token usage and unknown-count summary from stored history. | no |
| `revisions` | Lists document revisions for the marked workspace. | no |
| `diff` | Text diff between two revisions of one project. | no |
| `legacy-fixture` | Writes a synthetic legacy SQLite fixture to `--out`. | no |
| `legacy-preview` | Read-only preview of a synthetic legacy fixture. | no |
| `migrate` | Copy-first migration of a synthetic legacy fixture into a new workspace; the source is not edited. | no |
| `settings` | Reads or sets the setup profile in `--database` (`--profile` takes full or lean, `--mark-chosen` records the choice). | no |

Two rules the CLI enforces rather than documents:

- **Replay versus live.** `replay`, `pipeline` and `serve` never contact a model
  provider. `live` refuses a non-loopback endpoint, never downloads a model and
  never falls back. The unreleased locality guard additionally requires positive
  local GGUF metadata without remote/ambiguous markers before each Ollama generation;
  listing/configuration is not cached permission to infer. `--research-endpoint`
  is loopback-only as well.
- **A failed listing is an error.** `models` reports an unreachable runtime as
  unreachable, never "no models", and a failed legacy read is never "nothing to
  import".

Exit codes: the CLI exits 1 for every failure. The desktop exits 3 only for a
second instance on one workspace, 1 for any other failure, and 2 from a build
without the native feature.

## DSH launcher compatibility

The `patentforge` skill drives this build through `pfl-cli serve`. Compatibility
rests on the read rows above: health, project and run reads, reports, events and
exports. The skill's entry points fall inside that set. Writes are not part of the
compatibility claim.

Known limits, stated plainly:

- Write endpoints are covered by integration tests only (in-memory store, replay
  provider). They have not been exercised against a real file-backed workspace, a
  live provider, a remote client or a manual run. Reads are the part proved by
  `api-proof.ps1`, and that proof predates the current auth changes.
- The bearer is accepted on every route, including `/api/health`, so a health probe
  must send it when `PFL_API_TOKEN` is set. The long-lived token as `?token=` is
  accepted on GET reads only. A one-time download token opens one export for one
  run and one exact format; it is single-use, five minutes, and consumed even if
  that export then fails.
- Without a token the server is open on loopback. A request whose `Host` is not
  loopback is refused with 401; that blocks a DNS-rebinding hostname. It is not an
  `Origin` check: the tokenless branch runs no origin rule, so a direct
  `http://127.0.0.1` request from another page passes the Host check and the server
  does not distinguish that page from a local client. With a token, an
  authenticated non-GET carrying a foreign `Origin` or a cross-site/same-site
  `Sec-Fetch-Site` is refused with 403.
- The stock `serve` installs a recorded-replay provider and no research source. It
  cannot reach a live model or a prior-art service. `authorization.research` is
  recorded but performs no query, and references come from the request body. A
  library host that supplies a `ResearchSource` is a different wiring.
- Remote access is not supported as a product. A token makes an exposed bind
  possible; the bind is plain HTTP with no TLS, and that is not a supported
  configuration.
- Two builds cannot share a workspace: the second is refused with exit code 3
  (desktop) or 1 (CLI). The desktop exits 3 only for that refusal, 1 for any other
  failure, and 2 from a build without the native feature; the CLI exits 1 for every
  failure.

## Not proven here

- A live PatentsView query (needs a key); the stock CLI has no PatentsView path.
- A migration of a real legacy database (needs authorization and a copy).
- Any HTTP write against a real file-backed workspace or a live provider, and any
  remote HTTP client.
- Download-token TTL expiry and replay timing. The run/format binding, single use
  and the five-minute constant are read from code and the binding is tested; the
  clock boundary is not.
- Browser cross-origin behaviour end to end. The server rule is tested with request
  headers, not with a browser, and the tokenless branch has no origin rule to test.
- The desktop's use of this surface. No crate depends on `pfl-api` except
  `pfl-cli`; external callers such as DSH reach it over HTTP.

## Document history

- **Before 2026-11-29 (superseded):** this file said every write path was
  unverified "because they change state", while also listing the same writes as
  verified by `api.rs`; it described `live` as one workflow, and it said the
  long-lived query token worked on every route. Those statements are retained here
  only as history.
- **2026-11-29:** writes, the query-token GET/write split, the download-token
  run/format binding and the authenticated-origin refusal are covered by
  `crates/pfl-api/tests/api.rs`. `live` runs all four workflows. The long-lived
  query token is GET-only, and the tokenless branch has no origin check. This
  revision separates handler-level integration evidence from the manual read proof
  and claims no live, remote or real-workspace run.
