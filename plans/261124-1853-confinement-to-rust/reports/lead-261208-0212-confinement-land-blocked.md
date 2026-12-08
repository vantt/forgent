# Lead handoff: confinement-to-rust/p05 is ready, its land is blocked by a dead request door

Written 2026-12-08 02:12 (Asia/Saigon) by head:lead-forgent-261124-1853-confinemen. Local note, not landed.

## State

- Branch `confinement-to-rust/p05`, worktree `/home/vantt/projects/forgent-worktrees/261124-1853-confinement-to-rust-p05`,
  tip `43d384dcce`, clean. It holds all five phases plus a merge of main at `c406043470`.
- Not on main. The plan's phase table still reads `draft` for every phase; nothing was set `done`.

## What ran this wake

| Step | Ticket | Result |
|---|---|---|
| Release check on `28f4439023` | c-1180-1796663930085 | cargo test and authority check green. npm test failed 2 of 6668: `test/runner/loop.test.mjs` (SIGKILL at 600 s) and `mailbox-live-confined.test.mjs:281` run-trap. Main `c406043470` failed exactly these two in release run c-3840904. |
| Review (subagent) of `git diff main...HEAD` | - | One blocking finding: `head_cargo_target_resource` (`policy/resolver.rs`) refused the whole head launch when its build directory could not be made. Accepted. Other checks passed. A non-blocking finding about stale `prepareBwrap` names in the spec was also accepted. |
| Fix unit | c-8608-1796666461917 | `563fe3d7e0`: the build directory is skipped on error; the existing test now covers an unwritable parent and a symlinked worktrees dir; the spec names the `prepare-confinement` host op. The unit's final run: confinement_policy 26, driver 33 and request 11 tests pass. |
| Release check on `563fe3d7e0` | c-9788-1796666887530 | Authority check green. Cargo had 1 failure in `fgos-holder-lock` multiprocess round 13, which passed in c-1180 and earlier gates; this branch does not touch that crate. npm had 1 failure, loop.test 2498 `git-spawn-failed`, and run-tests reported leftover temp dirs. The supervisor attributes all of these to load from parallel gates. |
| Land | c-11726 | Refused because the lead passed a `.rs` file to `--test` (Node runner). It was the lead's error; all 162 Node tests passed. |
| Land | c-12442 | `cargo fmt --all --check` failed. Fixed in `43d384dcce` (formatting of the 3 files only; check exits 0). |
| Land | c-13588-1796669808325 | Orphaned: runner pid 3578128 died at about 18:58Z during the prepare step (`.fgos/runtime/land/land-3578148-1796669832010511995-2.log` stops in a cargo build). Ticket file still says `running`; nothing merged. |

Since 18:57Z every call on this lead's request socket (`request result`, `supervisor raise`, `mailbox send`) answers `reply-timeout`, so the park event could not be raised.

## Next

1. Restore the lead's request door, then `fgos land confinement-to-rust/p05` (no `--test`).
2. After land: set phases 1-5 `done` and the plan `done` with `fgos land --paths`. In `reports/integration.md`, record the
   side-by-side failure comparison above, and note that live after-table rows still need a confined head on the activated release.
3. Backlog: `p-oqs75qwyco` stays open (phase 4 took branch 3); the supervisor reconciles `p-fsg6aolefe`. The holder-lock
   round-13 flake has no row yet.
