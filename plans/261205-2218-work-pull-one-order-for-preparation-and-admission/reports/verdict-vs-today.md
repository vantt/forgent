# Admission verdict vs today's rule (phase 3)

Method: the live `plans/` tree read by hand from each plan's frontmatter. `fgos resource-check --portfolio` could
not be run in this sandbox (the command was refused for approval), so the findings below are derived from
`blockedBy` and `footprint`, not copied from a tool run. The lead should rerun it once outside the sandbox and
compare with this table.

New rule: a ready plan is held when the portfolio verdict has a blocking finding naming it
(`held-cycle`, `held-dangling-edge`, `held-footprint-empty`, `held-footprint-entry-invalid`). Today's rule held
only on footprint (`footprint-empty`, `footprint-entry-invalid`). The new rule checks the verdict before
`held-blocked`, so a cycle or a dangling `blockedBy` is a named conflict, not a wait.

## Result: zero plans change admission answer

Ready plans (the only ones the admission loop considers):

| plan | blockedBy | footprint | answer today | answer now |
|---|---|---|---|---|
| 261205-1653-stabilize-unit-runs-release-and-heads | 261205-0611-stabilize-land-door-gate-and-reads (exists) | present | held-blocked until done | same |
| 261205-1653-stabilize-speed-resources-and-flaky-tests | unit-runs plan (exists) | present | held-blocked | same |
| 261205-1709-stabilize-install-and-other-projects | speed-resources plan (exists) | present | held-blocked | same |
| 261205-2102-component-authority-active-gate | land-door plan, speed-resources plan (exist) | present | held-blocked | same |
| 261125-2137-domain-agnostic-item-component | install plan, component-authority plan (exist) | present | held-blocked | same |

Every `blockedBy` of a ready plan names an existing plan directory, no chain is a cycle, and every footprint is
non-empty, so no blocking finding names a ready plan.

The five dangling-edge findings the lead reported sit in old plans (for example `blockedBy:
project:plan/260930-tier-rigor-consolidation`). None of those plans is `ready`, and a finding names only its own
plan, so they cannot hold another plan. They stay real findings for their owners to fix in those plans.

## Findings that do not change admission

Seven `running` plans have no `footprint` at all, so the verdict reports `footprint-empty` for each:
`261017-1313-fgos-platform-program-board`, `261018-0914-git-component-fgos-git`,
`261020-1757-test-governance-port-inventory-and-slow-file-extraction`,
`261020-2014-cook-p5-fgos-cook-coordination-loop`, `261023-1649-yaml-config-slice-c-node-door-cutover`,
`261106-1216-doctor-readiness-only`, `261114-2051-rust-verb-migration-program`. The admission loop skips non-ready
plans and today's rule gave the same hold, so nothing changes. They are real findings for `fgos resource-check
--portfolio` readers; fix them in those plans, never by loosening the ruleset.

## Behaviour differences in advice (not admission)

- The overlap list in `fgos supervisor plans` now comes from one verdict computed once for the view
  (`portfolio::plan_overlaps`). It always names the peer's own entries that overlap the plan (for example
  `src/a/**` of the running plan), where the old rule named the ready plan's entries (`src/a/inner.mjs`). Same
  pair, different side of the shared entry; the side no longer depends on which plan comes first in the portfolio.
- `supervisor widen` reports its overlaps the same way: a verdict over the portfolio with the widened plan
  replacing its own entry, focused on it, and its collision advice against every other active plan.
- A running peer with one invalid entry and one valid entry is now reported as an overlap on its valid entry
  (the old rule ignored the peer). The peer is itself blocked by the verdict; it never holds the ready plan.
- A `blockedBy` that names no plan is now `held-dangling-edge` and needs judgement; before it was
  `held-blocked`, a silent wait that could never end.

## Known gap

A ready plan that depends on a cycle member, without being in the cycle itself, stays `held-blocked`: the cycle
finding names only the members, and the dependent waits on a plan that can never be done.

## Retired tests and their owners

- `running_overlaps` was deleted (it ignored its plan's own footprint and recomputed the verdict per row). The
  read view takes overlaps from one verdict computed once. Its tests in `tests/portfolio.rs` now go through
  `plan_overlaps`; the collision facts themselves are owned by `tests/portfolio_verdict.rs`.

- `active_overlaps_compares_ready_and_running_plans_and_skips_self` (`tests/portfolio.rs`): `active_overlaps` was
  deleted; it had one caller outside the test, `supervisor widen`, which now reads the verdict's collision advice
  through `plan_overlaps`. Its behaviour (collisions between active plans, finished plans
  excluded) is owned by `two_active_plans_sharing_a_path_are_reported_as_a_collision` and
  `a_finished_plan_claims_nothing_and_a_blocked_by_on_it_is_not_dangling` in `tests/portfolio_verdict.rs`.
- `footprint_problem` was deleted. Its cases moved to the same tests, now asserting `held-footprint-empty` and
  `held-footprint-entry-invalid` through `admission_hold`.
