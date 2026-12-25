# Closing report: a paths land with nothing to change is a clean no-op

The plan is delivered. It is on main as `4328bb9b01`, confirmed on origin with `git ls-remote`. The files the plan
changed are identical there to branch tip `e4a8a93cf2`, the tree the closing gate tested.

The closing gate (ticket `c-5406-1798194219657`, 58 minutes, outside the sandbox) answered `green: true` and
`noNewRed: true`: all Node tests, all Rust tests, the authority check and the format check passed.

## Acceptance criteria

All six are `[core]`. Each test below passed in that gate.

| # | Evidence |
|---|---|
| 1 | `a_paths_land_of_files_the_trunk_already_holds_answers_nothing_to_land_without_the_merge_slot` |
| 2 | `a_paths_land_that_finds_nothing_after_its_catch_up_answers_nothing_to_land` |
| 3 | `an_empty_paths_set_is_refused` |
| 4 | `a_paths_land_of_unchanged_files_exits_0_and_records_no_refusal`. This test returns early inside the fgOS sandbox and would still print `ok`. The gate ran as a host systemd scope, where that early return does not apply |
| 5 | `a_checkpoint_whose_files_all_equal_the_trunk_lands_nothing_and_still_settles`; a search for `land-paths-empty` in `apps/fgos/src` at the landed commit finds nothing |
| 6 | Read at the landed commit: `docs/platform/land/spec.md` has the flow, the `nothing_to_land` field, the narrowed refusal and the decision entry; the `land` description in `command-manifest.json` states the no-op answer |

## Added after the first review

Main gained the message bus while this plan ran: every land now sends the owner's other machines a notice that main
moved. A land with nothing to land sends none (`run_land` in `apps/fgos/src/wiring/land.rs`). This guard was reviewed
but has no test of its own. The existing test that a land which commits does send the notice passed in the gate.

## Left open, both low

- A no-op land that takes the slot can first push commits an earlier land left unpushed. It then sends no notice,
  although origin moved. Main refused that land before the notice too, so nothing got worse, and git still carries the
  commits to the other machines.
- `fgos backlog checkpoint` lands through `land_paths_held` and never sends the notice. It was so on main before this
  plan, and it is outside its scope.

## Not checked

- The new code has not run in the activated release. The land above used the release that was active before it.
- The branch land kept its own journal chain: `land-cleanup-deferred: operation-id-conflict`. The land itself succeeded.
- `fgos coding verify` was not run, because a lead has no grant for it. The gate covers its tests, authority and format
  checks.
- `two_concurrent_lands_into_one_target_serialize` failed once in a worker's run and passed when run again and in the
  gate. It tests branch lands and is already in row `p-nnb5zlde5n` as flaky under load.

## Runs

The owner approved at most two cases of 8 dispatches, 3 of them writing in each (`q-ovvdv5kpbi`). Case
`wf-run-1798176020470-c70b552d` used 7 and case `wf-run-1798189373355-644f2aa7` used 5; each used all 3 writing ones.

Three earlier closing gates ended as `runner-gone`, after 159, 78 and 11 minutes, because this lead's session was stopped
while they ran. A gate is a child of the session that asked for it. This is recorded as friction.

The worktree and the branch `paths-land-clean-no-op/plan` are kept (`branch-in-use`); the worktree is clean, so the
standing cleanup removes both.
