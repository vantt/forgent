# Phase 7: dispositions of the plan validation

Case `wf-run-1797949385887-baee2f1a`, ticket `c-178489-1797951459410`, outcome `findings`; the case records `plan-validated`
as achieved. The producer and both red-team passes say READY WITH CONSTRAINTS; both reviewer passes say NOT READY, over how
the validation report is written, not over the plan.

| Finding | Disposition |
|---|---|
| The record's seconds, CPU seconds and pressure have no stated span; whole-run seconds would skew the learned thresholds | accepted: all three are the cargo child's when one ran (steps 3 and 4, with tests) |
| A confined seat cannot write the metrics line, so the last pass condition cannot be met there | accepted: the lead makes that run outside the sandbox; the unit test proves the line |
| The new mount is a channel between seats, blind ones included | accepted: the confinement spec says so (step 1). The mount itself is settled by the owner |
| What happens when the inbox cannot be made is not said | accepted: no mount, never a refused dispatch (step 1, with a test) |
| `docs/how-to/use-fast-test-feedback-commands.md` lists the metrics line's fields and is outside the footprint | recorded, not done: named in the closing report as a follow-up |
| A test run a head makes in its own sandbox leaves no record, while criterion 7 says "every" | recorded: owner amendment 3 gives the directory to workers only. The closing report states this limit against criterion 7 |
| The degraded impact posture is written as PASS | accepted as a fact of the report: the posture is degraded |
| The cited policy test covers the older mount only | accepted as a fact of the report: the new tests are the phase's own work |
| The inbox-flood risk does not cite phase 2's file | accepted as a fact of the report: the owner is `phase-02-pressure-and-level.md`, already delivered on its branch |
