# Phase 3: admission holds on the verdict's named findings (lead report)

Branch `work-pull-one-order-for-preparation-and-admission/p03`, in three commits:

| Commit | Change |
|---|---|
| `73430a3daa` | the phase |
| `3ad8597c6f` | review fixes |
| `fbcde5f40f` | overlaps name the focused plan's own colliding entries |

## Review

The first commit deleted `active_overlaps`, but `apps/fgos/src/wiring/supervision.rs:3862` (supervisor widen) still
called it, so the `fgos` crate did not compile. The worker tested only `fgos-supervision`; the lead found the break
with `cargo check -p fgos`. The footprint was widened for `apps/fgos/src/wiring/supervision.rs` and
`packages/supervision/rust/src/supervisor.rs` (criterion 3; L10 says every caller moves in the same change).

The reviewer reported 8 findings. Dispositions:

**Accepted and fixed in `3ad8597c6f`:**

- Widen overlaps now come from a focused verdict in which the widened plan replaces its own entry.
- `running_overlaps` is deleted. The read view takes its overlaps from one verdict.
- A node-less blocking finding (`facts-truncated`) holds every plan.
- Every unreadable plan dir is a verdict node (`read_all`). Judgement still comes from the `needsJudgement` subset.
- The read view passes the real unreadable list, so it agrees with the wake.
- The dangling-edge test asserts that judgement is raised.
- The report was corrected.

**Accepted and fixed in `fbcde5f40f`:** finding 6, which side of a pair the overlap names. The first fix named the
peer's entries, which broke the widen CLI wiring test (`apps/fgos/tests/supervision_verbs.rs:1554`). Before this
phase, both callers named the focused plan's own colliding entries, so that contract is restored, and it no longer
depends on pair order.

**Deferred** and recorded in `verdict-vs-today.md` as a known gap: a ready plan that depends on a cycle member, without
being in the cycle itself, stays `held-blocked`.

**Not added:** a `held-verdict-refused` wake case. The refusal hold is unit-tested through `admission_hold`.

## Proof (lead, outside the sandbox)

`cargo test -p fgos-supervision` passed every target (wake 59, portfolio 42, portfolio_verdict 9, and the rest).
`cargo test -p fgos supervis` passed, including `supervisor_widen_into_another_active_plans_footprint_waits_pending_and_reports_overlaps`
after `fbcde5f40f`. `cargo fmt --all --check` is clean. `reports/verdict-vs-today.md` finds zero ready plans whose
admission changes.

## Recheck

An independent recheck confirmed all 8 findings fixed and found no new admission bug. Three minor notes are deferred:

- When the widened plan has any blocking finding, widen now reports no overlap advice. This affects advice only.
- A truncated verdict holds every ready plan and raises judgement on every wake. This is the intended fail-closed
  behaviour.
- `read_with_refusals` still skips a `plan.md` it cannot read as text (`supervision.rs:760`; this predates the
  branch), so such a directory is not a verdict node.
