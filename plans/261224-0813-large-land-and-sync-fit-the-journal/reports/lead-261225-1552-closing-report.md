# Closing report: large lands and syncs fit the journal

The plan is delivered. It is on main as `df750f2fec`, confirmed on origin with `git ls-remote`. The files the plan
changed are identical there to branch tip `62e650f430`, the tree the closing gate tested.

## Acceptance criteria

All seven are `[core]`. "Gate" is ticket `c-7187-1798180592978`, run outside the sandbox on `62e650f430`.

| # | Evidence |
|---|---|
| 1 | Gate: `a_land_of_1500_changed_paths_publishes_with_a_bounded_record` passed |
| 2 | Gate: `a_land_past_the_fingerprint_limits_publishes` passed |
| 3 | Gate: `recovery_of_a_land_reads_the_digest_record_and_the_listed_record_alike` passed |
| 4 | Gate: `a_sync_of_a_thousand_paths_fits_the_record_bound` passed |
| 5 | Gate: `a_large_conflicted_sync_continues_aborts_and_retries` passed |
| 6 | Gate: `a_publish_that_fails_after_the_push_answers_delivered_and_names_the_recovery_verb` and `a_branch_land_whose_push_answer_is_lost_and_remote_unreadable_names_recover` passed |
| 7 | Gate: every `fgos-git` and `fgos-land` test passed except the timing test below, which passed when measured again. Both specs carry the new rules |

## The gate answered `noNewRed: false`, and why the plan landed

One test was red on the branch and green on main at the branch point (`7cb09f1fd0`):
`a_thousand_finished_refs_chains_drain_through_compact_and_worktree_add_is_no_slower`, in
`packages/git/rust/tests/worktree.rs`. It allows a worktree add after a journal drain to be at most 250 ms slower than
before it. In the gate it was 4,500 ms after and 1,440 ms before.

I ran the gate's own two binaries at the same time, so both had the same load. Times are the median worktree add, before
and after the drain, in ms.

| Round | main before / after | branch before / after | Drain, main / branch |
|---|---|---|---|
| 1 | 685 / 498 | 675 / 499 | 63 s / 63 s |
| 2 | 674 / 303 | 657 / 303 | 69 s / 69 s |
| 3 | 570 / 403 | 569 / 415 | 62 s / 62 s |

All six runs passed. In the gate the drain took 730 s. The test does not reach the new code, which runs only for syncs
and scoped commits, and the supervisor reports the same failure on the unrelated plan 261224-0746. I judged that this
branch did not cause it. The likely cause is load on the machine at that moment; that is inferred, not reproduced. The
gate was not run a second time.

## Not checked

- The new code has not run in the activated release. The land above used the release that was active before it.
- The branch land kept its own journal chain: `land-cleanup-deferred: operation-id-conflict`. The land itself succeeded.
- `fgos coding verify` was not run, because a lead has no grant for it. Its plan, authority, format and citation checks
  were run one by one and passed; its test step is covered by the gate.
- The merge of main was reviewed by the lead only: outside `docs/platform/git/spec.md` the branch's changes are line for
  line those reviewed before, and in that file both sides' decision entries are present once.

## Trunk red found on the way

Three tests failed on main in the baseline half of the gate. They are in row `p-mg74o2g2lf`.

## Runs

The owner approved one more case of 5 dispatches, 3 of them writing (q-g37sbnq2g7, option A). Three were used, one of
them writing, in case `wf-run-1798179098154-1888ff46`. The worktrees of phases 1 and 2 are removed, their branches kept.
