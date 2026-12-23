# Wave 1 validation: what was found and what was done

Four `validate-plan` runs settled on 2026-12-23. The case records mark `plan-validated` as achieved for phases 1 and 2
although every receipt there says `passed: false`. That mark was not used: both briefs were corrected and are validated again.

| Phase | Run | Finding | Disposition |
|---|---|---|---|
| 1 | unit-run-1797988855591-ab36eaf7 | Step 3 allowed an unowned read and refused one another persona holds | accepted: `closedReads` is now the only thing that closes a read |
| 1 | same | `friction show` has no row, so `closedReads` would never see it | accepted: a coach row routes it to the host |
| 1 | same | `decide` never reads the manifest | accepted: the brief names the reader and the order |
| 1 | same | `coding: write` leaves its read leaves unmarked | accepted: marked in the pack manifest; needs a footprint widen |
| 2 | unit-run-1797988854746-db36a3c7 | The look breaks the catch-up race test and changes head writes | accepted: only the keeper looks first |
| 2 | same | The early return would skip `land-target-not-checked-out` | accepted: resolved first, with a test |
| 5 | unit-run-1797988856643-03aa1272 | Skills and rules do name `gh` | accepted: plan fact corrected, candidates listed |
| 5 | same | The probe file is outside the footprint | accepted: widen only if the phase hides anything |
| 5 | same | The effect reaches other projects | accepted: the finding must say so |
| 5 | same | `GH_CONFIG_DIR` elsewhere is not covered | deferred: it matters only if the phase hides anything |
| 6 | unit-run-1797988857682-2159329a | Passed; milestone refused for three uncited lines | rerun with the evidence shape spelled out |

The phase 5 reviewer's result was refused for its shape (`invalid-agent-result-claim`), so that run is not acceptance evidence.
All four phase worktrees and the plan worktree were gone when the lead woke, with their branches still at the base commit and
no commits on them. That fits row p-4hrd4znxmj, but what removed them was not confirmed.

## Second validation, on the corrected briefs

Phase 6 passed. The others answered `findings`; the first corrections held. The code review of each phase rechecks these.

| Phase | Run | Finding | Disposition |
|---|---|---|---|
| 1 | unit-run-1797990403180-210b3c34 | Pack fixtures without `effect` would be refused | accepted: a missing `effect` counts as `write` |
| 1 | same | `run-supervisor/rust/tests/head_request.rs` pins the old answer | accepted: footprint widened |
| 1 | same | Two shared skill texts send heads to `friction show` | accepted: corrected in phase 6, footprint widened |
| 2 | unit-run-1797990405545-9b7daaa7 | An unreadable origin would still take the slot | accepted: refused before the slot |
| 2 | same | Naming the checked-out branch as target defeats the refusal | accepted: the keeper names no target (phase 3) |
| 2 | same | Unpushed land commits would be pushed by the keeper | rejected as a defect: every existing catch-up does this; now stated |
| 2 | same | Citation format | rejected: the gate accepted the shape |
| 5 | unit-run-1797990406503-bdb2adc9 | `reports/` is missing from the phase row | rejected: the plan footprint covers the plan directory |
| 5 | same | Counting workers is wider than criterion 6 | rejected: the one list hides from both, so hiding would break a worker |
| 5 | same | A loaded rule already tells agents to use `gh` | accepted: the debt branch is expected; the phase still rules on each candidate |
