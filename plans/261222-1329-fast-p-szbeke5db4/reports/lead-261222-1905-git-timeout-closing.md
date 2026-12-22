# Closing report: a git-timeout refusal says what state it left

The change is on main as `f7e5bc8731`. A land or a worktree create that runs out of Git time now says what changed, what
did not and what is unknown. One cause of land timeouts under load is now named but not fixed: row `p-7d3bxwnsxr`.

## Criteria

1. Row Done when: met.
   - **Measured on fg-server.** Worktree create: 3.6 s at load 4 to 6 (baseline report). This plan's own land: 58 s in
     all at load 6 to 8, of which sync 1.5 s, merge slot held 15.0 s and tail 20.4 s (journal scan 9.1 s over 8,922
     entries).
   - **Cause named.** Worktree create: the walk of the ignored tree, fixed by 8483a13386. Land: the baseline report said
     no `git-timeout` had occurred since 8cbcd567ea; that stopped being true an hour later. Two paths lands ended
     `git-timeout` at step commit on 2026-12-22 (tickets c-13423-1797924839826 and c-10151-1797924792611): `git ls-files
     --others --ignored --exclude-standard -z` was stopped after 120 s, at load about 104. The same command took 18.1 s
     at load 6 and listed 300,386 files.
   - **The refusal states what changed.** Land: `say_state` in `packages/land/rust/src/land.rs`. Worktree create: the
     path is named only when that call made the checkout, and a timeout without a path says the state is unproven.
   - Item 4's shortcut (close although no timeout was seen) was not needed.
2. Pre-land verification: no new red against the branch point `4b3dfac8d2`, but not an all-green run (below).

## Verification, tip `56aa1a6e2f` against `4b3dfac8d2`

| Check | Result |
|---|---|
| authority diff, format, citation drift, mutation census | pass |
| Rust, land, checkout and `backlog_checkpoint` suites | pass |
| Rust, the other binaries of the 25 affected crates | 56 tests fail; the same 56, by name, fail on the branch point |
| Rust, `fgos_git` unit binary | no result: stopped after 25 min in `ten_thousand_terminal_operations_have_no_record_directories`. This change does not touch that crate, and the slow test has its own row, `p-wqhrcfrpbq`. Not rerun on the branch point |
| Node, 107 affected files | 853 pass, 9 fail, 2 skipped; the same 9, by name, fail on the branch point. 24 heavy files are left to the release run |
| Review | the reviewer and the red-team passed round 2; the lead read the diff |

`two_concurrent_lands_into_one_target_serialize` failed once under load (known flake, `p-nnb5zlde5n`) and then passed 5
of 5 alone and in the full land suite.

## Deviations

- `fgos coding verify` was not run: a head's sandbox cannot write its evidence. Its checks were run one by one. The Rust
  test binaries were started directly with the variables cargo sets, four or six at a time, and the Node files in scratch
  clones with `FGOS_FULL_SUITE_QUEUE=off`.
- The case `wf-run-1797921808012-cebe357b` did not reach `child-verified`: its `cargo test --workspace` was red, and both
  refresh units failed (one ran out of time, the other could not commit its merge).
- The owner restored one generated file and made the final commit by hand (q-dkhmz24izx, option A). The commit holds the
  reviewed code unchanged and a regenerated census.
- The new wording is not yet seen on a live refusal. The active release predates it; the next release carries it.

## Left over

| Item | Where |
|---|---|
| A paths land walks the whole ignored tree. Owner supervisor, due 2026-12-24 19:00 (+07) | `p-7d3bxwnsxr` |
| The Git port hides a timed-out publish call behind another code, so that refusal gets no state sentence | `p-7f3m6n62dy` |
| A run hides a hook's refusal of its merge commit | `p-7p7ocbfnpy` |
| Worktree `261222-1329-fast-p-szbeke5db4-plan`, kept by the land (`worktree-live-cwd-preserved`) | handed to the supervisor |
