# Closing report: a wrong footprint widen can be withdrawn

The change is on main as `dd6299145d` (branch tip `fc76e6f287`). Every acceptance criterion is met. Plain `fgos` gets it
only after the next release is activated.

**Until that release, checkpoints can still be refused.** The queued `.fgos/config.yaml` widen of the closed plan
`261215-1738-fast-p-ul4fzg7m7f` is still in the pending store. The first checkpoint on the new release removes and names it.

## Acceptance criteria

The named tests ran in the phase worktrees, outside the unit sandbox. The closing gate then ran on the branch tip.

| # | Result | Evidence |
|---|---|---|
| 1 | met | `supervision_verbs`: `a_withdraw_takes_only_the_named_paths_out_of_the_pending_widens_and_makes_no_commit` |
| 2 | met | `backlog_checkpoint`: `a_withdrawn_widen_path_is_not_written_into_the_plan_and_the_kept_one_is` |
| 3 | met | `supervision_verbs`: `a_withdraw_of_a_path_not_pending_in_the_phase_is_refused_and_changes_nothing`, `a_withdraw_works_on_a_done_plan` |
| 4 | met | four withdraw vectors in `head-request-refusals.v1.json`, run by `cargo test -p fgos-run-supervisor` |
| 5 | met | `supervision_verbs`: `a_widen_that_puts_one_path_in_two_unfinished_phases_of_one_wave_is_refused_and_records_nothing` |
| 6 | met | `backlog_checkpoint`: the open-plan test (two plans) and the closed fast plan test |
| 7 | met | `cargo test -p fgos-session-host -p fgos-run-supervisor`: 548 passed |
| 8 | met | independent review of the specs and skills found no blocking finding; its two wording errors are fixed |

Closing gate: `fgos release check --worktree` was green on all four checks at `fc76e6f287` (ticket `c-190866-1797428507952`).

## Review findings

| Phase | Finding | Disposition |
|---|---|---|
| 1 | A head's `--withdraw` was refused `flag-not-forwarded`; found by running the test the unit could not run | fixed, rechecked |
| 1 | The closed fast plan fixture broke the fast-lane rules by itself | fixed, rechecked |
| 1 | No proof of criterion 2; the open-plan test used one plan, not two | fixed, rechecked |
| 1 | `widen_refusal` is in `backlog_checkpoint.rs`, not in `supervision.rs` as the phase file says | rejected: the checkpoint test crate includes that file by path, without `supervision.rs`; there is still one judge |
| 1 | The checkpoint judges by the statuses in `plan.md`, the widen door by the recorded ones | deferred: described in supervision spec 4.2, row `p-zw7wpf3wxo` |
| 2 | The message repeated the code; the reply could be 1027 characters; text after the refusal lost the code | fixed, rechecked |
| 3 | Two wrong sentences in the supervision and run-supervisor specs | fixed; the lead read the diff, no second review |

## Deviations

- The phase worktrees did not run `test-affected.mjs` before their merge into the plan branch: the lead's seat cannot write
  there. The release check ran it on the combined tree instead.
- The plan branch was not rebased, because main did not move between the branch point and the land.

## Left over

- **Worktrees.** The land kept the plan worktree (`worktree-worker-state-preserved`). It, `-p01` and `-p02` go to the
  supervisor. The only uncommitted change in the plan worktree is an `AGENTS.md` edit made by the regenerate command,
  which drops the "Outside tools" section in a linked worktree (known row `p-aho4qjp3fl`). It can be discarded.
- **Live check.** No criterion needs one.
