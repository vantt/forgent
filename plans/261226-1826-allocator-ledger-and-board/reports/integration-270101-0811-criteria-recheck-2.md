# Criteria, checked again on the tree that rehearsal stage 1, run 3 tests

Phase 16, step 5, after round 3. Commit `31dc846f5c`, tree `5675c6ae77`, merge base `f8d7bf2548`.
Source: ticket `c-89071-1798737663515`, `fgos coding verify --base main` on the host, 2027-01-01 00:21 to 00:50: `passed: true`.

- **Rust:** 7,806 tests run, 7,805 passed, 31 skipped, 1 failed: `max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest`.
  The verify marks that red `inherited`: it fails the same way at the branch point. Row `p-on5xwnvs2q`.
- **Node:** the main run has 1,010 tests, 1,009 pass, 0 fail.
- **1 to 6, 9 to 35:** every test named in `phase-16-261227-2300-criteria.md` (plan branch) has a `PASS` line in this log. Criterion 27 is
  proven by `an_ended_entry_leaves_the_view_after_the_keep_time_and_a_late_report_reopens_nothing`, as in the recheck before this one.
- **7:** round 3 changed the Placement section (1.2) of the supervision spec in `018c830254`; that commit passed a reviewer
  (`unit-run-1798714799683-d5eeeb8c`).
- **8:** live, open by design.

## Reviews of round 3

| Commits | Run | Result |
|---|---|---|
| `018c830254`, pin in the plan file | `unit-run-1798714799683-d5eeeb8c` | reviewer passed; red team found one P1, a pin with a comment behind it is ignored; fixed in `a1495c5d89` |
| `a1495c5d89`, `2c55bc43ca` | `unit-run-1798724289156-4ef62176` | reviewer and red team passed in round 2 |
| `118023ada8`, `fa1fb39041`, pins on disk | `unit-run-1798733409811-fa8c1ef1` | reviewer and red team passed in round 2; one advice on test coverage of the forget race is open |
| `31dc846f5c` | `unit-run-1798737665181-6e7bf374` | passed |

Three P2 points the reviewer of `018c830254` marked `defer` stay open: the silent-pin notice names `--no-host` for a pin that stands in the
file; `backlog show` of a bare row does not show a pin that stands only in its plan's file; a render without a claim removes a hand-written
`host` line. They go into the closing report.

Not checked: real data, two real hosts, a real activation. That is phase 17. A stop condition there opens phase 16 again.
