# Phase 11: M1 close and rc2

Done 2026-12-12: criterion 10 met at 13.8 s with the remaining 3.8 s as named debt (owner answer q-mnivqg6lfd A); see reports/m1-close.md.

Integration of phases 7-10 (and 1357, which lands on its own). Capability: `code:test`.

## Inputs
Phases 7-10 landed; `reports/m1-widen-repro.md` if written.

## Footprint
`plans/261207-1719-speed-stability-umbrella/reports/m1-close.md`.

## Steps
1. On an integration worktree at main's tip: `npm test`, `cargo test --workspace`,
   `fgos release check --worktree <integration worktree>`.
2. Ask for rc2 (carries 1357 if it landed): `fgos supervisor raise --kind coordination-help
   --ref plan:261207-1719-speed-stability-umbrella --reason "rc2: <tip sha>, release check <ticket>"`.
3. On rc2: `fgos git compact`, then `time fgos git status` on this repository; under 10 s (criterion 10).
4. Write `reports/m1-close.md`: gates, rc2 digest on both machines, the timing. The owner's machine split follows rc2
   (standing order 2026-12-07 10:40 step 3); it is not this plan's step.
5. Park (`lifts: lead:SUPERVISOR`) until rc2 is active before wave 5 starts.

## Verify
Gates green, rc2 digest recorded, `fgos git status` under 10 s on the installed release.

## Rollback
As phase 6.
