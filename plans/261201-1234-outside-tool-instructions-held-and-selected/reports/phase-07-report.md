# Phase 7 report: read-only check at session start and before land

Status: NEEDS_CONTEXT. Nothing was edited.

## Why it stopped

The phase calls phase 4's `check` function in-process, and its step 1 says the hook's check reads the project files only,
with no ancestor walk. In `apps/fgos/src/wiring/outside_text.rs` (not in the footprint):

- `check_answer(root)` is private and calls `scan_project(root)`, which always passes `ancestors_of(root)` (folders above
  the project, `HOME`, `CODEX_HOME`). There is no project-only variant.
- `held_store`, `state_of` and `held_of` (how a scanned unit is compared with the held store) are private.

From the three footprint files the only way to a project-only check is to rebuild it: call `fgos_distribution::outside_text::scan`
with an empty `Ancestors`, read `fgos_agent_context_engine::outside::read_held`, and copy `state_of`/`held_of`. That is a third
copy of code phase 4 already duplicated (`scan_project`, `ancestors_of`), against one-door and L10. So the phase needs one more file.

## What is needed (smallest widening)

Add `apps/fgos/src/wiring/outside_text.rs` to the footprint, to add one public function there, e.g.
`pub fn check_units(root: &Path, with_ancestors: bool) -> Result<Vec<CheckedUnit>, String>` (tool, file, bytes, digest, state),
with `check_answer` (the route) and the new hook and land callers all going through it. Optionally in the same change,
make `wiring/start_context/outside.rs` call `outside_text::scan_project` (phase 4 deviation 2).

## Where the callers go (found, ready once widened)

- SessionStart, hand-opened sessions: `hand_opened_start` (`session_rotation_hook.rs:361`, called from `run` at 734) returns
  the one `additionalContext` JSON; append the check lines to `text` before the empty test, and make the lines appear even when no block is selected.
- SessionStart, heads: `session_start` (`:338`) returns `None` unless a rotation awaits; it needs the same append, merged
  into the one `additionalContext` object.
- Land: `run_land` (`supervision.rs:4348`) builds `outcome_json`; a `warnings` array already exists there for pending-widen
  warnings (`:4478`), so the check lines join it (human text in the `Verb::Land` arm at `:5398`, next to `checkoutWarning`).
  Run the check before `land(...)` so a check error is one warning and never changes the outcome. No supervision-crate widen is needed.

## Callers evidence

Not collected (no symbol changed). GitNexus absent, evidence weak.

## Verify

Not run.

Known and unrelated: `wiring::doctor::tests::the_registry_splits_the_rows_and_fixes_between_rust_and_the_bridge_as_measured` (125 to 126, 112 to 113) stays red until the owner approves the two numbers; A4 boundary guard failure is environmental.
