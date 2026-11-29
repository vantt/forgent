# Why the 15 land chains in `.fgos/runtime/git-candidates` are retained (F18)

Read on 2026-11-29 ~08:05 (Asia/Saigon) from the main checkout, unconfined: `fgos git status --json`, then
`git merge-base --is-ancestor` of each chain's `refs/fgos/git-operations/<id>/candidate` against `origin/main`
(`b0fb7c69f0`), and `kill -0` on each numeric writer.

## Result

| Measure | Value |
|---|---|
| Candidate directories on disk | 15 (four of 6.2-6.4G from 11-25..27, eleven of ~867M from 11-27..28) |
| Of those, listed by `retainedLand.candidates` with `worktreePresent: true` | 15 of 15 |
| Of those, with a pending operation in `pendingOperations` | 0 |
| Of those, whose candidate commit is an ancestor of `origin/main` | **0** |
| Of those, whose branch landed later under another commit (same `land <branch>` subject on main) | 15 of 15 |
| Writers | 8 numeric pid writers, all dead; 1 session writer (`711df800-…`) holds 8 chains |
| `retainedLand.candidates` in total (incl. pins only, worktree already gone) | 404 |

## Classification

The discussion assumed "a delivered land whose candidate free was deferred" (F16). The read says otherwise: **every
retained worktree is an undelivered attempt** whose chain is finished (nothing pending) and whose candidate worktree
was kept. Each branch then landed through a later attempt. So the retention comes from attempts that ended without
`release_delivered` or a successful `abandon` (`packages/supervision/rust/src/land.rs:1237-1275`): an `abandon` whose
release was deferred (`land-recovery-required`, `:1266`), an abandon error swallowed at `:1368`, or a writer killed
between prepare and settle. Which of these produced each chain is read from the journal in phase 3 step 1.

## Consequence for the plan (D3 unchanged)

D3 says the next land frees finished chains a previous land left behind, for its own writer or a writer proven dead.
`free_retained_land` in `packages/git/rust/src/incidents.rs:568` already does exactly that for any finished chain,
delivered or abandoned, so reusing it covers the real class. Criterion 3's fixture therefore includes an abandoned
attempt whose candidate was kept, not only a delivered one. The 389 pins-only chains hold no worktree (bytes in
`.git`, not in `git-candidates`) and are freed by the same path for own or dead writers.

## Per-chain cause (phase 3, step 1)

**Not read per chain.** The producer's sandbox could not run `fgos git status --json` (the command needs an approval
that a non-interactive run cannot give), and no journal file may be read raw, so none of the 15 chains' journal
entries were seen. No per-chain fact is claimed here. The classification below comes from the code paths only:

- **Deferred abandon release.** `abandon` settles the chain, then calls `acknowledge_land_within`; when that returns a
  non-empty deferred list (merge slot busy, checkout still reconciling) it refuses `land-recovery-required` and the
  chain stays finished with its candidate kept. This is the only path in the door that ends a surviving attempt with
  a kept candidate while the writer is alive.
- **Abandon error.** The refusal from `abandon` is not swallowed: the call sites that follow a land refusal fold it
  into the refusal's `cleanup_note`, the others return it. It is visible to the caller but leaves the same kept chain.
- **Killed writer.** A writer killed between prepare and settle leaves a pending chain, not a finished one; catch-up
  (phase 2) settles it, and that settle leaves the finished chain with its candidate until a free runs.

All three end as a finished chain with a kept candidate, which the closing free of every land now releases for the
caller's writer and for a writer proven dead. No door bug was found that needs a separate fix: the deferred release is
by design, and its leftover was only waiting for `recover`.

## After phase 3

Proof: `packages/supervision/rust/tests/land.rs`, `a_land_frees_finished_candidates_of_dead_writers_and_keeps_a_live_writers`.
With the closing free disabled the fixture keeps all three chains (two dead writers', one live writer's); with it, the
dead writers' two are freed and the live writer's stays. The fixture uses finished abandoned attempts for both dead
writers; a delivered chain whose free was deferred is the same journal state for this function (finished, not
acknowledged) and was not built separately.
