# Phase 7: review fixes, docs, skills and integration

## Inputs
Phases 1 to 6; the security report; `docs/platform/governance.md#decision-scope-to-holder-table`.

## Files
The footprint of row 7.

## Steps
1. Fix the accepted review findings, each with its test.
2. `docs/platform/fleet-coordination/spec.md` (ownership, operations, door order, sender roles, what another command
   channel must bring, D25), the pointers in the other platform docs, the message-bus spec rows that say the fleet channels are not built, `changelog.d/261229-1210-fleet-coordination.md`.
3. Skill text: the supervisor uses `fleet`; a lead asks it with `coordination-help` (D20); regenerate the skill copies.
4. Install gate: the claim directory under the machine state root is new runtime state; record whether it owes a doctor
   row. Confirm no new runtime dependency.
5. Merge main, run the event tests of criterion 3 and `fgos coding verify --base main`.
6. Closing report: the one live-proof follow-up row for the supervisor (criterion 11), with its not-before instant.

## Verify
`fgos coding verify --base main --worktree <plan worktree>` answers passed.

## Rollback
Revert the plan branch.
