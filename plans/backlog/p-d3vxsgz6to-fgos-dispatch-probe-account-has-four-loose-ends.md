---
id: p-d3vxsgz6to
title: "`fgos dispatch probe-account` has four loose ends found in the rc.10 live smoke (runner, priority low)"
status: done
priority: P3
area: execution-core
created: 2026-11-15
---

# Why

On 2026-11-15, account health A on rc.10 found that the verdicts were right but: (1) `--help` does not list `--leg`, which works; (2) stderr prints "credential refresh-ahead ... skipped (entry-unidentified)" twice for a gemini account through omp; (3) the harness leg leaves `.fgos/assignments/asgn_*_op_00N` directories behind (git-ignored) after a probe with no `--record`; (4) an openai-codex codex leg exited 1 with no reason code in its row.

# Done when

`--help` lists every accepted flag (from the route data); the refresh-ahead skip is logged once or only under a debug switch the product already has; a probe without `--record` leaves no assignment directory, or the directory is documented as intended; a failing leg always carries a reason code.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Plan 261204-0915-tier-9-surface phase 7 landed at 1125ee50a7 (2026-12-04), closing items 2, 3 and 4 and leaving item 1 as the open remainder:

- Item 2 (duplicate refresh-ahead stderr) and the quoted Node stderr text are gone.
- Item 3: a probe without `--record` leaves no directory in `<repo_root>/.fgos/assignments`; each claimed id directory is removed when the rounds finish and when a later claim fails. Proof `a_harness_probe_that_does_not_record_leaves_no_assignment_and_its_failed_leg_carries_a_reason`.
- Item 4: every non-`ok` harness row carries `reasonCode` — the run's failure code, else the classifier `matchedRule`, else the failure cause, else `no-failure-reported`; a panicking leg carries `probe-panicked`. Proof `a_leg_reason_is_the_failure_code_then_the_matched_rule_then_the_cause_never_the_outcome`.

Still open, and why the row stays `proposed`: the **direct** legs build their row in `packages/execution/engine/src/accounts/account_probe.rs` around lines 473-481 and still copy `result.reason` as `Value::Null` when the leg reports none, so a failing direct leg can still answer without a reason code. The path named in the original Done-when (`apps/fgos/src/wiring/dispatch_subs/account_probe.rs`) does not exist; the wiring lives in `apps/fgos/src/wiring/dispatch_subs/probes.rs` and the row is built in the execution engine. Item 1 (`--leg` in `--help`) was already done on main before this phase, through the route data in the command manifest.

Plan 261205-1653 (2026-12-07): landed in 57ec4ec2eb; reason_code moved into packages/execution/engine/src/accounts/account_probe.rs and both the harness and the direct legs use it; tests/accounts.rs.
