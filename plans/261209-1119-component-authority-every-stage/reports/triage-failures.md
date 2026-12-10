# Triage of failing tests on component-authority-every-stage

Verdict: no regression from this branch. Every failure in the full-suite run was environmental; each file passes when run alone, except two that fail identically on base.

Method: reran the 21 files that held the 58 failing cases (disk freed to 23 GB), with `CARGO_TARGET_DIR=$HOME/.cache/forgent-cargo-target-phase04`, then compared the remaining failures against base `d7982ffa54` in a throwaway worktree (removed).

Causes found:
1. Disk full when the suite ran: `git-spawn-failed`, `Unexpected end of JSON input`, `held-low-disk` and the rest of the first signatures. Gone once space was freed.
2. Stale cargo artifacts when two worktrees (branch and base) built into one target dir. `fgos` failed with `no field warnings on type Declared` although `declare.rs` has it, and a staged addon built from that state returned `$serde_json::private::Number` objects (facade-multiprocess 4, hot-lock-tx 402). Touching the sources and rebuilding, then dropping the stale staged addon, fixed both. Not a code defect; the source-digest keyed staging reuses bytes when only mtimes change.
3. `/tmp` is a tmpfs with a per-user quota (`usrquota`). Several tests copy the 500 MB `fgos` into `/tmp`; with parallel files, or with old leaked `mbx-confined-*` and `fgos-test-run-*` directories (about 3 GB, dated 12-08, not mine, left in place) in the way, the copy fails with `-122` (EDQUOT). This hit the fgctl, help-routes, hot-lock-multiprocess and mailbox files when they ran together.

Result, one file at a time on the branch:

| file | result |
|---|---|
| closing-block, fgctl-init-download-sources, fgctl-init-download, fgctl-init-preflight-tail, fgctl-stage, fgctl-upgrade, help-routes, release-tree | pass |
| test-select, hot-lock-multiprocess, hot-lock-tx, skill-wrappers, instruction-projections | pass |
| head-start, head-request, head-plan, head-list, workflow-runner-seats, rotate (3533 is workflow-runner-seats), facade-multiprocess | pass |
| mailbox-live-confined | 17 pass, 2 fail (tests 10 and 11, `-122` copying `fgos` into `/tmp`); base fails the same two |
| cargo identity tests (`cargo test -p fgos -p fgos-identity identity`) | 41 pass, 0 fail |

No code fix is needed. The only tracked change committed with this report is the regenerated `packages/git/contracts/mutation-census.v1.json` (digests of the edited authority sources), left uncommitted by the earlier phases.

Follow-ups for the owner (not done here):
- Remove the leaked `/tmp/mbx-confined-*` and `/tmp/fgos-test-run-*` directories from 12-08; they eat the tmpfs quota and make mailbox-live-confined 10 and 11 fail on any tree.
- Do not share one `CARGO_TARGET_DIR` between two worktrees; it produced the stale-artifact failures.

Status: DONE
