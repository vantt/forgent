# Phase 9 Report: Backlog Reconciliation Green

- **Plan:** `plans/261208-1033-full-gate-green-under-load/plan.md`
- **Phase:** `plans/261208-1033-full-gate-green-under-load/phase-09-backlog-reconciliation.md`
- **Row:** `p-xwlnza4fsz`
- **Date:** 2026-12-08

## What changed

Updated `docs/history/backlog-execution-reconciliation/RECONCILIATION.md` without modifying `scripts/check-backlog-reconciliation.mjs` or weakening its rule (`q-tvhmli3fns`):

1. **Closed/dropped rows (15):** Removed `### <id> — verdict:` headings for the 15 previously reconciled rows whose `plans/backlog/*.md` status is now `done` (7: `tsk-p7-shadow-binders`/`p-kqoljdbtbf`, `p-51f4eb7e`, `p-4b7dd2ed`, `p-26c4a4fd`, `p-b91d487a`, `p-c3a41d07`, `p-c7e90b52`) or `dropped` (8: `p-782e25aa`, `p-88b4ae1e`, `p-b822cf9f`, `p-bb89e653`, `p-dc785743`, `p-af05e742`, `p-4c81ca74`, `p-58f890f3`), preserving their prior verdicts and current status in a historical table under `## Closed or dropped since prior reconciliation (2026-12-08)`.
2. **Retained baseline rows (19):** Preserved the 19 existing sections that remain `status: proposed` in `plans/backlog/` (`3` `resolved`: `STR70a`, `p-810b034e`, `p-73d99989`; `2` `partial`: `p-09351985`, `p-2a39f940`; `14` `open`).
3. **Newly reconciled `proposed` rows (211):** Read all 211 unreconciled `proposed` row files under `plans/backlog/` (`p-1837c4c7` through `wf-reopen-watch-measurements`) and added a section for each summarizing its title, why, done-when, related plan/discussion/notes, and reconciliation status:
   - `p-3s3x2sjk7e` (`stale`): `test/direct/merge-gate.test.mjs:375` replaced `< 5000` with `< DEFAULT_LOCK_WAIT_MS / 2` in `fa5fe80ec3` (confirmed and closed in phase 10).
   - `210` rows (`open`): genuinely still proposed, deferred, blocked on cross-OS/live verification, assigned to active plans (including `261208-1033-full-gate-green-under-load`), or noting partial commits whose full Done-when requires code/live verification or owner judgment beyond the row (and because `scripts/check-backlog-reconciliation.mjs` requires a `tsk-*` item id for `resolved`/`partial`).
4. **Totals:** Updated `## Result` and `## What this leaves for a person` for the **230** `proposed` rows (`3` `resolved`, `2` `partial`, `1` `stale`, `224` `open`).

## Verification

- `node scripts/check-backlog-reconciliation.mjs` -> exit `0`: `OK: all 230 proposed PBI rows reconciled with evidence.`
- `node --test test/scripts/doc-health.test.mjs` -> exit `0`: `12` passed, `0` failed, `0` skipped.
- `git status --short` -> only `docs/history/backlog-execution-reconciliation/RECONCILIATION.md` modified and `plans/261208-1033-full-gate-green-under-load/reports/phase-09-backlog-reconciliation.md` added (both within write scope).

## Remaining / Notes

- `p-xwlnza4fsz` itself remains `status: proposed` in `plans/backlog/` and is reconciled as `open` here until phase 10 / plan close lands it on `main`.
- When phases 1–8 or concurrent branches add or close rows under `plans/backlog/`, phase 10 integration should re-run `node scripts/check-backlog-reconciliation.mjs` before landing.
