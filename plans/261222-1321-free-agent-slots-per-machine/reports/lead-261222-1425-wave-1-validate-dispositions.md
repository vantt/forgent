# Wave 1: dispositions of the first plan validation

Lead report, 2026-12-22 14:25 (Asia/Saigon). Cases: phase 2 `wf-run-1797923079643-9760f0be`, phase 3
`wf-run-1797923083933-b670ce6f`. Validation runs: `unit-run-1797923317238-d1b28cb3` (phase 2),
`unit-run-1797923346094-1b877527` (phase 3). Both settled `blocked`, so `plan-validated` was not reached.

| Phase | Finding | Disposition |
|---|---|---|
| 2, 3 | The producer's claim has no `assessment.verdict` | accepted: the rerun names the field |
| 2, 3 | Impact posture given as a clean PASS on `tool.unprobeable` | accepted: the posture is degraded. The host answers `in-process`, but the GitNexus index is of 2026-12-10 (`e9340ee`) and does not hold the presence module; `rg` is the cross-check. `probe` is in the index: 16 dependants, 5 direct, rated CRITICAL |
| 2 | Risk rows cite wrong lines, and cite the plan instead of source | accepted: the rerun asks for source or command evidence |
| 2 | The threshold estimator lets the slow tail pull `high` down to 35, and one odd run can move it | accepted: brief step 4 decides on the 5 runs nearest the point; the settled rule (the point where slowness passes 1.5 times the idle median) is unchanged |
| 2 | `standard` is stored but not used by the estimator | accepted: step 4 |
| 2 | `runs.jsonl` has no bound; a bad regular file may stay and starve good ones; the 201st file has no test | accepted: step 5 and tests |
| 2 | Nobody is named for the 10-minute unreadable rule; lift against unknown pressure is ambiguous | accepted: the reader applies the rule; the lift comes first |
| 2 | The `probe` fallback names no error kinds, and its test filter is already green | accepted: step 6, a named test |
| 2 | No verify line builds without default features; `hardware()` has no test; the rollback note is wrong | accepted |
| 3 | The last verify line sees the old read but not the old write | accepted: the pattern is now `"presence-published"` |
| 2, 3 | The red-team seat could not read the producer's report | deferred: a permission of the seat, not of this plan; recorded as friction |
