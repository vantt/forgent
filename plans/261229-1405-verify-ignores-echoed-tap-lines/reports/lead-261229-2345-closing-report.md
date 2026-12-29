# Closing report

Landed on main as `ffca8e650784fae10d564b879b9b2531e931e84c` through the batch branch `batch/verify-land-unblock`.

Criteria 1 to 3 are met: `a_bare_not_ok_line_inside_cargo_output_is_not_a_failing_name`, `a_not_ok_line_with_its_block_is_named_whatever_cargo_output_surrounds_it` and `a_red_check_fails_the_branch_only_when_the_branch_point_does_not_have_it_too`. The commands the plan names (`--test release`, `--test verify`) are now `--test all release::` and `--test all verify::`.

Criterion 4: the rule was replayed over 1,619 logs under `.fgos/runtime` on fg-server2. The only names it drops are `alpha` (112) and `beta` (28), the echoed fixture lines.

The split node failure line is covered as `lead-261229-2056-split-node-failure-line.md` records.

The pre-land verify of the batch recorded one red, `eight_processes_write_without_losing_an_event_or_waiting_a_second` (a 1 s write bound, red under machine load 36 to 52). The batch changes neither that test nor the store. The owner chose on 2026-12-29 to land with it; row `p-jjtybtdbvd` owns it.

## Named debt

None.
