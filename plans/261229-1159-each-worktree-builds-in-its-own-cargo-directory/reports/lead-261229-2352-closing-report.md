# Closing report

Landed on main as `ffca8e650784fae10d564b879b9b2531e931e84c` through the batch branch `batch/verify-land-unblock`.

Criteria 1 to 7 are met, checked against the landed code on 2026-12-29; the numbers of criterion 6 are in `build-measurements.md`. Two proofs are weaker than the rest: no test writes into the build directory from inside the sandbox (criterion 3 rests on the mount assertion), and no test trims a worktree directory that is over its own cap (criterion 5). The default cap landed as 30 GB, not the 20 GB of the plan text.

Criterion 8 is a live proof for the supervisor, carried by the backlog row "Live proof after the release: each worktree builds in its own directory", due 24 hours after the release is activated.

The pre-land verify of the batch recorded one red, `eight_processes_write_without_losing_an_event_or_waiting_a_second` (a 1 s write bound, red under machine load 36 to 52). The batch changes neither that test nor the store. The owner chose on 2026-12-29 to land with it; row `p-jjtybtdbvd` owns it.

## Named debt

None.
