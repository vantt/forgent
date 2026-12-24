# Fast lane p-tihkmihglu: withdrawn, the outcome was already on main

The plan is withdrawn without a code change. Commit `f9e70d6a3d` (2026-12-09 23:33 +07) delivered acceptance
criterion 1 the same evening the row was opened, and the row was never closed.

## Evidence

- `f9e70d6a3d` is on origin/main and is not in the release commit that failed (`20fa4697af`).
- `packages/distribution/rust/src/git_gate.rs`: `settle_starting_processes` repeats the scan up to 8 times, 250 ms
  apart, while the refusal names a process that is still starting. Production code reaches the scan at one place, in
  `admit`, and that call goes through the repeat.
- The owning test `a_scan_that_only_objects_to_a_process_still_starting_is_repeated_until_it_settles` is `ok` in at
  least 8 later supervisor logs under `.fgos/runtime/head-tickets/supervisor-forgent/`, for example
  `c-4037649-1797747662999.log`. It was not run again for this plan.
- No head-ticket or `.fgos/logs` file changed after the fix contains `process scan incomplete`.
- Independent plan check: `blocked`, outcome already delivered (`unit-run-1798092821836-f2624d4f`).

Case `wf-run-1798092726167-7d2043b8`: 2 of 12 dispatches used, 0 writing. The first
(`unit-run-1798092738315-85bbf855`) ended on a provider quota and gave no verdict.

Criterion 2 (pre-land verification before the land) was not run: there is no branch change to land.

## Dispositions

| Finding | Disposition | Why |
|---|---|---|
| Outcome already delivered | accepted | Confirmed by the lead in the source and logs above. |
| A process that takes longer than about 2 s to show its argv still refuses | rejected | The criterion asks for a bounded wait; a process that never shows its argv must refuse. |
| The reason text is matched by a copied string | deferred | Works today; not part of the criterion. A reworded reason in `route.rs` would stop the repeat. |
| A starting process with its cwd inside the workspace is skipped, not refused | deferred | A missed refusal, outside this plan. Confirmed by reading the code, not reproduced. Row `p-b77xionw2a`. |
| The row cites a stale line of `route.rs` | rejected | The row is to be closed. |

## Left open

- Row `p-tihkmihglu` still has to be closed. The door closes a row only through a `done` plan that cites it, and a
  withdrawn plan does not do that, so the supervisor or secretary picks the closing route.
- Worktree `/home/vantt/projects/forgent-worktrees/261224-1247-fast-p-tihkmihglu-p01` is kept, clean, with no commits.
- Case `wf-run-1798092726167-7d2043b8` is still open: `fgos workflow close` is refused in the lead's sandbox
  (`lock-unavailable`, read-only file system) and the head permission table gives a lead no row for it.
