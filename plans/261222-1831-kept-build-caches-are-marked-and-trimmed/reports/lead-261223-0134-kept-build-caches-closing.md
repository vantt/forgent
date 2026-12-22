# Closing report: every kept build cache is marked, trimmed to its budget, and named when it cannot be

The change is on main as `e0df64bfad` (row `p-orrtgr5733`). It takes effect on a machine once a release that carries it is
activated there. Until then the seat cache keeps growing past its budget as before.

## Criteria

| # | Result | Evidence |
|---|---|---|
| 1 | met | `the_shared_trim_marks_a_kept_cache_and_then_trims_it_to_its_budget`, `the_shared_trim_leaves_an_absent_cache_absent_and_a_symlinked_one_untouched` |
| 2 | met | the `running_processes` tests in `packages/distribution/rust/tests/targets.rs`; the unit tests in `src/targets.rs` |
| 3 | met | three unit tests in `supervision.rs`; the wiring test ran outside a sandbox in the closing gate (below) |
| 4 | met | both platform specs and the changelog fragment, read by the lead and the reviewers |

**The wiring test really ran in the gate.** It skips only below the fgOS sandbox process, and cargo hides the skip line of a
passing test, so this was checked another way: two tests of the same binary that always fail in the lead's sandbox passed in
the gate, and the binary took 29.9 s there against 15.0 s in the sandbox.

## Verification

- Closing gate, ticket `c-1124343-1797963386853`, on the landed tip `63ddc7d3cf`: green, all four checks exit 0.
- Plan contract, authority diff, format and citation drift against main: pass.
- Affected tests in the lead's sandbox, before against after: no new failure in either phase, compared by name (Node 9
  failures, Rust 52, all present before the change).

## Deviations

- `fgos coding verify` was not run: a head's sandbox cannot write its evidence. Its checks were run one by one.
- The sandbox test runs used `FGOS_FULL_SUITE_QUEUE=off` and `ORT_LIB_PATH`, in scratch clones.
- The plan branch was refreshed by merging main, not by a rebase, through the runs' `--sync main`.
- Both implementation runs settled `blocked` without a code defect. One reviewer objected to the runner's own commit, the
  other to the expected sandbox skip, and the fix round never received the finding's text. Each phase then had one fix run
  that settled `pass`.
- The test for a file that disappears during the measurement proves the rule for one missing entry, not a removal in the
  middle of a real walk.

## Left open

- `p-vt3mvsap3e`: a marker written on a full disk can stay empty and is never repaired. Older flaw in `packages/git`.
- The case `wf-run-1797954749872-e5debf7b` is still open: its last milestones were not run, and closing a case asks the owner.
  It holds no work.
- Friction recorded: runs lost before they settle (`runner-gone`), the unreadable git journal, the fix round without the
  finding's text, and the affected tests a head cannot run as written.
