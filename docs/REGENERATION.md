# Targeted regeneration — semantics

Applies to the **0.2.1 source**. Windows x64 v0.2.1 is public; macOS/Linux binaries remain
older public v0.1.0. Status: **implemented suffix regeneration**, with source/test
references below, not a live-provider acceptance claim for the exact Windows release.
The feature is named **"regenerate from
here onward"** and re-runs the selected stage **and every stage after it**. The
section-scoped option is closed and must not be implemented. This note is the
contract for the suffix version.

## What regeneration is

A regeneration produces a **new run** derived from a terminal **base run** that completed the
selected restart stage. The desktop offers stages from completed runs; the core additionally
validates terminal state, workflow membership and the restart checkpoint:

1. The new run copies the base run's `intake`, `upstream`, `prompts` and `provider`
   snapshot — it re-derives nothing from the project's current state, so a later
   claims or feasibility version cannot leak in.
   It does **not** copy `authorization`: consent belongs to the run that was approved, so
   a regeneration takes the caller's authorization at the moment it is requested. Without
   a fresh paid approval a Cloud regeneration is refused and sends nothing.
2. The new run gets a fresh `RunId` and the project's next version number.
3. `rerun_of` records the base run id, so lineage is visible in history and in
   exports.
4. The base run is never mutated: its snapshot, checkpoints, events and saved
   report remain byte-identical.

## What the operator's edits do

Edits live in **revisions** (`DocumentRevision`), never inside runs. A
regeneration does not consume or alter revisions:

- the revision keeps its `base_run_id`;
- the new run does not adopt the revision's text implicitly — selection is always
  explicit (`start_workflow_with_selection`), so a regeneration cannot silently
  overwrite or absorb hand edits;
- nothing is deleted. Old revisions and old runs stay addressable by id.

## Implemented suffix scope

"Regenerate from here onward" re-runs the chosen stage **and every later stage of
that workflow**:

- the new run's input is still the base run's snapshot;
- stages **before** the chosen one are carried over from the base run's committed
  checkpoints, which is exactly the contiguous prefix the engine already requires;
- the new run records which stage it restarted from, so a report can say "regenerated
  from stage N onward";
- if a regenerated stage fails or is truncated, the run terminates with that
  outcome and no partial stage is committed — the same rule as a normal run.

This keeps the durability invariant intact: checkpoints remain a contiguous
completed prefix, so resume and recovery behave exactly as they do today.

## Invariants and regression locations

| Invariant | Currently covered by |
| --- | --- |
| A rerun creates a new version | `rerun` tests |
| The base run is unchanged | `rerun` tests |
| Lineage is recorded (`rerun_of`) | `rerun` tests |
| A truncated or failed regeneration saves no partial stage | run-outcome tests |
| Revisions are never consumed or rewritten | revision tests |
| Earlier stages are byte-identical, including after interrupted regeneration/resume | `crates/pfl-workflow/tests/regenerate_resume.rs` |

`WorkflowService::regenerate_from` clones immutable input, replaces authorization and records a
`RegenerationPlan`. `drive` carries the prefix only on the first attempt; resume reuses committed
checkpoints instead of recommitting them with a new attempt ID. The desktop actor integration is
covered by `crates/pfl-desktop/tests/regenerate_session.rs`. These are test locations, not claims
that a documentation edit reran them or established live-provider/native-window acceptance.

## Not in scope

- Automatic regeneration on edit. Edits are saved explicitly.
- Regenerating across workflows (e.g. regenerating claims from an application
  run). Cross-workflow derivation goes through the normal prerequisites.
- Rewriting history. Old runs are immutable, always.

## Historical design decision (2026-11-21)

The run engine requires committed checkpoints to form a **contiguous completed prefix** of the workflow's stages (service report path, and execution resumes from stages.skip(checkpoints.len())). This invariant is what makes resume safe, and a section regeneration that carries non-adjacent stages would violate it.

**Decision (Scott, 2026-11-21): option 2, suffix regeneration, renamed "regenerate from here onward".** The prefix invariant is kept, the durability guarantee is untouched, and the UI must not promise single-stage regeneration.

1. **Sparse checkpoints.** Add a marker to Checkpoint (serde-defaulted) saying whether it was generated or carried over, and relax the prefix rule to allow carried gaps. Faithful to section scope, but touches the durability invariant that every existing resume test depends on.
2. **Regenerate from the first selected stage onward.** Keep the prefix rule untouched: a selection behaves as 're-run this stage and everything after it', with earlier stages carried as a genuine prefix. Simple and safe, but the name must change (it is a suffix regeneration, not an arbitrary section).

At that decision point no implementation change was made. Option 2 was subsequently implemented
as described above. This historical rationale is not a current “still to build” status.

