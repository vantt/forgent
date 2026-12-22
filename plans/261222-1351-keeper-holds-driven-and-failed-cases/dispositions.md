# Dispositions of the case wf-run-1797924328244-ca9091d5

The owner approved the frame (12 dispatches, 4 writing) in chat on 2026-12-22 14:25 (+07); the validateApprove grant is
recorded for `work:p-7ow6cecyge`. The answer to q-gk5z62jbdz itself is not in the question store yet.

## judge-ambiguity (unit-run-1797924332147-8151ddd7): clear

1. Frame and grant: answered, see above.
2. Who proves criterion 5 on fg-server: accepted; raised to the supervisor (event e3fd5a7cfc697a44).
3. Rows narrowed (no event for a failed run, discovery moved to p-6iycmpub6m): rejected as open; both are stated in
   `plan.md` (Decisions 3 and 6), which the owner let run.
4. Prose-only gate in a failed case: first rejected, then accepted on the evidence of validate-plan (below).

## validate-plan (unit-run-1797924424934-37f0e5ed): plan-validated reached, outcome findings

- A failed run can keep an open prose-only gate, so step 3 as written would raise an event for it, against Decision 3:
  accepted. While the status is `failed`, `case-failed:<outcome>` wins; criterion 4 holds for a case that has not
  failed. Reason: `open_gate_questions` in `records.rs` already lists gates of running and parked cases only, and a
  resume puts the case back to `parked`, where the gate is raised again. The phase file carries the rule. This reads
  criterion 4 more narrowly than its words, so it is reported to the owner before the land.
- "Return to planning" (red-team, round 2): rejected; the missing precedence is one rule, now written.
- The round-1 producer's result lacked `assessment.verdict`: rejected as a plan finding; round 2 replaced it.
