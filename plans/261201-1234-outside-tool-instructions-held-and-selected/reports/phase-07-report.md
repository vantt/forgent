# Phase 7 report: read-only check at session start and before land

Status: done except the land test (see Gaps), not committed. Date 2026-12-10.

## What changed

- `apps/fgos/src/wiring/outside_text.rs`: one public door, `check_units(root, with_ancestors) -> Result<Vec<CheckedUnit>, String>`
  (tool, file, bytes, digest, state `unheld|changed`; never held-but-present). `check_answer` (the `check` route) calls it
  with ancestors; `pub fn check_lines(root) -> Vec<String>` (project files only) renders it for the hook and land: one line
  per unit `outside text (<tool>, <state>): <file> <bytes> bytes <digest>`, then `run fgos init to hold them`; nothing when
  clean; a check that cannot run is one line `outside text check failed: <why>`. Ancestors only add unselectable sources,
  never units, so the unit list is the same either way.
- `apps/fgos/src/wiring/start_context/outside.rs`: its private copies of `ancestors_of` and `scan_project` are deleted;
  `OutsideAdapters::new` calls `outside_text::scan_project` (phase 4 deviation 2 closed).
- `apps/fgos/src/wiring/session_rotation_hook.rs`: `with_outside_check` appends the lines to a SessionStart context.
  Hand-opened sessions: `hand_opened_start` now returns the composed text (empty when no block is selected) and `run` appends the
  check after it, so a refused or unconfigured start still shows the check; `start_output` builds the one
  `additionalContext` object. Heads: `session_start` appends the check to the rotation instruction, or prints it alone
  when no rotation waits. The existing hand-opened unit test calls `start_output(&hand_opened_start(..))`; its assertions are unchanged.
- `apps/fgos/src/wiring/supervision.rs` (`run_land`): the check lines join the existing `warnings` array before `land(...)`
  runs, so the outcome never changes and `--json` carries them as `warnings` entries. The human `Verb::Land` text now
  prints every `warnings` entry as `warning: ...` (pending-widen warnings were not printed in text before).
- `apps/fgos/tests/outside_text.rs`: `a_session_start_lists_the_changed_and_unheld_outside_units_and_a_clean_project_prints_nothing`
  runs the hook as a process, hand-opened and as a head: unheld lines plus the hint, nothing once held, one `changed` line
  plus the hint after a block is written back with other text. (A GitNexus stats-only rewrite is correctly not a change: the
  stats line is skipped from the digest.)

## Callers evidence (rg; GitNexus absent, impact-analysis degraded, evidence weak)

- `session_start`: caller `run` (hook) and 3 unit tests; return type unchanged.
- `hand_opened_start`: caller `run` and one unit test; return type changed to `Result<String, String>`, both moved.
- `ancestors_of` / `scan_project` of `start_context/outside.rs`: only caller was `OutsideAdapters::new` in the same file; deleted.
- `check_answer`: private, caller `run` of the route; output unchanged.
- `run_land`: callers `Verb::Land` and the pre-existing land paths; signature unchanged.

## Verify (CARGO_TARGET_DIR=/var/tmp/fgos-work/target-p7)

- `cargo test -p fgos --test outside_text`: 9 passed.
- Full `cargo test --no-fail-fast -p fgos`: every target green (cli_tests 120, bin unit 677, supervision and the rest) except 2 tests of `tests/context_engine.rs` (`a_protocol_other_than_one_and_an_unknown_op_are_refused_by_name`, `paths_belongs_to_check_only`), which failed under parallel load and pass when `cargo test -p fgos --test context_engine` is run alone, with and without this change (7 passed).

## Gaps and concerns

- **Land test not written.** The land wiring is one line, but its proof needs a land scene (bare remote, gate config, state root),
  which exists only in `apps/fgos/tests/supervision_verbs.rs` (`Scene`), outside this phase's footprint. Copying it into
  `tests/outside_text.rs` would duplicate that fixture. Smallest fix: widen the footprint by `apps/fgos/tests/supervision_verbs.rs`
  and add one test there: a project with a GitNexus block in `AGENTS.md`, `land topic --json` still lands and `warnings`
  holds the unit line and the hint; a clean project has no `warnings`.
- Land reads the project at `root` (the working directory's project), not the main checkout.
- Known and unrelated: the A4 boundary-guard failure (native addon) is environmental.
