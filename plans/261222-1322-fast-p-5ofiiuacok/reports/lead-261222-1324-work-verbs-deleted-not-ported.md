# Closing report: the five Work verbs of p-5ofiiuacok were deleted, so there is nothing to port

Row `p-5ofiiuacok` needs no code change. The verbs it wanted moved to Rust use cases no longer exist: a settled
decision deleted them instead. This plan closes on that evidence, with no widen, no unit and no code land.

## Criterion 1 is superseded, not met as written

The criterion asks that `add`, `submit`, `cleanup`, `take` and `return` each call a Rust use case, and that the
business cases of `fgos-return` and `fgos-claim` move to direct tests with one CLI parity test per verb. None of that
was done. D-ADR0093 (decision 78 is delete Work; `docs/platform/work-state/spec.md`, 2026-12-15) names all five verbs
among those "deleted, not ported". The row was written on 2026-12-12, before that decision. Porting them now would
reverse it.

| Verb | Deleted by (all on `origin/main`) | Door that does the job now |
|---|---|---|
| `add`, `submit` | `471aa547aa` | `fgos backlog add` |
| `take`, `return` | `6943966d04` | `fgos backlog claim`, `fgos backlog set`, `fgos run`, `fgos land` |
| `cleanup` | `0cc9002e66` | none: the Work cleanup stage was retired |
| `bin/fgos.mjs` | `84d165f7ae` | the Rust host |

The cost the row complained about is gone too: `test/cli/fgos-return.test.mjs` (92 s) and
`test/cli/fgos-claim.test.mjs` (41 s) were deleted in `6943966d04`.

## What was checked on 2026-12-22

- `git ls-tree -r --name-only origin/main -- bin src` lists 0 files.
- `command-manifest.json` and `command-routes.json` on `origin/main` hold none of the five verbs, and the installed
  `fgos` answers `unknown verb` to each.
- Tests of the successor doors, built from the main checkout:

| Tests | Result |
|---|---|
| `fgos-work-item` (transitions and the record) | 167 passed |
| `fgos-questions` | 46 passed |
| `apps/fgos/tests/backlog_door.rs` (claim, set) | 53 passed |
| `apps/fgos/tests/backlog_add.rs` | 26 passed, 1 failed |

The failure is `two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate`, which got
`lock-busy` after the 10 s lock wait. It passed in 4 of 4 reruns of that test alone. Row `p-ln6kvsltgm` already tracks
it as a failure on main; this plan changes no code and did not cause it.

## Criterion 2

There is no code branch, so the pre-land verification had nothing to run on. The only land is this plan directory,
through `fgos land --paths`.

## Cleanup and debt

No worktree or branch was created. No debt is left by this plan.
