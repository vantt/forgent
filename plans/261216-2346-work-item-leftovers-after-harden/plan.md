---
contract: plan-v1
title: "Work-item leftovers after HARDEN next round: query speed, the main-traffic measure, one store note"
status: draft
priority: P1
blockedBy:
  - 261124-1026-harden-next-round
base: f751cc10c4c2b4e3a3445cf6bbca1ae2d087c7d8
footprint:
  - plans/261216-2346-work-item-leftovers-after-harden/**
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/tests/backlog_door.rs
  - packages/work-item/rust/src/**
  - packages/work-item/rust/tests/**
  - packages/event-store/rust/src/**
  - packages/event-store/rust/tests/**
  - packages/git/rust/src/driver.rs
  - packages/git/rust/src/driver/**
  - packages/git/rust/tests/**
  - packages/git/contracts/mutation-census.v1.json
  - packages/process/rust/src/containment/linux.rs
  - packages/process/rust/tests/containment_bwrap.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - docs/platform/work-state/spec.md
  - changelog.d/261216-2346-backlog-query-read-path.md
keepOpen:
  - p-razedv4um5
  - p-pdh4ucw27i
source:
  - p-3ulx4375vx
  - p-razedv4um5
  - p-pdh4ucw27i
  - p-ldv3buicjb
  - p-5ofiiuacok
  - p-wqd7c2tfii
  - plans/261216-2346-work-item-leftovers-after-harden/reports/planner-261216-2358-leftover-reconciliation.md
created: 2026-12-16
---

# Work-item leftovers after HARDEN next round

`base` is the tip of `plan/hnr-lp2` (HNR land point 2, which contains land point 1 and `origin/main` `e69ffc92a5`),
because three of the five rows are settled only by commits that are still on that branch. The final base is `main`
after land point 2 lands; the lead claims with `--claim-base` at that main commit, and this plan is `blockedBy` the
HNR plan for that reason only.

Reconciliation of every row, with the commits and land points: `reports/planner-261216-2358-leftover-reconciliation.md`.
In short:

- **p-5ofiiuacok** (Work verb use cases to Rust): nothing left. HNR deleted `take`/`return` (`6943966d04`, 5d),
  `add`/`submit` (`471aa547aa`, 5g) and `cleanup` (`0cc9002e66`, 5h), all in LP1, and `bin/fgos.mjs` (`84d165f7ae`,
  5p, LP2). Close.
- **p-wqd7c2tfii** (six gate-door adapter imports): nothing left. Four importers went in LP1 (`471aa547aa`,
  `ff458fddbb`, `8841d6acb0`), `iron-law-gate.mjs` and the adapter in LP2 (`4b667b497c`). Close.
- **p-ldv3buicjb** (Work's unrelated stores): nothing left of the row; every store has a Rust owner or was retired by
  owner decision (table in the report). One registry note is stale; phase 3 fixes it. Close.
- **p-pdh4ucw27i** (main traffic): real, date-bound. Phase 2.
- **p-razedv4um5** (query speed): real, untouched by HNR. Phase 1.

## Outcome

- `fgos backlog query <ready|order|what-if|stale-blocked> --json` does less work per run: no Git child, sandbox probe
  or event read that its answer does not need, with the measured breakdown before and after in this plan's reports,
  and the median of 10 warm runs per verb is at most 100 ms on the activated release, or the owner has chosen the next
  direction from the measured breakdown.
- The main-traffic week after the work-item door (2026-12-14 to 2026-12-21) is measured, with HNR and land-redesign
  commits separated, and the plans-only share is on record against the 10% target.
- The `porting-events` hot-mutex row of the lock registry says what is true: no writer since the distill move, kept so
  an older release's record is still judged and cleaned.
- Each of the five rows has its backlog action (close or rewrite) written in the closing report for the secretary.

## Acceptance criteria

1. [core] The query read path does no avoidable work: `reports/query-breakdown.md` holds, for one `fgos backlog query
   ready --json` run before and after phase 1, the list of child processes (`strace -f -e trace=execve`) and the time
   per stage (process start, sandbox probe, each Git child, event read, fold, query, output); every Git child, probe or
   event read left after phase 1 is named with the reason the answer needs it.
2. [core] Phase 1's behaviour is unchanged: `cargo test -p fgos --test backlog_door`, `cargo test -p fgos-work-item`
   and the tests of every other crate phase 1 touched pass, and `node scripts/test-affected.mjs run --base <branch
   point>` is green against the branch point.
3. [core][live-proof: fg-server2] On the activated release that carries phase 1, the median of 10 warm runs of each of
   `fgos backlog query ready|order|what-if <id>|stale-blocked --json`, end to end with CLI start, is at most 100 ms,
   measured as in `plans/261125-2137-domain-agnostic-item-component/reports/query-bench.md` with the 1-minute load
   average below 4, written to `reports/query-bench-after.md`.
4. [debt-ok] `reports/main-traffic-week.md` classifies `git log origin/main --first-parent
   --since=2026-12-14T00:00+07:00 --until=2026-12-21T00:00+07:00 --name-only` by path (ds-aj3jnoasai §3 row 19),
   attributes each commit to HNR, land redesign or other, and gives the plans-only share with and without the two
   programs; the share without them is below 10%. The report is `[core]`; only the below-10% result is debt-ok.
5. [core] `grep -n '"porting-events"' -A6 packages/holder-lock/contracts/lock-registry.v1.json` shows a note that
   names no `src/` path and says the row is kept for records an older release left; `cargo test -p fgos-holder-lock`
   and the registry contract test pass.
6. [core] `fgos release check --worktree <integration worktree>` shows no new red against the branch point, and the
   closing report lists the backlog action for each of the six source rows.

## Non-goals

- Porting any deleted Work verb (HNR decision 78: deleted, not ported).
- A view snapshot, an index file or any cache of the folded item view, and any change to how Git children are
  confined (sandbox on or off, read-only exemptions). These are a new mechanism or a trust-boundary change; phase 1
  stops and asks before either (RUL104).
- Retiring the `state` and `porting-events` hot-mutex rows, `hot-lock.v1.json` or `hot_record.rs`: an older release
  can still leave such a record.
- `docs/reading-map.md`'s stale `src/` paths and the frozen Work observation source (`packages/work-state/rust`):
  outside these rows; see Ideas.
- Changing the 10% target or the 100 ms target.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fewer reads, children and probes on the `fgos backlog query` read path (no new module) | work-item | The query door and view stay where they are (`backlog_door.rs`, `packages/work-item/rust/src/query/`); only work inside the existing path is removed |
| a narrower event read for the item view, if the store already offers one | event-store | Reuse of an existing read port; a new read port is out of scope and goes to the decision question |
| a Git probe the config memo already proves is served from it | git | Extends the existing memo (`packages/git/rust/src/driver/config_memo.rs`, `66524523b5`), no second memo |
| the sandbox probe runs at most once per process | process | Only removal of a repeated probe inside one process; a cross-process memo of the probe is a decision question |
| corrected note of the `porting-events` registry row | holder-lock | Data text only |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Query read path: measure, break down, cut in-path work](phase-01-query-read-path.md) | - | apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_door.rs, packages/work-item/rust/src/**, packages/work-item/rust/tests/**, packages/event-store/rust/src/**, packages/event-store/rust/tests/**, packages/git/rust/src/driver.rs, packages/git/rust/src/driver/**, packages/git/rust/tests/**, packages/git/contracts/mutation-census.v1.json, packages/process/rust/src/containment/linux.rs, packages/process/rust/tests/containment_bwrap.rs, docs/platform/work-state/spec.md, changelog.d/261216-2346-backlog-query-read-path.md, plans/261216-2346-work-item-leftovers-after-harden/reports/query-breakdown.md | 1 | draft |
| 2 | [Main-traffic week, programs separated](phase-02-main-traffic-week.md) | - | plans/261216-2346-work-item-leftovers-after-harden/reports/main-traffic-week.md | 1 | draft |
| 3 | [Integration, registry note and close](phase-03-integration-and-close.md) | 1, 2 | packages/holder-lock/contracts/lock-registry.v1.json, plans/261216-2346-work-item-leftovers-after-harden/reports/integration.md, plans/261216-2346-work-item-leftovers-after-harden/reports/closing-report.md | 2 | draft |

Size: phase 1 is one to two agent sessions, phase 2 half a session (not before 2026-12-21), phase 3 half a session.
About two to three sessions in all.

**Waits.** Phase 2 starts on or after 2026-12-21 00:00 (Asia/Saigon); the lead holds it until then and never runs it
early. Phase 1 starts once land point 2 is on main and its release is activated (it measures that release first).
Criterion 3 is measured by fg-server2 after the land and never holds the plan.

**Checks.** `node scripts/plan-contract-check.mjs --plan plans/261216-2346-work-item-leftovers-after-harden` was not
run: in this worktree the script insists on building the addon and host (`git-addon: building the addon and host`),
which the planner's brief forbids (disk). The planner read the plan against `core/skills/_shared/plan-contract.md`
instead: required frontmatter keys present, body sections in order, every criterion marked, Unattended run with its
four subsections, phases 1 and 2 share no path and phase 3 is in a later wave than both. With the installed host
(2026-12-17): `fgos resource-check --plan` answered `accept (3 units, 0 findings)`, waves 1: {1, 2}, 2: {3};
`fgos resource-check --portfolio --plan` answered `accept (278 units, 0 findings)`. The lead runs the script check
once a staged host serves the claimed worktree, before `ready`.

**Collisions with open plans (advice, met at land).**

- `261215-1220-land-trunk-transaction-only` (draft) phase 6 writes `apps/fgos/src/wiring/backlog_host.rs`,
  `backlog_door.rs`, `apps/fgos/tests/backlog_door.rs` and `docs/platform/work-state/spec.md` (the checkpoint verb
  moves out of land). Phase 1 here touches the read path (`Door::view`, `StoreItemLog::read_since`), not the
  checkpoint code; whichever lands second rebases its own lines.
- `261205-1429-workflow-chaining-by-declared-artifacts` (re-planned on `plan/workflow-chaining-replan`, `29b1b59a19`)
  writes `packages/work-item/rust/src/render/item.rs`, `packages/work-item/rust/tests/**` and
  `docs/platform/work-state/spec.md`. Phase 1 does not touch the render; the test directory and the spec are shared
  files met at land.
- `261215-1236-coding-pack-and-authority` moves component-authority into a pack; no path in common (this plan writes
  no `packages/component-authority/**`).
- `261205-2218-work-pull-one-order-for-preparation-and-admission` (set C, ready): no path in common at the tip
  (its `src/state/*` paths no longer exist).

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| claim the plan on main after land point 2 | fgos backlog claim plan:261216-2346-work-item-leftovers-after-harden --holder <lead role> --claim-base <main sha> | lead |
| reality check of phase 1's branch before merge into the plan branch | fgos release check --worktree <phase-1 worktree> | lead |
| closing gate on the integrated tree | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land --worktree <plan-branch worktree> | lead |
| live measure of criterion 3 on the activated release | fgos backlog query ready --json | fg-server2 |

### Cleanup
Standing rule.

### Beyond the rule
None. No new component, verb, contract, grant or trust boundary. Phase 1's possible next steps that would be beyond
the rule (a view cache, a confinement change for read-only Git children, a cross-process probe memo) are not
pre-approved: if the in-path cuts leave a median over 100 ms, phase 1 stops, records the breakdown, and the lead asks
the owner then, through the run-time ask rule, with the measured numbers as the options' costs.

### Split
Smallest parallel pieces: the code phase and the measurement phase share nothing and run in one wave; phase 3 joins
them. One step, no staged releases: phase 1 is a read-path change inside one crate set whose reverse path is
`git revert` of its commit, and it writes no state outside its worktree.

## Owner questions

None now. The query direction the row reserved for a council is needed only if the in-path cuts of phase 1 fail; the
lead asks then, with numbers (Beyond the rule, above). The traffic target may also need an owner decision if phase 2
misses it (the preliminary count in the report is 26% without the two programs); that question is asked from the
measured report, not before.

## Risks and rollback

| Risk | Effect | Answer |
|---|---|---|
| The load on the measuring machine hides the gain (a 5-minute load average of 63 was seen on 2026-12-16) | false fail or false pass | Measure only with the 1-minute load average below 4, as the earlier bench; record the load with the timings |
| A cut drops a read the answer needs (a claim filter, a pending file) | wrong `ready` list | `apps/fgos/tests/backlog_door.rs` owns the query answers; the breakdown names why each remaining read is needed |
| A cut in the shared Git driver or process containment changes another verb | regressions elsewhere | Affected tests through `node scripts/test-affected.mjs`; cuts are limited to removing repeats, never changing what is proved |
| Land point 2 does not land, or lands changed | base moves | Phase 1 re-reads the read path on main before it starts; phase 2 and 3 do not depend on LP2 code |

Rollback: each phase is one commit on the plan branch; `git revert` of that commit undoes it. Phase 2 writes only a
report. Nothing writes outside the worktree before land.

## Ideas (not planned; the owner chooses)

1. **Retire the frozen Work observation source.** `packages/work-state/rust` (`WorkSource`) still feeds the metrics
   and observation sources (`apps/fgos/src/wiring/metrics_sources.rs`) from the frozen Work event stream. Benefit: one
   less crate under the `work-item` row, which would then own only the record. Cost: metrics lose the pre-HNR Work
   history. Evidence: `packages/work-state/rust/src/work_source.rs`; the 5m commit `c59e306753` already made it answer
   empty for the retired `state.json` channels.
2. **Refresh `docs/reading-map.md`.** It names 31 `src/` or `bin/` paths HNR deleted (for example line 207). It is
   HNR program-close residue (phase 5r) rather than a work-item leftover; if 5r does not take it, a docs row should.
