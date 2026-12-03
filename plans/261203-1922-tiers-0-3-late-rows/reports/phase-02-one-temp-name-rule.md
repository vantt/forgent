# Phase 2: One temp-name rule — report

Row: `p-l4xjlagbko`. Plan: `plans/261203-1922-tiers-0-3-late-rows`. Outcome 2, criterion 2.

## What changed

One file, `packages/execution/engine/src/credentials/store.rs`:

- Deleted the local `is_durable_temp(name: &str) -> bool` (was at line 419, 9 lines).
- `tree_digest`'s `walk` now calls the shared leaf directly:
  `if name.ends_with("-shm") || fgos_durable_file::is_own_temporary(&name) { continue; }`.

No dependency change was needed: `packages/execution/engine/Cargo.toml` already declares
`fgos-durable-file = { path = "../../durable-file/rust" }`, and `store.rs` already calls
`fgos_durable_file::sync_directory` at its line 852. `Cargo.lock` untouched.

`tree_digest` is the only caller of the predicate and is reached from `sweep_one_staging` and the
`already-kept` digest set the sweep builds. The behaviour kept: a `pending/` or `torn/` entry that is a
durable-file temporary is left out of the tree digest, so a copy interrupted mid-write does not make an
otherwise-identical kept copy look different. That behaviour now rides on the leaf's rule.

## Step 2: do the two rules differ?

No. They are the same predicate written twice — same prefix `.durable-file-`, same suffix `.tmp`, same
single `-` split, same non-empty and all-ASCII-digit check on both parts, same "whole string consumed"
semantics from `strip_prefix`/`strip_suffix`. Only the closure parameter names differ (`(a, b)` vs
`(pid, seq)`).

Checked empirically, not by eye: a scratch program compiled the two bodies side by side and compared them
over 44,448 generated names — every prefix/suffix/split permutation over the alphabet
`{"", "0", "1", "-", "a", ".", "9", "abcdef", ".tmp", "durable-file-"}` up to four segments, each wrapped
as `.durable-file-<x>.tmp`, `.durable-file-<x>`, `<x>` and `.durable-file-<x>.tmp.tmp`, plus the shapes
the leaf's own unit test probes (`.durable-file-123-0.tmp`, `.durable-file--5.tmp`,
`.durable-file-1-.tmp`, `.durable-file-1-2-3.tmp`, `.durable-file-1-2.txt`, `durable-file-1-2.tmp`, `""`) —
**0 differences**. So no name the old copy matched is now unmatched, and none it rejected is now matched.
The sweep's input (`pending/` and `torn/` entries, which are what `sorted_names` reads) sees no behaviour
change.

The leaf's rule wins by construction because it is now the only one. `next_temp_name`
(`packages/durable-file/rust/src/lib.rs:15`) still emits `.durable-file-<pid>-<seq>.tmp`, the exact shape
both rules accepted.

## Verify

`cargo test -p fgos-execution-engine` — criterion 2's pass condition.

- `rg -n 'fn is_durable_temp' packages/execution` → exit 1, no output. **Criterion 2's first clause holds.**
- `cargo build -p fgos-execution-engine` → clean (only the pre-existing unused-import warning at
  `assignment_runner/launch.rs:13`, which is not this phase's file).
- `cargo fmt -p fgos-execution-engine -- --check` → clean.
- Test run, `--no-fail-fast`, whole package: **306 passed, 9 failed** across 17 binaries.
  `credentials.rs` 36/36 pass, `credentials_sqlite.rs` 6/6 pass, `accounts.rs` 15/15 pass (the credential
  and account surface this phase touches); `unit_run` 51/51, `settlement` 32/32, `confinement_driver`
  29/29, `transport` 27/27, `confinement_policy` 22/22, `contract` 16/16, `assignment` 15/15,
  `confinement_request` 11/11, `handoff` 6/6 pass.

### The 9 failures are pre-existing, not this phase's

Proven by running the same package with `store.rs` restored to `HEAD` (`git show HEAD:...`) and back:
the failing set is **identical, name for name**, before and after the change.

| test binary | failing |
|---|---|
| `confinement_cleanup` (3) | `a_home_of_a_live_dispatcher_is_never_removed_by_the_orphan_sweep`, `the_live_seat_homes_of_a_store_are_found_from_host_records_alone`, `every_recorded_cleanup_vector_gives_the_same_answer_and_leaves_the_same_tree` (7 of 104 vectors) |
| `assignment_runner` (5) | the 4 `end_to_end::*` supervisor-bound runs and `the_attempt_lock_is_lent_to_the_supervisor_and_the_controller_closes_its_copy_at_the_binding` |
| `planning` (1) | `a_prepared_attempt_is_handed_over_with_its_lock_and_a_stub_agent_settles_on_the_brief` |
| `transport_round` (1) | `run_admission_fences_retries_and_materializes_the_attempt_directory_atomically` |

All nine are process-liveness / supervisor-launch failures inside this session's environment, not
credential-store behaviour: the confinement ones turn on a dead owner being judged `Dead`
(`left: []` — nothing judged dead — against the vector's `deadOwned` list), and the `assignment_runner`
ones fail at `supervisor did not bind the attempt (exited, exit 1) -- the launch is unknown` with
`supervisor.log` showing `Failed to connect to user scope bus via local transport` and a `host.py`
`FileNotFoundError` on `--protocol`. These belong to the same class as row `p-eizmugbkd7` (plans that run
a process-facts test inside an fgOS session). They are outside this phase's scope and file; the
integration phase (8) runs the full gate on the merged tree and owns the disposition.

## Impact analysis

`fgos dispatch decide --for impact-analysis --json` → `mechanism: in-process`, `gitnexus` present
(posture: full, with the caveat below). `gitnexus impact is_durable_temp --direction upstream` →
**LOW** risk, `impactedCount: 4`, 1 direct caller (`walk` inside `tree_digest`), 0 affected processes, one
affected module (`Credentials`). The index itself reported the caveat: it was built at
`/home/vantt/projects/forgent` and is 870 commits behind this worktree, so it was cross-checked by
`rg` — exactly one call site (line 442) and one definition, matching the indexed picture.
`detect_changes()` was not run: it is a pre-commit check and this assignment must not commit.

## Rollback

Revert the phase's merge commit. The whole diff is one deletion plus one call-site swap in one file, with
no dependency, lockfile, or on-disk shape change.

## Notes for the lead

- No `needsWrites`. `packages/execution/engine/Cargo.toml` was not touched and does not need to be.
- Row `p-l4xjlagbko`'s "Done when" is met as written: the credentials store uses the shared temp-name rule
  and its own copy is deleted.
- The 9 environment failures above are worth one row if the integration phase confirms them on the merged
  tree; they are not caused by, and cannot be fixed by, this phase.
