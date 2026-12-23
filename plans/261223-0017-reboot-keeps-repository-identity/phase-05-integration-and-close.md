# Phase 5: Whole-path proof, integration and close

Capability: code:test

## Inputs

- `plan.md`, all acceptance criteria; the merged plan branch.
- `apps/fgos/tests/supervision_verbs.rs`: `land_pushes_a_branch_and_fast_forwards_local_main_with_no_gate_or_config`, for the
  land fixture (private to that test binary, so build a small fixture of your own in the new file after its pattern and
  leave that file alone); `apps/fgos/tests/all.rs`, for how a test file is registered.

## Files

`apps/fgos/tests/renumbered_device.rs` (new), `apps/fgos/tests/all.rs`, `packages/git/contracts/mutation-census.v1.json` (generated),
`changelog.d/261223-0017-reboot-keeps-repository-identity.md`, `plans/261223-0017-reboot-keeps-repository-identity/reports/**`.

## Steps

1. Write one test through the `fgos` binary, "a repository whose disk got another device number still writes an event, lands a
   branch and creates a worktree". Its store and journal were written under another device number and the record holds
   that number as an alias. It is the wiring proof; the cases stay with the tests of phases 1, 3 and 4.
   Both tests are `cfg(target_os = "linux")`. The land fixture's pattern returns early with a `skip:` line inside an fgOS
   sandbox: skip only the land step there, never the event write, the repair or the worktree create, and the lead runs the
   file once outside a sandbox and sees no `skip:` line.
2. In the same file, the state found on 2026-12-23: the same repository without the record is refused, `fgos doctor --fix`
   repairs it, and the three operations then succeed.
3. Search again for persisted device numbers (`rg -n "\.dev\(\)|st_dev" packages apps`) and compare with the plan's table. Add
   what is missing to the closing report and to row `p-3h6j6f7nkt`.
4. Write the changelog fragment, first line `- Fixed:`.
5. Run the project's `verify.regenerate.run`, commit, run `fgos coding verify --base main`, then
   `fgos release check --worktree <path>`; `noNewRed` must hold.
6. Land the plan branch. In the closing report name criterion 7 as the live-proof follow-up of `lead:SUPERVISOR`: after the
   next reboot of fg-server2, `fgos questions` and one land work with no hand repair, and `stat -c %d .` shows whether the
   number changed. Ask the secretary for its row.

## Verify

`cargo test -p fgos --test all renumbered_device` passes and `fgos release check --worktree <path>` reports no new red.

## Rollback

`git revert` of the land commit.
