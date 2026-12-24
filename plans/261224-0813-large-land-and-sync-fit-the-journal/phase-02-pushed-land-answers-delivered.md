# Phase 2: A pushed land answers delivered

Capability: code:implement. Decision: D2. Criteria: 6, and the land half of 7.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design.
- `packages/land/rust/src/land.rs`: `drive`, `unsettled`, `name_recovery`, `land_branch`, `LandOutcome`.
- `packages/land/rust/tests/land.rs`: `a_publish_that_fails_after_the_push_is_not_settled_and_names_the_recovery_verb`
  and the tests of a lost push answer.
- `apps/fgos/src/wiring/land.rs`: `run_land` and the text answer, which already prints `checkoutWarning`. Read only.
- `docs/platform/land/spec.md`: sections 2, 3, 4 and 6.

## Files

- `packages/land/rust/src/land.rs`
- `packages/land/rust/tests/land.rs`
- `docs/platform/land/spec.md`

## Steps

1. Turn the existing test into the test of criterion 6 and see it fail: `Ok`; `main_sha` is the candidate and equals
   origin's main; the warning names the cause and `fgos git recover`; the pins, the branch and its worktree remain.
2. In `drive`, when `publish_land` fails after the push was acknowledged or read back as delivered, build the outcome
   from the candidate instead of a refusal. Leave the session open for recovery and stop the slot clock, as `unsettled`
   does. Put the cause code and detail in `checkout_warning`.
3. Skip the worktree removal and the branch deletion for such a land. Say in `branch_kept` that the local target does not
   hold the commit yet. An `Attempt` variant of its own keeps this out of the normal path.
4. Check every caller of a branch land for the assumption that success means the local target moved: search for
   `mainSha`, `main_sha` and `land_with` under `apps/` and `packages/`. Report each with its verdict. If one needs a
   change, widen the footprint through `fgos supervisor widen`.
5. Leave refusals before the push, a rejected push and an undecided push as they are.
6. Update the land spec: the meaning of the warning in section 2, "Push outcomes" in section 3, `land-recovery-required`
   in section 4 where it needs it, and one entry in section 6.

Write no plan id, phase number or finding label in code comments, test names or commit messages.

## Verify

- `cargo test -p fgos-land` passes.
- `fgos coding test run --base <branch point>` shows no new red, compared by test name.

## Rollback

`git revert` of the phase commit. It stands alone.
