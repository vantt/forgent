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

   Recorded: no doctor row. The claim files (`<state root>/fleet-coordination/claims/`) and the command tickets have no
   state a person has to repair: both are removed after a day when the next call arrives, the runners' log is rolled at
   256 KiB, a ticket whose runner is gone is closed by the keeper, recorded, and raised as a tending failure, and
   `fgos fleet record` and `session-host.ticket` report the calls. No new config key beyond the switch already in
   `core/config-standard` and `core/config-schema`, and no new external program or crate.
5. Merge main, run the event tests of criterion 3 and `fgos coding verify --base main`.
6. Closing report: the one live-proof follow-up row for the supervisor (criterion 11), with its not-before instant.

## Verify
`fgos coding verify --base main --worktree <plan worktree>` answers passed.

## Rollback
Revert the plan branch.
