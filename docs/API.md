# Compatibility API

Patent Forge Lite exposes an HTTP surface that reproduces the legacy backend's
authentication contract. It is served by `pfl-cli serve` and implemented in
`crates/pfl-api`.

**Applicability.** This file describes the compatibility protocol in the 0.2.2
source tree on `main` (2026-12-02). Windows x64, Apple Silicon and Linux x64 0.2.2 are
[publicly released](https://github.com/scottconverse/patent-forge-lite/releases/tag/v0.2.2);
the CLI server is source-built, not bundled in any desktop download.
This online publication correction does not change the immutable API guide in a
published Windows installer or the bundled Mac/Linux doc snapshots. Use the
[current online manual](https://github.com/scottconverse/patent-forge-lite/blob/main/docs/USER-MANUAL.md)
for download/setup status; the post-publication install on Windows 11 and the headless Linux
run add no installed API or native acceptance proof.
Route names and the `patentforge-backend` health
string are protocol anchors; they do not change with the app version.

## Port policy

Lite never binds the legacy 4320-4324 range by default. `serve` defaults to
`127.0.0.1:4330`; pass `--addr 127.0.0.1:0` to bind an ephemeral port, in which
case the first stdout line is a JSON banner containing the exact address:

```json
{ "mode": "synthetic_recorded_replay", "listening": "127.0.0.1:51234", "authentication": "open" }
```

`serve` reads an already initialized synthetic workspace: the
`synthetic-workspace.json` marker must exist, name the synthetic format and point
at a database inside that directory. It installs the recorded-replay provider and
no research source, so the stock command contacts no model provider and no
prior-art service. It refuses a routable bind unless `PFL_API_TOKEN` is set.

## Authentication

The guard runs before every route, including `/api/health`. Three credential forms
exist:

- **Bearer, all routes.** `Authorization: Bearer <PFL_API_TOKEN>`. When a token
  is configured, this is the only form that can authorize a mutation.
- **Long-lived query token, GET only.** The configured token as `?token=` is
  accepted on any GET read, including an export URL. On a non-GET it is refused
  with `401` and a message that says to send the bearer header instead.
- **One-time download token, one export.** Minted (with the bearer when a token
  is configured) at `POST /api/health/download-token`; accepted only on
  `GET /api/runs/{id}/export`, and only for the run id and the exact `format`
  string it was minted with. It is random, single-use and expires after five
  minutes. The guard consumes it when it authorizes the request, so an export
  that then fails (unknown run, unknown format) uses the token up. It opens no
  other route, including other GET reads.

When `PFL_API_TOKEN` is unset the server is open on loopback: a request whose
`Host` is not loopback is refused with `401`, and no credential is required. In
that mode query tokens are ignored and any client that can reach the port is
trusted.

**Cross-origin rule.** When a request is authenticated with the bearer and is not
a GET, a present `Origin` whose authority differs from `Host`, or a present
`Sec-Fetch-Site` other than `same-origin` or `none`, is refused with
`403 {"message": "…", "code": "cross_origin"}`. A request with neither header (a
command-line client) is allowed. The rule lives in the authenticated branch only:
in tokenless open mode the guard checks the loopback `Host` and runs no origin
check.

With a token configured, missing credentials return `401` with
`{"message": "Authentication required. Set Authorization: Bearer <token> header.", "error": "Unauthorized", "statusCode": 401}`.
Wrong credentials return the same shape with `"Invalid authentication token."`.
Other errors return `{"message", "statusCode"}`; a `500` carries a fixed sentence
and leaves the detail in the server log. On a route that parses JSON, a wrong or
missing content type is `415`, malformed JSON is `400`, and a well-formed body
with missing or wrong fields is `422`.

## Routes

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/api/health` | Liveness. Shape: `{status:"ok", service:"patentforge-backend", timestamp}`. |
| POST | `/api/health/download-token` | Mint a one-time token for `{"run_id", "format"}`. |
| GET | `/api/projects` | List projects. |
| POST | `/api/projects` | Create a project from `{"intake"}`. |
| GET | `/api/projects/{id}` | Read one project. |
| POST | `/api/projects/{id}/intake` | Save the current intake. |
| GET | `/api/projects/{id}/history` | All runs for the project, any workflow. |
| POST | `/api/runs` | Start a workflow run. Body below. |
| GET | `/api/runs/{id}` | Read a run snapshot. |
| GET | `/api/runs/{id}/events?after=N` | Durable event cursor. Read-only. |
| GET | `/api/runs/{id}/report` | The saved report for that exact run/version. |
| POST | `/api/runs/{id}/resume` | Resume an interrupted run with a fresh authorization. |
| POST | `/api/runs/{id}/cancel` | Cancel owned work. |
| GET | `/api/runs/{id}/export?format=FORMAT` | Export the saved run as `markdown` (default), `html` or `docx`; `md` and `word` are accepted aliases. |

Every POST that carries data uses a JSON body (`Content-Type:
application/json`); `cancel` takes no body. For the JSON writes, a cross-origin
page cannot send that content type without a preflight, and this server answers
no CORS preflight.

### Start body

```json
{
  "projectId": "...",
  "workflow": "feasibility | claims | compliance | application",
  "idempotencyKey": "unique-per-project",
  "authorization": {
    "synthetic_data": true,
    "real_data": false,
    "local_inference": false,
    "paid_provider": false,
    "research": false
  },
  "priorArt": [{ "reference": "US 1234567 B2", "relevance": "why it matters" }]
}
```

`projectId` and `idempotencyKey` are required and `workflow` defaults to
`feasibility` (the slug or its display label, case-insensitive). Wrapper keys are
camelCase; `authorization` and each `priorArt` item use the domain's snake_case
field names (`synthetic_data`, `real_data`, `local_inference`, `paid_provider`,
`research`; `reference`, `relevance`, `title`, `source`, `publication_number`,
`filing_date`, `grant_date`, `assignee`, `cpc`, `url`, `verified`). `real_data`
defaults to `false`; the other authorization flags are required when the object
is present. If `authorization` is omitted entirely it defaults to all false, and
the core refuses the run for having no data declaration. A dependent workflow
returns `400` when its prerequisite analyses have not completed; it never
silently substitutes another run's output. With the stock `serve` provider, a
start must set `synthetic_data: true`: recorded replay refuses a real-invention
run.

### Resume body

`resume` takes the authorization object directly, not the start wrapper:

```json
{ "synthetic_data": true, "local_inference": false, "paid_provider": false, "research": false }
```

The retry is judged on this authorization, not the one recorded on the original
attempt.

### Download-token body

```json
{ "run_id": "<run id>", "format": "markdown" }
```

The response is `{"token": "..."}`. `run_id` and `format` are snake_case, and a
blank value is a `400`. The export request must use the same `format` string: a
token minted for `markdown` does not open `?format=html`, and `docx` and `word`
are different strings even though both export Word.

### Intake

The `intake` object is the one the desktop saves: `title`, `description` and
`technical_field` are required snake_case strings; `context` is optional and
carries the nine invention fields. `description` must be at least 50 words (the
same minimum the desktop applies); a shorter one is a `400`.

## Deliberate differences from the legacy service

- The service string in `/api/health` is kept as `patentforge-backend` because the
  existing health monitor keys on that payload. It is a compatibility contract,
  not a claim that this process is the old application.
- Export is served from the shared Rust core, so `docx` is available alongside
  Markdown and HTML for the same saved run identity.
- The stock `serve` performs no research. Prior-art references come only from the
  request body. A library host that constructs the service with an explicit
  `ResearchSource` can query it for a feasibility run that sets `research: true`;
  the API itself never configures one.
