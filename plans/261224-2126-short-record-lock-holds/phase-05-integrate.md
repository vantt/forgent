# Phase 5: Integrate and close

Capability: `code:implement`. Serves criterion 10 and the closing gate.

## Inputs

- `plan.md` (Design), and the commits of phases 1 to 4 on the plan branch.
- `../../docs/platform/work-state/spec.md`: the verb table and "Render and reverse load".
- `../../docs/platform/supervision/spec.md`: the Withdraw and Fast-lane limit paragraphs.
- `../../changelog.d/README.md`.

## Files this phase may write

The footprint of row 5 in `plan.md`.

## Steps

1. Replace the sentences that say the checkpoint holds the record lock from its sync to its settle, and that an add runs
   its search inside it, with the new rules. Add the decision to the work-state decision history through the
   documentation write door (`fgos doc locate`).
2. Correct the withdraw paragraph (merge slot first, then the record lock, so it also waits behind other lands) and the
   fast-lane paragraph (the checkpoint no longer asks its check under the record lock).
3. Correct the checkpoint text in `backlog-door.v1.json` and in the command manifest together; the schema test compares them.
4. Write the changelog fragment.
5. Run the pre-land verification of `domains/coding/AGENTS.md`, then the closing gate, then land.
6. In the closing report name the live proof (criterion 9): owner supervisor, due 24 hours after activation. The reading
   counts only when the oldest line of the hold file is at least 24 hours old. Ask the
   secretary for its backlog row.

## Verify

`fgos coding verify --base main` on the committed tree, then `fgos release check --worktree <path>`. Pass: the first is
green and the second answers `noNewRed`.

## Rollback

Revert the land commit.
