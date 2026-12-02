# PatentForge Lite 0.2.2

Status: **unreleased source repair.** The public stable release remains v0.2.1 for Windows x64,
Apple Silicon and Linux x64. This commit has no tag, no public archive, no signed installer and
no installed replacement. Nothing here re-certifies an existing package.

## What this patch changes

- **Searchable model picker**: the 37-model button wall in Execution setup is replaced by one
  field that is both model name and search, a bounded result list with explicit Configure, and
  a visible pending-versus-applied panel. Selection never configures.
- **Fail-closed Ollama locality**: native `/api/chat` and equivalent `/v1/chat/completions`
  generation require positive local GGUF metadata with no remote or ambiguous markers. Missing,
  malformed, older, changed or non-GGUF metadata is refused before inference; a typed locality
  refusal does not advance fallback.
- **Per-call provider attribution**: a successful stage records the provider that answered, not
  the first configured rung. The allowed plan is an allow-list, not a request ledger.
- **Research preservation**: rebuilding the stage resolver for Start or StartSelected keeps the
  configured research source, so dependent starts make no fresh feasibility query.
- **Setup layout**: the footer row wraps, child panels can shrink below content width, and two
  GPUI in-memory layout tests cover the 37-model and narrow-window cases. They do not exercise
  an OS window, GPU, mouse, focus, IME or accessibility.

## Verification boundary

The source gates are the workspace suite, the native desktop library suite, formatting, strict
clippy at both scopes, the offline documentation checks, the headless landing-page check and the
whitespace check. The unchanged acceptance script still reports the candidate runtime-source
freshness row as failing, because its pinned candidate is the older release; that result is
expected and is not relabelled.

No real provider, CLI sign-in or real invention data was used. Native-window findings are
recorded separately in the workstream evidence; these source notes do not claim installed or
interactive acceptance. Published and installed v0.2.1 remains exposed to the cloud-backed-Ollama
and older first-rung attribution behaviour described in the current documentation.

## Packaging

The version bump changes the workspace manifests, the Cargo.lock product entries, the Windows
installer script's AppVersion and the packaged Windows README heading. Building, signing,
publishing and installing 0.2.2 are separate, later operations.
