# Phase 8: Urgent item skips a busy lead

Row p-u45wrvmnre. Criteria 6, 7. Depends on phase 5 (M1 released; `sources.rs` and the spec were written in wave 1).

## Inputs

- `packages/supervision/rust/src/wake.rs` (admission, `Activity`, `StopSession::activity`, `held-no-lane`,
  `CAPACITY_KINDS`), `portfolio.rs` (`order`, `admission_verdict`), `keeper.rs`, `sources.rs`.
- `docs/platform/supervision/spec.md` 1.2 ("Sleep and wake", not-delivered note) and its 2026-11-30 decision line;
  `core/skills/fgos-supervisor/SKILL.md` line "An urgent item is never given to a busy lead".
- Plan `261129-0719-stop-wake-never-fire`, `phase-06-urgent-yield.md` outcome (why the yield was rejected) and the kept
  branch `stop-wake-never-fire/p06` (`27f1659314`) as evidence, not as code to restore.

## Footprint

`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`,
`packages/supervision/rust/src/sources.rs`, `docs/platform/supervision/spec.md`,
`plans/261208-1813-no-waiting-on-people/reports/urgent-definition.md`, `changelog.d/261208-1813-no-waiting-urgent.md`.

## Steps

1. Find the code points where an item reaches a lead: admission of a `P0` plan beside a running lead, a
   `coordination-handoff` or `coordination-chore` event aimed at a lead role, a mail wake of a lead. `rg` the
   `Activity::Busy` uses and the wake's event actions; write the list in `reports/urgent-definition.md`.
2. Define urgent as plan priority `P0` (stop-and-wake D4); record any wider candidate (`coordination-chore`) as the
   named debt of criterion 7 with the guard that enforces what exists.
3. Tests first in `tests/wake.rs`: (a) an urgent item whose natural holder is `Busy` goes to the next idle holder when
   one exists; (b) with no idle holder and no free lane it waits (named hold, no typing, no stop) and a `lane-freed`
   then takes it; (c) a non-urgent item is unchanged; (d) an `Unknown` activity is treated as busy, never free.
4. Implement as a guard in the existing decision using the existing `Activity` port; no sleep, no stop, no yield (the
   rejected design). If step 1 finds no path that hands an item to a lead, record that, pin the guard that exists
   (admission order puts `P0` first and `session type` refuses a target with no event) with the tests of step 3 as
   far as they apply, and close the row by evidence.
5. Update the spec: replace the "Not delivered ... there is no urgent yield" sentence with the settled behaviour, and
   make the supervisor skill's line a pointer (skill file belongs to phase 1's wave, edit it here only if phase 1 is
   `done` and its commit is on main; otherwise leave it).
6. Changelog fragment.

## Verify

`cargo test -p fgos-supervision --test wake urgent`. Pass: the four cases of step 3 pass; case (a) fails with the guard
removed.

## Rollback

`git revert`; urgent handling returns to skill text only.
