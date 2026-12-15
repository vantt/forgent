# Closing report: a land never lists the whole ignored tree

## Outcome

Landing a branch, landing paths and catching up main no longer depend on how much ignored build output the checkout
holds. The work reached main in two lands on 2026-12-15:

| Land | Commit | Content |
|---|---|---|
| 11:34 | `7b452a5aa4` | the bounded reads and the named output-limit refusal |
| 14:29 | `5ac4e6cedb` | fixes from the review, the borrowed-read test, the spec and the phase report |

The first land skipped the independent review and the closing gate on the owner's order, to clear the block for other
lands. The review ran afterwards and found the defects listed below.

## Acceptance criteria

| # | Evidence |
|---|---|
| 1, 2 | Both over-bound tests fail with `git-output-limit` on the source of `194bde17c9` and pass now: [phase report](implementation-261215-1249-ignored-collision-close.md) |
| 3 | `packages/git/rust/tests/refs_remote.rs`, 30 tests, every shape of phase step 3 and the review's shapes |
| 4 | `output_ceiling_and_borrow_gate` in `driver.rs`; the borrowed case in `publication.rs` |
| 5 | `rg` shows `worktree.rs` (not touched) and the bounded reads in `refs.rs` and `scoped_commit.rs` |
| 6 | Crate tests pass in the gate and in the land. The closing gate itself was red; see below |
| 7 | Live proof, owner supervisor; see Follow-up |

## Closing gate: red, accepted by the owner on other evidence

`fgos release check` on `727dfb18bd` (ticket `c-485439-1797314734234`, 64 minutes) was red.

- Green: the Node part, the authority check, and every Rust suite up to the failure, with all of `fgos-git`.
- Red: 35 of 123 tests in `packages/run-supervisor/rust/tests/head_request.rs`. The failures read in the log closed the
  connection before a reply.
- The same file passed 123 of 123, twice on `727dfb18bd` and twice on the branch point `ec1e76cee8`.
- Cargo stops at the first red suite, so later suites had not run. `fgos-run-supervisor`, `fgos-supervision`,
  `fgos-work-state` and `herdr-fgos-common` were then run in full on `727dfb18bd`: 873 passed, 0 failed.

The likely cause is disk load: the file took 41 s in the gate and 10 s alone. That is an inference, not a proof. The owner
allowed the land on this evidence, without a second gate run.

## Review findings

| Finding | Disposition |
|---|---|
| A new submodule hidden by an ignore setting let a land overwrite an ignored file (in `7b452a5aa4`) | accepted, fixed |
| A fast-forward over a name outside UTF-8 was refused and left the branch stuck | accepted, fixed |
| No test for restoring ignored files after a refused commit | accepted, added |
| The symlink shape did not prove that links are not followed | accepted, fixed |
| A very large `writes` list passed the argument limit | accepted, fixed |
| Unreachable branch in `borrow_failure` | accepted, removed |
| A first version of the fix missed files inside an ignored nested repository; it never reached main | accepted, fixed |
| A land that writes only a deep path inside an ignored nested repository is refused with an unclear message | deferred: it refuses safely |

The reviewer rechecked the fixes and ran 1,818 random fast-forwards. No loss came from this plan. 19 cases lost files on
the older code too; they are row `p-zp66dwzjhn`. Branch lands share the checked function but were not randomized.

## Follow-up

- Criterion 7, owner supervisor: the branch half passed on the activated release `sha256:3de2c966` (ticket
  `c-763678-1797318962112`). Still to confirm: a `--paths` land, and no later `git-output-limit` from a land in
  `fgos friction list`.
- `p-zp66dwzjhn`: content inside a replaced submodule path, and a nested `.git` inside a replaced tracked directory.

## Cleanup for the supervisor

| Worktree | State |
|---|---|
| `261215-1038-land-ignored-collision-bounded-p01-fix` | clean, tip on main |
| `261215-1038-land-ignored-collision-bounded-p01-close` | tip on main; one uncommitted change to `AGENTS.md`, a side effect of regenerating in a linked worktree, not wanted |
| `261215-1038-land-ignored-collision-bounded-p01` | not on main; uncommitted edits of a superseded worker, replaced by the two lands |

The last two hold uncommitted edits, so nobody deletes them without a decision.
