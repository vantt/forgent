# Phase 9: The T8 model rows say what the code is

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-7 phase 3 (`261204-0552`, "The T7 model rows say what the code is") has landed; it shares `components.yaml`, `contracts.yaml` and `test/architecture.test.mjs`, and it settles whether `core/` paths count for ownership.

Capability: `code:implement`. Wave 4, after phases 1-8. The lead lifts it, with a land that sets the row to `ready`,
once tier-7 phase 3 has landed. Scan `scan-tier-8.md` model gaps G1-G5 and D4 as re-checked; work-state items D-T8-2,
D-T8-3 and D-T8-5 of this plan's gather.

## Inputs

- `plan.md` Outcome 9, criterion 12; phases 1-8 reports; tier-7 phase 3's report (the `core/` coverage answer).
- `packages/component-authority/model/components.yaml`:
  - supervision near 707-743: exceptions for `watcher.rs`, `notify.rs` (infra), `queue.rs`, `portfolio.rs` (domain);
    none for `land.rs`, which spawns `sh` (near 199); `owns` does not name plan admission; `mustNotOwn: code land
    decisions` (near 740) contradicts `land.rs`. Uncovered: `core/watcher/`, `core/skills/fgos-supervisor/`,
    `core/config-standard/{supervisor,watcher}.yaml`, `scripts/plan-contract-check.mjs`.
  - work-state near 601-706: paths lack `docs/platform/work-state/`; per-file hexagon tags that do not match the code
    (`decision-question.mjs`, `retrospective-doors.mjs`, `work.mjs` (kernel), `intake/plan.mjs` (use-case) import
    `node:fs`; `packages/work-state/rust/src/*.rs` (domain) use `std::fs`).
  - documentation near 1203-1224: the reason names plan `261127-1003` as active; it is `draft`.
- `packages/component-authority/model/contracts.yaml`: stale "path prefix did not cover" notes at about 1214, 1223,
  1232 (portfolio), 1581, 1590 (supervision), 1653, 1662, 1671, 1680 (work-state).

## Files it may write

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/contracts.yaml`,
`test/architecture.test.mjs`, and its report.

## Steps

1. Supervision: give `land.rs` the hexagon it is (infra, with the reason), name plan admission in `owns`, make
   `mustNotOwn` say what supervision really must not own, and own the uncovered files the way tier 7 settled `core/`
   (if `core/` does not count, say so in the report and leave them). Use `fgos authority declare update` where it
   serves.
2. Work-state: add `docs/platform/work-state/` to paths; set each listed per-file hexagon to what the file does, or
   drop the exception when the row's default already says it.
3. Documentation: rewrite the reason to the plan's real status.
4. Drop the nine stale notes.
5. Change `test/architecture.test.mjs` only where a fixture names the old values.

## Verify

`node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`. Pass condition: criterion 12.

## Rollback

Revert the phase's merge commit.
