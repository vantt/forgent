# Rehearsal stage 1, run 3: the lead's verdict (2027-01-01)

**Stage 1 passed. Stage 2 does not start yet:** the run found a defect under a hold that is fixed first. Measured result:
`rehearsal-*-stage-1-run-3-result.md` in this directory. Commit under test `31dc846f5c`.

## Checked by the lead in the raw files
- The `allocator` step in all 13 keeper files of `new`: 2,282 to 3,827 ms. Limit 15 s.
- The two runs under the hold: `snapshot` 222,202 and 225,532 ms, `wake` 232,512 and 238,207 ms. The other 11: 5.3 to 6.5 s and 10.2 to 19.4 s.
- Claims on the origin of `new` did not grow in the held run (194 before and after).
- Not recomputed by the lead: the 766 board rows and the store's completeness; taken from the report.

## Question 1: the slow run under a hold is a defect, and is fixed before stage 2
Cause, read in the code, not yet measured by part: `KeeperPlayers::held_by_the_owner` (`apps/fgos/src/wiring/supervision.rs`) asks
`holds::bars` for every record. With a standing hold each ask reads all plans, all work items and the record's view again, and for an
unclaimed address also the claim on origin. With no hold it returns after reading the ledger, so nothing showed before. It
happens in `snapshot` and again in `wake`.
- It matters more on a real machine: in the rehearsal origin is a local directory; there each ask goes over the network.
- While the keeper run lasts, nothing else of the keeper's work is done. "Step above 60 s" in stage 3 means any step, not only the allocator's.
- Fix: one read per pass for judging the records; the check right before a start stays a fresh read.

## Question 2: one new claim per run while every start fails
Accepted for this condition. It asks that the same facts are not written twice, and no claim or entry was repeated. Every start fails here by
design, and the old release claims at the same pace. What stays open: on a machine whose terminal host is broken, claims without a head pile up
past the planner cap. That is a follow-up, named in the closing report.

## Not proven by this stage
That a person's start passes a hold and reaches an agent: the start passed the hold and stopped at the missing terminal host. Stage 3 shows it.

## Next
1. Merge main into the branch (the release now active has a source the branch lacks), fix the defect, review, one full verify.
2. Measure a keeper run under a hold again on the fixed commit. Stage 1 is not repeated as a whole: the fix touches only how a hold is read.
3. Ask the owner for stage 2.
