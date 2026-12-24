# Phase 10: Documents and closing gate
Parked: follows phases 8 and 9; lifts: 261224-1547-fgosd-machine-daemon

Capability: `code:test`. All criteria once more on the combined tree; the record of 11 and 12.

## Inputs

- The plan branch with every phase merged; the acceptance criteria in `plan.md`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Bring `docs/platform/message-bus/spec.md` to what was built, with decisions D1 to D10 in its history section. Add the changelog
   fragment.
2. Regenerate the mutation census and the suite baseline with their own commands.
3. Run every test file named in the criteria. Measure private memory at idle with one peer and record it.
4. Closing report: evidence per criterion; criterion 11 as one follow-up owned by the supervisor (100 mails between fg-server and
   fg-server2, 24 hours after the release is activated on both); what is left of criterion 12 under `## Named debt`.

## Verify

`fgos release check --worktree <plan worktree>` answers `noNewRed`, `fgos coding plan check plans/261224-2212-message-bus-level-one` is
clean, and the message-bus and fgosd workflows are green for the pushed plan branch.

## Rollback

Revert the land commit; on a machine that already runs it, set `messageBus.enabled: false`.
