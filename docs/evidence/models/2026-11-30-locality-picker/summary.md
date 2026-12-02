# Model-picker/locality repair: source-only verification record

Date: 2026-11-30. Status: automated source integration complete, not release or installed acceptance.

## Boundary

- Git HEAD: `b91cef63f9e0d3befe301879cda82531b21fd103`; repair changes remain uncommitted.
- No stage, commit, push, tag, publication, signing, installed-app replacement or native-window launch.
- No real local/cloud provider, CLI sign-in or fixed-host model discovery is authorized.
  Only authored synthetic fixtures, fake programs and ephemeral loopback doubles were used.
- Published/installed v0.2.1 remains exposed to cloud-backed Ollama through loopback
  and older first-rung/unknown-kind attribution. Its archive hashes, 53-file proof
  and historical evidence are not relabeled.
- The two pre-existing untracked signing/upgrade evidence directories are preserved.

## Frozen source and final Cargo checks

All six gates below exited 0 serially on Windows x64, with two compiler jobs,
`--locked --offline` where applicable, and process-only PATH restricted to System32
plus Cargo's bin directory. The warm target was `target`, not the older `target/session`.
No installed model CLI or real service was invoked.

The 137 files under the runtime-source policy, including tests/resources, had unchanged
relative-path/SHA-256 maps before and after the gates:
`0def95a2861ea85cc77e18d7971f49ccc34bbcb784bc75a9b9bf98aaf2051fab`.
This is a working-tree input digest, not a commit, package hash or signature.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo test --workspace --locked --offline -- --test-threads=2` | 428 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | PASS |
| `cargo test -p pfl-desktop --features native --lib --locked --offline -- --test-threads=2` | 55 passed, 0 failed |
| `cargo clippy -p pfl-desktop --features native --all-targets --locked --offline -- -D warnings` | PASS |
| `cargo build -p pfl-desktop --features native --locked --offline` | PASS, dev executable linked, never launched or handed over |

The serial gate script completed in 179.4 seconds. Native unit coverage overlaps the
workspace tests; do not describe the sum as distinct tests.

Workspace counts parsed from final logs: API 9, CLI 14, desktop 96, domain 16,
storage 56, workflow 237. The two ignored tests are explicitly live installed-CLI
sign-in and fixed-host local-model discovery probes.

## What those checks exercised

- Ollama locality 10, attribution 5 and existing OpenAI framing 11 tests passed.
  Native `/api/chat` and equivalent `/v1/chat/completions` refuse cloud aliases,
  ambiguous/malformed/failed metadata and changed metadata before inference.
  Typed locality errors do not advance fallback, regardless of timeout/auth wording.
- Metadata carries model identity only. Discovery's four-concurrent/four-second
  budget is exercised with 37 slow records; unchecked rows stay Unverified.
- Desktop actor locality 7 and existing session 16 tests passed. Both Start paths
  resolve current-workflow assignments afresh, reject bad routes, expire one-shot
  overrides and exclude unrelated stages. Listing success/failure echoes endpoint
  and request ID.
- Real CLI entry-point locality tests 2 passed: rejected cloud alias makes zero
  inference calls and creates no workspace; valid local GGUF completes all 19 stages
  with exactly 19 inference calls.
- The final desktop research-consent test passed. The stage-resolver rebuild now
  preserves the configured research source; dependent selected starts make no fresh
  feasibility query, and later authorized feasibility still queries.
- The 24 pure model-route tests passed within the desktop unit suite. They cover
  long catalogues, search, pending/applied endpoint+model status, stale/repeated replies,
  case-sensitive endpoint paths, locality wording and mixed/historical route labels.
  They do not prove mouse, focus, scrolling geometry or native accessibility behavior.

## Documentation and unchanged release boundary

- Final `python scripts/check-documentation.py --self-test`: PASS, 23 documents,
  172 local targets, 71 inventoried external links, 6 figures, 17 product-version
  checks, 18 release/status surfaces, 5 exact three-platform download sets,
  13 Mermaid blocks and 39 negative cases.
- `node scripts/check-docs-page.cjs --self-test`: PASS with local Mermaid/Playwright/
  Chromium. Widths 1200/900/820/390 had no horizontal overflow; navigation clicked,
  both images loaded and all four diagrams rendered. Six exact-platform link and four
  trust/ABI/proof negatives were rejected; old-grid overflow reproduced at 1200/390.
- One external request was blocked; production CDN was not executed. This is source
  HTML verification, not deployed-site or GPUI/native-window acceptance.
- Unchanged `scripts/acceptance-check.ps1`: expected exit 1, 13 checks pass and
  runtime-source freshness fails because the repair is not in the old candidate.
  Matrix/manifest pins and historical 173 pass rows remain unchanged; one published/
  installed privacy/history defect is explicitly open. No exemption was added.
- `git diff --check`: exit 0; existing CRLF-to-LF notices are warnings, not failures.

## Remaining limits

- No native window, IME/clipboard, GPU, actual picker mouse/keyboard/focus journey,
  installed-profile use, signing, release package, publication or installed replacement.
- This guard intentionally blocks older/incomplete/non-GGUF Ollama metadata.
  Distinct trusted generic loopback adapters retain a different adapter/address policy,
  not Ollama GGUF verification or end-to-end network attestation.
- The Local picker says “allowed by current checks,” not guaranteed local execution.
  A list is bound to an exact request ID/endpoint; path case matters. Configure is explicit.
- Provider plan is an allow-list, not a request-attempt ledger. A successful Local
  fallback cannot prove an earlier Cloud attempt sent nothing.
- Historical checkpoints can be absent or first-rung snapshots, and unknown stored
  kinds still normalize to Replay. Recorded historical Replay is not proof of no live
  inference. Newly configured explicit Replay is a separate fixture-only choice.
- These docs and warnings are local source changes, not live-site/public-app updates.
