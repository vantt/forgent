---
title: "Window ledgers: git keeps only a recent window of a ledger"
status: draft
source:
  - p-jgskfk2czl
---
# Window ledgers: git keeps only a recent window of a ledger

Input: `design.md` (owner answers 2026-12-28: decisions 1-5 all A). Base: `plan/store-window-ledger` at `5751d38400`.

## Outcome
A mergeable ledger may declare `durable: "git-window"`, `keep: N` days and `period: P` days (1..N, default N). Git
holds its events for at least N and under N+P days, as per-period, per-machine refs that each start with a snapshot.
No coordinator, no rewritten history, nothing unpublished is lost. A general store feature; forever ledgers unchanged.

## Non-goals
Ordered window ledgers; converting a ledger with history; a config key; `VACUUM` or forced `git gc`; declaring any
window ledger in product code (the allocator does that in its own branch).

## Corrections to the design (checked in code on the base; each is built into a phase)
1. **Recorded form `none, N` loses state after a rollback.** An older release has no fold rules for the ledger;
   `merge_rules` then answers "all folds merge" (0 of 0) and retention prunes into a floor with no states. Record
   `none, forever, mergeable`; days and period stay in the declaration only. Phase 1 proves both halves.
2. **No new fetch mapping or doctor step is needed.** `GitDriver::fetch_family` mirrors an explicit remote family
   (mail bodies use it). It does not remove stale mirrors; the window code must.
3. **Ref name** carries the period's end day, not `time/(P*86400)`: `refs/fgos/window/<slug>.<end-day>.<machine-id>`,
   `end = (floor(day/P)+1)*P`. A ref is deletable when `today >= end + N`. Safe across a changed N or P.
4. The journal risk is narrower than stated: `wal.rs` validates any `refs/fgos/` resource, not a family list. What
   an older release does with an unfinished window chain is still untested (phase 1).
5. Also missing from the design: `revert.rs` refuses a non-git ledger today; `pace.rs` must count unpublished window
   events; a fold that forgets ids needs a horizon taken from event data, never from a clock.

## Phases
| # | File | Needs | Wave |
|---|---|---|---|
| 1 | [rollback proof](phase-01-rollback-proof.md) | - | 1 (gate) |
| 2 | [declaration and port](phase-02-declaration-and-port.md) | 1 | 2 |
| 3 | [core window rules](phase-03-core-window-rules.md) | 2 | 3 |
| 4 | [git window adapter](phase-04-git-window-adapter.md) | 2 | 3 |
| 5 | [sync and retention wiring](phase-05-sync-and-retention.md) | 3, 4 | 4 |
| 6 | [recovery and reporting verbs](phase-06-recovery-and-reporting.md) | 3, 4 | 4 |
| 7 | [specs and changelog](phase-07-specs-and-changelog.md) | 2 (facts from 3-6) | 4 |
| 8 | [whole-feature proof and land](phase-08-proof-and-land.md) | 5, 6, 7 | 5 |

Waves run their phases in parallel; file ownership is disjoint. Each phase works in its own worktree, merges into the
plan branch after its tests pass; merge `main` into the plan branch at every wave edge. Land on main once, in phase 8
(earlier only if main needs a piece). Code comments and test names carry no plan or phase ids.

## Acceptance criteria
- [core] A1 A ref is deleted only when a pushed snapshot covers all of it, also with a hole or a deferred event in it.
- [core] A2 Three machines, concurrent sync and delete in random order: same state everywhere, no effect lost.
- [core] A3 A machine new after deletions reaches the same state as one that saw every event.
- [core] A4 A machine offline for several periods publishes its unpublished events and all converge.
- [core] A5 A duplicate at or below `dropped` changes nothing.
- [core] A6 Against the real previous release: the shared event ref gains no window event (git and link).
- [core] A7 Roll back (also after a killed window push), let retention run, upgrade: nothing lost.
- [core] A8 P = N and P < N both hold git between N and N+P days.
- [core] A9 Forever ledgers behave as before (existing tests unchanged and green).
- [debt-ok] A10 Over 10 periods reachable size stays flat; `git gc --prune=now` in a throwaway repo drops old objects.
- [debt-ok] A11 Status shows each window ledger's live refs and what waits to be published.

## Dependency: the allocator
`allocator-ledger-and-board/plan` lands only after this. Its changes, in its own branch:
- `packages/supervision/contracts/event-streams.v1.json`, ledger `project:allocation`: `durable` `git` to
  `git-window`, `keep` `forever` to a number of days, optional `period`. It must never land as `git, forever`.
- `packages/supervision/contracts/allocation-ledger.v1.json` (fold description): drop "ids of ended entries, waits
  and holds" from "Kept when history is pruned"; add the horizon rule: keep a highest step (merged by max), forget
  ended ids older than it by the window, ignore an event below that horizon for an unknown id.
- `packages/supervision/rust/src/{ledger,ledger_rule,kept}.rs`: that rule in the fold and `MergeRule` (`compact`
  exists but no store fold calls it); prove same state in any order. Whether the fold satisfies `MergeRule` today is
  unproven and is that branch's check.

## Reverse path
Nothing declares a window ledger when this lands, so no `refs/fgos/window/*` exists and no record changes: revert the
merge commit. After a window ledger exists: an older release neither pushes nor prunes it (correction 1); upgrading
publishes what waited. To retire the class, stop the component and delete its refs on origin.

## Open risks
- Phase 1 may show an older release blocked by a window chain or harmed over link: stop, re-plan phases 2 and 4.
- Snapshot size equals state size and counts against walk and journal limits; no real allocator data exists.
- A forked clone's other version of a number below the window is no longer noticed (accepted by the design).
- `git push --mirror` can bring deleted refs back: harmless to state, space returns.
- Existing, not changed here: a `store.ledgers` override with days prunes in a program lacking the fold rules.
