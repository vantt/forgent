# Dispositions: validate-plan of case wf-run-1797941903013-da6bd802

Run unit-run-1797941963334-85514b5b (2026-12-22, outcome findings; `plan-validated` achieved).

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The mutation census holds the hash of `wal.rs` and is in neither the writes nor the widen | accepted | Census widened for criterion 1 and added to the slice's writes |
| 2 | Criterion 1 has no pass line and the narrow verify does not prove it | accepted | Pass line added to the brief: three concurrent copies of the whole lib binary each pass within 5 minutes; the lead repeats the measurement before land |
| 3 | Another slow lib test could make the criterion unreachable | accepted | Measured by the lead before the edit: the other 138 tests take 35 s in each of three concurrent copies |
| 4 | `slices.json` is untracked | accepted | It lands with the plan directory at close |
| 5 | A second plan, `261222-1840-fast-p-wqhrcfrpbq`, cites the same row | accepted | It is untracked, unclaimed and unknown to the store; raised to the supervisor |
| 6 | Going from 10,000 to 500 retires the scale proof | rejected | Every assertion stays. No branch depends on a count between 500 and 10,000 (all four reports agree), and the property and the 512-byte bound hold per operation |
| 7 | The plan omits `fgos release check --worktree` | rejected | A `lane: fast` plan closes at branch land and does not run it (AGENTS.md, rule `ready-plan-runs-unattended`) |

# Dispositions: implement run unit-run-1797942491281-3526a5f2 (commit 093122cb5e, outcome blocked)

| # | Finding | Disposition | Action |
|---|---|---|---|
| 8 | Three copies take 572 s at host load 27 to 44, and miss 900 s in a later round at load 31 to 40, while the first round took 139 s at load 5 to 9 | accepted | The count goes from 500 to 50 in the one fix unit. The test is bound by fsync, whose rate on this shared disk fell from about 215 to under 33 operations a minute per copy. At 33 a minute 50 operations take about 90 s. Lead decision: the property is per operation, and no assertion changes |
| 9 | The mutation census is stale | accepted | Regenerated and committed by the fix unit |
| 10 | `cargo test --workspace` fails two `fgos-human-gate` tests | deferred to the pre-land check | Both read `.fgos/config.yaml`, which the worktree does not carry; compared with the branch point before land |
