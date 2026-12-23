# Dispositions: case wf-run-1797993759402-4719681c

The case was opened by hand with the fast-lane frame: `fgos workflow propose` answers `host-output-unreadable` for a slice under `apps/fgos` on the running release (row p-huxlfxjbmv holds the fix).

## Clarity judge (unit-run-1797993950911-b16514e6, 2026-12-23, pass, no open decision)

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The committed census is already stale for `stop.rs` and `vectors.rs`, so a correct regeneration also rewrites the `vectors.rs` entry and the payload digest | accepted | The census is derived output; the unit keeps whatever the regenerate command writes in it |
| 2 | Branch `261222-1138-value-facts-intake-discover/plan` carries other hashes for the same entries | accepted, no change here | Whichever branch lands second regenerates |
| 3 | The regenerate command may rewrite other files | accepted | Any other rewritten file is left out and reported |

## Plan validation (unit-run-1797994013954-079b7936, 2026-12-23, findings, `plan-validated` achieved)

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The producers report impact analysis as unavailable; it is present, with an index behind HEAD (2026-12-10) | accepted | Posture is degraded because the index is stale. The proof rests on the diff itself: no symbol or caller changes |
| 2 | "Token-identical" is false: rustfmt adds one trailing comma | accepted | The wording came from the lead. The right claim is layout plus one trailing comma, with no change in behaviour |
| 3 | A third census entry is stale on main, `packages/terminal-control/rust/tests/herdr_driver_fake.rs` | accepted | The unit starts from current main, so the regeneration corrects all three |
| 4 | No check proves the Rust digests of the census are fresh, so stale ones reach main unnoticed | deferred | Outside this row; a backlog row at close |
| 5 | Wrong line citations and a missing `assessment.verdict` in the producers' claims | accepted, no change | They do not touch the plan; the reviewer and red-team seats scored every dimension themselves |

## Implementation (unit-run-1797994505714-ab9265b0, 2026-12-23, commit 1d34b75284)

The worker's seat passed. The run ended `execution-failure` (`held-low-disk`) before the reviewer and red-team seats started, and it holds no test receipt, so `child-verified` is unreached.

- Independent review by a subagent: no blocking finding. It rebuilt the census from the commit and got the same bytes.
- `fgos coding verify --base main` in the lead's sandbox: plan contract, authority, format and citations pass; the affected tests did not start (`queue-unavailable`) and no evidence was written.
- Narrow Node tests: 82 of 84 pass, the census test included; 2 stop on `git-addon-not-shipped`, because the worktree has no built addon.
- Still open: the affected Rust tests.

## Superseded on main (2026-12-23)

Another session landed the same format fix at 10:20 (`986600e38b`, land `b7a1851021`). `stop.rs` on main is byte-identical to this branch, and `cargo fmt --all --check` exits 0 on main, so criterion 1 holds there.

- Run unit-run-1797996253979-e2ee075e merged main into the plan branch (`9c28cea19d`). What is left against main is four digests in `mutation-census.v1.json`. The worker reports the regenerate scan changed nothing and the census test passes; the run settled `verdict-inconclusive`, so it is not a receipt.
- `fgos coding verify --base main` on `9c28cea19d`, in the lead's sandbox: the four checks before the tests pass; the tests did not start (`queue-unavailable`) and no evidence was written (`verify-evidence-unwritable`). The worker's cage does not bind the queue's lock directory either.
- The census alone still selects 23 Rust crates. `FGOS_FULL_SUITE_QUEUE=off` was not used, because the queue protects the other sessions; `fgos release check` was not run, because the phase file excludes it.
- Criterion 2 has no evidence. The owner answered q-iyr2bjqgzo with A on 2026-12-23 10:49 +07: close the plan on the fix main already carries, treat criterion 2 as not applicable because this plan lands no code, and do not land the remainder.
- Finding 4 of the plan validation is backlog row p-6nza57zzsi.

## Close (2026-12-23)

- Criterion 1: met on main by `986600e38b`; the format check exits 0.
- Kept, not landed: branch `261223-0936-fast-p-k3wbwxevmc/plan` (`9c28cea19d`) and its worktree. It holds only the four census digests, which the next regeneration of the census on main replaces.
- Still open: case wf-run-1797993759402-4719681c; a lead may not close it, so it is handed to the supervisor.
