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

## Second pass, 2026-12-22 14:31

Phase 2 (`unit-run-1797924021961-ea82b4db`) reached `plan-validated` with findings. Phase 3
(`unit-run-1797924020808-1b8bc1c1`) did not: two citations were lists of lines, which the case does not read as
evidence, so its validation runs again.

| Phase | Finding | Disposition |
|---|---|---|
| 2 | A seat count through the holder list reads 0 inside a worker sandbox, so criterion 7 would fail silently (checked: `lanes.rs` `is_held`) | accepted: brief step 5 counts by `probe` only and answers `None` when it cannot read |
| 2 | `runs.jsonl` is rewritten by several projects at once | accepted: phase 4 collects under the `lane-door` lock |
| 2 | A half-written inbox file can be deleted; invalid JSON, unopenable files and linked directories are not settled; the reader can hide the stored level | accepted: step 5 and tests |
| 2 | "One forged run cannot move it" is false at the boundary | accepted: reworded, the 20..80 clamp bounds it |
| 2 | The threshold row has no source evidence, because the code does not exist yet | rejected: the function is pure and new; the red team worked the fixture by hand and got exactly 45/30, and the phase's test proves it |
| 3 | `presence-seen` is one file per machine for every project, so a dead machine may never turn stale (checked: `presence.rs` `observe`) | accepted: brief step 5 keys it by origin and machine, with a test |
| 3 | No changelog text for the per-project fix; stale sentence in spec 5b; three more test targets compile `presence.rs` | accepted: phase 6's fragment, step 6, Verify |
| 2, 3 | Wrong line numbers in validation reports | accepted as a fact of the reports; no effect on the briefs |

## Phase 3, third pass, 2026-12-22 14:46

`unit-run-1797924794513-beb6f603` reached `plan-validated` with findings.

| Finding | Disposition |
|---|---|
| The brief does not say how the origin key reaches `survey` in `provider.rs`, nor where the URL comes from | accepted: `PresenceDoor` answers it; the host uses `Inspect::remote_url`; all files are in the phase |
| Step 2 could verify, and so pin a key, before the machine and signer rules | accepted: the order of today is kept, stated in step 2 |
| No changelog fragment in phase 3 | rejected: the plan lands once, and phase 6's fragment carries the sentence |
| Impact posture written as PASS | accepted as a fact of the report: the posture is degraded |
