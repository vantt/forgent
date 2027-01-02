# Closing report

Landed on main as `ffca8e650784fae10d564b879b9b2531e931e84c` through the batch branch `batch/verify-land-unblock`.

Criteria 1 to 7 are met, checked against the landed code on 2026-12-29: the seat rebinds across a herdr pane and a plain process (`fgos-seat-binding` golden cases), a refused resume names what differs (`golden_bind`), a resume holds a new reservation and pays one dispatch (`packages/workflow/rust/tests/admission.rs`), a Unit blocked outside herdr resumes inside it and commits (`unit_run.rs`), and the seat-binding and workflow specs record it. The "outside a case" path of criterion 6 has no test of its own; the code it runs has no case condition.

The pre-land verify of the batch recorded one red, `eight_processes_write_without_losing_an_event_or_waiting_a_second` (a 1 s write bound, red under machine load 36 to 52). The batch changes neither that test nor the store. The owner chose on 2026-12-29 to land with it; row `p-jjtybtdbvd` owns it.

## Named debt

None.
