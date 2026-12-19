# The plan's code already exists: map of commits to apply

The code for all three phases of this plan is already written, on branch `macos-es-writes-manual` (origin), on top of
the Event Store commit `1f27c9cdd0` and a merge of `macos-node-suite-portable/plan` (`da5e8e0b16`). The units of this
plan apply these commits. They rewrite nothing.

## Commits of this plan on `macos-es-writes-manual`

| commit | what | phase |
|---|---|---|
| `b37cd7249f` | libproc holder listing, macOS `validate_quiescent`, `exchange_paths`, tombstone and Git quarantine moved to it, `lock-driver` job | 1, 2, 3 |
| `e0f1abfc0b`, `c43e0d0cba`, `a66ced8f97`, `6bf9d78259`, `fa30a6b77d`, `ae1641b6dd` | measurement test and CI job fixes | 1 |
| `9a8cff853b` | test `a_flock_holder_is_listed_by_pid_and_a_refused_contender_is_not` | 1 |
| `c1dbd62a1c` | process, holder-lock and git specs; the changelog line is shared with the Event Store (take only this plan's part, into `changelog.d/261219-0124-macos-holder-lock.md`) | 1, 2, 3 |
| `551500f6ad` (part) | `flock.rs` escaped copies, `port.rs` settle release on macOS, `/usr/bin/true` in `borrow_io.rs` and `git/tests/publication.rs`, doctor `holder_lock.rs` expects `kernel` on macOS, `lock-driver` job steps. The rest (mailbox, run-supervisor, git doctor journal, identity, ES workflow) belongs to other rows. The mutation census is regenerated on this plan's branch, not copied. | 2, 3 |
| `242a224b71` | `flock.rs`: count the group kill, never kill another thread's pre-exec child | 2 |

Footprint widened for `packages/git/rust/tests/publication.rs` (phase 3, criterion 5) and
`apps/fgos/src/wiring/doctor/holder_lock.rs` (phase 2, criterion 2).

## Evidence already measured (run 50487426850, `holder-lock-cross-platform`, tip `242a224b71`)

Job `lock-driver (macos-latest)`: Lock flag measurement, Process tests, Holder-lock tests, Workflow lock tests
(`case_state`) and fgos-git tests (fails on `borrow-unsupported` / `publication-borrow-unavailable` in the log) all
`success`. The flag rule and run 50479201721 are in `docs/platform/process/spec.md` on that branch. This covers
criteria 1 to 6 for the code as it stands there. The cross-OS `crates (macos-latest)` job of that run fails in other
crates; this plan's criteria do not read it.

## Still missing

- Criterion 7 (Linux tests and the Windows `cargo check`): not yet run on this code.
- Criterion 8: `ci.yml`'s macOS leg still lists `fgos-git` and `fgos-holder-lock` in its exclusions. Remove both
  names now that the `lock-driver` job proves them.

## Order

`b37cd7249f` changes `macos.rs` on top of the node-suite plan's `macos.rs` (515 lines not on main), so it does not
apply cleanly to main. This plan's units start after `macos-node-suite-portable/plan` has landed, with the plan branch
refreshed to main. The propose answer for the `macos.rs` slice is 225 KB on rc.47 (`reply-too-large`); rc.48 is
expected to fit.
