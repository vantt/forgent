# Dispositions of the first validate runs (2026-12-22)

| Phase | Finding | Disposition |
|---|---|---|
| 1 | A fast lead can drop `lane: fast` from its plan and lose the ceiling | accepted: the plan-file guard covers `lane` |
| 1 | A duplicate `--frame` key passes a first-match check | accepted: strict reading and a vector |
| 1 | No proof that the footprint answer reaches the relay | accepted: one wiring test |
| 1 | Reviewer: the phase is not implemented yet | rejected: validation runs before the work |
| 2 | A refused verb's over-long stdout is still cut and parsed | accepted: the check holds for any exit, a stderr code wins |
| 2 | The size check used `--request`, which never failed | accepted: measured with `--slices` |
| 2 | Tests of a wide scan leave the write scope | rejected as open: stated plan risk; a stale test is a widen or a fix unit |
| 3 | `failureCause: credential` faults the pool on resume and replay | accepted: the attempt counts as ended without its report |
| 3 | A named login stop still rotates and quarantines | accepted as today's behaviour, now stated |
| 3 | No proof for the persisted refresh outcome | accepted: `assignment_runner` test added |
| 1, 3 | Evidence cited line ranges, which the evidence form refuses | accepted: rerun with single-line citations |
