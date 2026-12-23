# Closing report: a planner or shaper asks before its end state, then finishes itself

All five phases are on main (last code commit `6280970f7c`). Delivered from one machine by fast-forward push, on the
owner's instruction not to use `fgos land` or `fgos release check`. No release check was run.

## Criteria

| Criterion | Result |
|---|---|
| 1 to 4, 6, 7 | Met, proved by the tests and skill text the plan names |
| 5 | Met. A follow-up fix also leaves a planner outside the cap after its approval question took its default |
| 8 (live proof) | Open: row `p-kg4viicevd`, waiting on the supervisor, due 24 hours after the carrying release is activated |

## Proof

The last affected-test run against main passed (885 Node tests, 0 failed, no Rust failure), with fmt, one-door scan and
the census tests clean. The heavy Node test files the runner defers to the full run were not run.

## Left open

- `p-levxkz7tmy` dev host runs no Node tests; `p-uk36cxipt4` stale staged host after a contract change.
- `p-6adhm5lsgo` flaky status-read and advance-lock test; `p-k6ohf42xkj` flaky memory-cap test under load.
- `p-uvkx4x7fej` short discussion id refused by `questions ask`; `p-7li57ys6fm` two rules for "delivered".
- `p-ycv24j633l` `can-i coding plan check` answers `ask`; `p-knh2bztbqw` head opening texts lack the new ending.
- Plan `261222-1321` was still unlanded: its rebase meets the changes to `wake.rs` and `wiring/supervision.rs`.
