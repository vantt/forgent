# Phase 6: M0 close and rc1

Integration of phases 1-5. Capability: `code:test`.

## Inputs
Phases 1-5 landed on main; `reports/m0-doctor-memory.md`, `reports/m0-ci.md`, `reports/plan-time-split.md`.

## Footprint
`plans/261207-1719-speed-stability-umbrella/reports/m0-close.md`.

## Steps
1. On an integration worktree at main's tip: `npm test`, `cargo test --workspace`, then
   `fgos release check --worktree <integration worktree>`.
2. Record the first Linux CI run on main after phase 3 (`gh run list --branch main --workflow ci.yml`): shell-lint,
   cargo workspace and herdr-dashboard must pass (criterion 3). Red: open the failing job and fix through phase 3's
   footprint before continuing.
3. Ask for rc1: `fgos supervisor raise --kind coordination-help --ref plan:261207-1719-speed-stability-umbrella
   --reason "rc1: <tip sha>, release check <ticket>"`. lead:SUPERVISOR builds it on fg-server2 and stages it to
   fg-server by the manual route (standing orders 2026-12-06 07:22, 2026-12-07 10:40).
4. When rc1 is active, confirm `fgctl upgrade` completed its last step and
   `systemd-run --user --scope -p MemoryMax=4G fgos doctor --json` exits 0 on the installed release.
5. Write `reports/m0-close.md`: gate results, CI run id, rc1 digest on both machines, the doctor check, and the
   largest non-unit cause from phase 5 (it informs M1's order inside wave 3).
6. If rc1 is not built yet, park this phase (`Parked: rc1 pending; lifts: lead:SUPERVISOR`) rather than starting
   wave 3.

## Verify
All gates green, CI green, rc1 digest recorded for both machines, doctor exits 0 under 4 GB on the installed release.

## Rollback
Nothing to revert in code; an rc is rolled back by activating the previous release through lead:SUPERVISOR.
