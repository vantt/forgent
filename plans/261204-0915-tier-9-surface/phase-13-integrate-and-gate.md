# Phase 13: Integrate, gate, close the rows

Parked: the full gate is red on two tier-8 watcher tests in apps/fgos/tests/supervision_verbs.rs (notify :367, wake :432), red before this plan touched the file; cargo stops there, so fgos-distribution never runs. Closing work waits on branch tier-9-surface/p13i; lifts: lead:SUPERVISOR (coordination-help c7f3bfbca099c056)

Capability: `code:test`. Wave 5, after phases 1-12 and 14.

## Inputs

- `plan.md` Acceptance criteria 5 and 14, the Scope paragraph (rows closed with evidence), Owner questions.
- Every phase report under `plans/261204-0915-tier-9-surface/reports/`.
- `changelog.d/README.md` (fragment scheme).

## Files it may write

`plans/261204-0915-tier-9-surface/reports/**`, `changelog.d/**`, and the backlog row files named in the plan's
footprint.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`
   (host step). Record the `fgos-distribution` git-probe test names it ran (p-cgf7ssy6ua) and one run of the
   rust-host fixtures under `umask 002` (p-5d2e1c9a); close those two rows only on that evidence.
2. Add one `changelog.d/` fragment: agent hooks and timers point at the activated release, a set base needs
   `FGCTL_VERSION`, `fgos land --catch-up`, `fgos worktree targets`, the new doctor warning.
3. Close each `source` row with its commit; close p-eyzxyvsbhx with `4259868c5b`. Leave p-x2ta6ba5aj open with the CI
   count reached. If a source row keeps a remainder, reopen it in the same land and name it.
4. Write the closing report: the tier's §6 checks (dispositions applied, no leaderless plan, no unowned unmerged branch
   on T9 paths, owning tests green, doctor rows clean, model gate clean), the left-out table's state, and the owner list
   with reason and benefit (RUL104).

## Verify

The release check is green; `node scripts/plan-contract-check.mjs --plan plans/261204-0915-tier-9-surface` passes.
Pass condition: criterion 14.

## Rollback

Revert the integration merge; the rows reopen with the revert.
