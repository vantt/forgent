# Skills and rules use the new ending; integration

## Inputs

- The merged phases 1 to 4 on the plan branch.
- `core/skills/_shared/owner-communication.md`: the five-part question.
- `core/instructions/ready-plan-runs-unattended.md`: its first paragraph says plans need no per-plan owner approval.

## Files it may write

The files of phase 5 in the plan's phase table. Generated files change only through the regenerate command.

## Steps

1. Planning skill, path without a claimed item, and its done step: land the draft; dispatch the reality check to a fresh
   agent and record its findings; run the plan check; ask for approval; end the turn. When the answer comes: `Approve`
   means ack, set `ready`, `fgos session finish`; anything else means revise and ask again. With no subagent tool, ask
   the supervisor for a reader through `coordination-help`; the planner never reads its own plan as the check.
2. State the approval question's shape once, in the planning skill and in the shaping skill's exits: stage
   `approve-end-state`, the ref, first option labelled `Approve`, a default of "stays draft" or "stays open", and no
   deadline. The text gives the worst case and what was not checked. Changing the outcome, criteria or footprint after
   approval means asking again. Items beyond the rule go into the same question.
3. Shaping skills: land the branch with the file still saying `open`, ask, set `settled` on `Approve`, then `fgos session finish`. A `paused` exit skips
   the question and still finishes.
4. `planner.yaml` and `shaper.yaml`: decision boundaries and `on_wake` match this; setting an end state needs the owner.
5. Supervisor skill: an idle planner or shaper with an open approval question is waiting, not stuck; leave it alone.
6. `ready-plan-runs-unattended.md`: a planner's plan becomes `ready` only on the owner's approval; from `ready` to `done`
   it still runs without the owner. Fast-lane plans stay as they are.
7. Add the changelog fragment, update the opening goldens, and run `verify.regenerate.run` from `.fgos/config.yaml`.
8. Integration on the plan branch: run the pre-land verification of `domains/coding/AGENTS.md` and the closing gate.

## Verify

`cargo test -p fgos-agent-start-context`, `node --test test/setup/instruction-projections.test.mjs`,
`node --test test/setup/skill-wrappers.test.mjs`, `fgos coding verify --base main`, then
`fgos release check --worktree <path>`. Pass: all green and `noNewRed` is true.

## Rollback

Revert the plan's land; regenerated files return with it.
