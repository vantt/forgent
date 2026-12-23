# Closing report: a retried land settles what its own dead run left (p-phiba5v2o4)

The fix is on main as `f5689542d5` (verified tip `1353f8de66`). When a session's land process dies while it pushes or
fetches, that session's next land now settles the leftover operation and goes on. Before, it was refused
`resource-recovery-required` until someone ran `fgos git recover`.

## What was already fixed, and what was not

The row's own case, a pending Land operation of a dead writer, was fixed by `142e3b9045`, and a land runs no gate any
more. The gap was beside it: a land also journals its push, its fetch and its fast-forward of the main checkout, and the
settle step skipped all of these when the dead writer was the caller's own session. Cause: [cause.md](../cause.md).

The change is one filter in `packages/git/rust/src/refs.rs`. The proof of death is unchanged: the process recorded with
the operation must be judged dead. Publication and ordinary ref updates keep their old answers, and the tests that own
those rules pass unedited.

## Criteria

1. Met for the pending Land operation the row names, and for a dead run's push and fetch. **Limit:** a paths land that
   dies while it commits, or between moving the branch and updating the checkout, can still need `fgos git recover`.
   It was refused before this change too. Row `p-tdd36wjq53`.
2. Met as "no new red against main", with the deviations below.

## Verification

| Check | Tip | Result |
|---|---|---|
| New cases on the old code (own push, own fetch, catch-up cut before and after its ref move) | first commit | all red, as the implementer reports |
| `fgos-git` and `fgos-land` tests | `9c44f83926` | pass, 0 failed |
| `cargo test --workspace`, in the lead's sandbox | `9c44f83926` | 6756 pass, 67 fail; the same 67 fail on main |
| 102 affected Node files, in the lead's sandbox | `1353f8de66` | 823 pass, 11 fail, 1 skipped |
| The 7 files with those failures, in clones of main and of the branch | `7b3684b74f`, `1353f8de66` | the same 8 fail on both |
| Plan contract, authority, format, citations | `1353f8de66` | pass |
| Mutation census | `1353f8de66` | all 1825 digests match |
| Independent review of the code commit | `46a5ffa611` | no blocking finding |

No Rust file changed between `9c44f83926` and `1353f8de66`. Of the 11 Node failures, two need a writable checkout and
pass in both clones. The process-kill case did not fail in either clone; in the worktree it failed because the sandbox
refuses a nested namespace.

## Deviations

- `fgos coding verify` was not run: a lead has no grant for it. Its checks were run one by one, so no evidence file
  exists. The Node run used `FGOS_FULL_SUITE_QUEUE=off`, because the sandbox cannot open the queue lock.
- 24 heavy Node files were deferred by the test selector and were not run.
- The three writing units ended `execution-failure`, `blocked` and `findings`, because the harness runs
  `cargo test --workspace` inside the sandbox, where main is red too. The case therefore never reached `child-verified`
  and `workflow gate` was not run.
- Validation took three runs. The first two found real defects in the brief: [dispositions.md](../dispositions.md).
- All three writing runs were used: the change, the wording fixes, and the census refresh.

## Left over

| Item | Where |
|---|---|
| Paths land cut while committing or updating the checkout | row `p-tdd36wjq53` |
| Case `wf-run-1798046758905-ce7e329b` is still open; a lead has no grant to close it | raised to the supervisor |
| The land kept `land-3823899-1798053842648784519-1` (`land-cleanup-deferred: operation-id-conflict`) | raised to the supervisor |
| Plan 261224-0020-fast-p-fkbm6ao62y also edits `docs/platform/git/spec.md` and the census, so it needs a merge of main | raised to the supervisor |
