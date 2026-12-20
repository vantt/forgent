# Check-only rows (criterion 14)

Checked on main at `f530a3a10c`, 2026-12-20. None of these rows needed code; each is closed or kept by the evidence below.

| Row | Evidence | Verdict |
|---|---|---|
| p-f3vvnxyd43 (`fgos release run` answers only through a head's socket) | `docs/platform/packaging-distribution/spec.md` line 219, "Starting a release when no head is alive", added by `b68db60b60`. | Documented; nothing to build. |
| p-u7t6ws4ezy (identity lookup 15-25 s against a 20 s limit) | `fgos identity resolve lead`, three runs on this machine: 2.62 s (cold), 0.15 s, 0.16 s; the answer was `not-found` because no head named `lead` is alive, which still measures the whole lookup. Another run in the same hour: 0.47 s, 0.14 s, 0.14 s. | The lookup is in process and 40 to 100 times under the old figure. The 20 s limit is never near. |
| p-r3qqgwtcai (merge queue with independent review) | The land door is now a trunk transaction only (plan `261215-1220-land-trunk-transaction-only`, closing report `3429b8762b`, merge `dd0ba8be9b`; spec history entry of 2026-12-16 in `docs/platform/supervision/spec.md`). No queue, no verdict binding and no `land-branch.sh` exist. | Superseded by that plan. The row's "done when" (queue tests, verdict binding) describes a design that was removed. |
| p-ksba6jri66 (done plan leaves `fgos.plan.status` at running) | The `plan-no-progress` definition no longer exists under `core/watcher/definitions/`. The test `session_no_result_ignores_runs_that_settled_with_a_pass_or_findings_verdict` in `packages/supervision/rust/tests/definitions.rs` (phase 06) owns the neighbouring false-row behaviour. | The false row the title names cannot be raised any more. |
