---
contract: plan-v1
title: "A plan that closes brings its source backlog rows to done, or the land says which row it could not close"
status: done
priority: P1
blockedBy: []
footprint:
  - plans/261215-2006-plan-close-brings-source-rows-to-done/**
  - packages/work-item/contracts/work-item-vocabulary.v2.json
  - packages/work-item/contracts/work-item-refusals.v1.json
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/work-item/rust/src/model/vocabulary.rs
  - packages/work-item/rust/src/model/transition.rs
  - packages/work-item/rust/src/render/index.rs
  - packages/work-item/rust/tests/model/transitions.rs
  - packages/work-item/rust/tests/render/index.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/session_write_publish.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/work-state/spec.md
  - docs/platform/supervision/spec.md
  - core/skills/_shared/plan-contract.md
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - changelog.d/261215-2006-plan-close-brings-source-rows-to-done.md
  - plans/261124-1853-confinement-to-rust/plan.md
  - plans/261125-2137-domain-agnostic-item-component/plan.md
  - plans/261202-0538-tier-0-process-and-shared-leaves-one-door/plan.md
  - plans/261202-1059-tier-1-identity-config-holder-lock-one-door/plan.md
  - plans/261203-0800-tier-2-git-terminal-rotation-one-door/plan.md
  - plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox/plan.md
  - plans/261203-1922-tiers-0-3-late-rows/plan.md
  - plans/261205-1653-stabilize-speed-resources-and-flaky-tests/plan.md
  - plans/261208-1033-full-gate-green-under-load/plan.md
  - plans/261208-1813-no-waiting-on-people/plan.md
  - plans/261213-0816-stop-self-congestion/plan.md
  - plans/261215-1038-land-ignored-collision-bounded/plan.md
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-manifest.json
lead: head:lead-forgent-261215-2006-plan-c-c405b
host: fg-server2-jdp2bv
base: 8afcb2feacfd246d649b9fd114178f6ec1f541c7
source:
  - p-5lz7q2w5ub
created: 2026-12-15
---

# A plan that closes brings its source rows to done

Backlog row: p-5lz7q2w5ub. The withdrawn fast-lane plan `261215-1953-fast-p-5lz7q2w5ub` wrote no code; its report
`reports/lead-261215-1959-fast-lane-escalated.md` supplied the finding, checked again below against the code at `base`.

## Facts checked on 2026-12-15

| # | Fact | Where |
|---|---|---|
| F1 | The status table has no edge from `backlog` or `todo` to `done`; only `delivered` reaches it. `fgos backlog set <row> --status done` therefore refuses with `condition=null`. | `packages/work-item/contracts/work-item-vocabulary.v2.json`; `done_is_reached_only_from_delivered` in `packages/work-item/rust/tests/model/transitions.rs` |
| F2 | A land finds plans turning `done` by reading `status` from `plan.md` before the checkpoint runs, and only for plans inside its own paths. | `close_cited_items_in`, `packages/supervision/rust/src/land.rs:4817` |
| F3 | The checkpoint then renders every plan fact changed in the store into `plan.md`, for every plan, in the same commit. The lead sets `done` in the store, so the file turns `done` only after the look in F2. No row is judged, and later lands see a plan that was already `done`. | `checkpoint_load_with_edit`, `apps/fgos/src/wiring/session_write_publish.rs` |
| F4 | The land that renders `done` may belong to another plan (plan `261215-1738-fast-p-ul4fzg7m7f` was rendered by 660b87777d). | the fast-lane report |
| F5 | If the deferred close fails after the publish, the land still records the row's file as its last render, so the next land sees no difference and the row stays open in the store. | `checkpoint_settle`, same file |
| F6 | Another clone whose store has not synced sees `done` in the row's file and `backlog` in its store. Its reverse load checks that change against the table and would refuse the land. | `classify` in `packages/work-item/rust/src/render/diff.rs`; its `ctx` built at `session_write_publish.rs:1422` |
| F7 | The wiring test seeds a `delivered` row and edits `plan.md` by hand, so it passes over F1 and F2. | `plan_turned_done_closes_cited_items_through_real_checkpoint_close_items_and_settle`, `apps/fgos/tests/session_write_publish.rs:3027` |

The fault itself was read, not reproduced. Phase 2 starts by reproducing it in a test.

**Prior art.** The close at land came with ede8129656 (file-based) and 5a5627a847 (store checkpoint). The table came with
deac0c4bff and 5e36ca0b44. No earlier edge from `backlog` to `done` was removed: the file-based close never consulted a
table, and the store-based one inherited a table written for items that walk the stages. Reused: `citing_of` (the reader of
plan files), `CitingPlan`, `keepOpen`, the dry-run overlay, `checkpoint_warning`. Missing: evidence that a plan closed the row.

**Impact analysis.** `fgos dispatch decide --for impact-analysis` answers present, but this session had no GitNexus tool, so
the callers were traced with `rg`. The lead confirms the blast radius before phase 2.

## The design

**One piece of evidence.** A row may go from `backlog` or `todo` to `done` when a plan whose status is `done` cites it
under `source` and does not list it under `keepOpen`. The table states this as a fifth condition, `plan-closed`. Four
callers use the same evidence: the land's close, its replay after the publish, the reverse load (F6) and
`fgos backlog set`. The status event's reason names the plan.

**The land judges the status it will commit.** A plan is turning `done` when its file inside the land's paths says so (as
today), or when the store says `done` and the file does not, whichever plan it is.

**A land is never stopped by another plan's row.** When a row cannot close (for example it is `blocked`):

| Whose plan | What happens |
|---|---|
| The land's own (it commits a file under `plans/<dir>/`) | The land is refused and names the row and the plan. |
| Another plan | That plan's `done` is not rendered in this land. The land goes on, and its warning names the plan and the row. |

In neither case does a plan read `done` on main over a row nobody judged.

### Alternatives rejected

| Alternative | Why not |
|---|---|
| A plain edge with no condition | Any head could mark a row `done` with nothing delivered. |
| Walk the row through `awaiting-approval` and `delivered` | It records an approval nobody gave. |
| Close the rows when `fgos backlog set plan:<dir> --status done` runs | The store would say `done` before the work and the plan's `keepOpen` are on main. |
| On every land, close every open row under any `done` plan | Rows left open on purpose would close with no one looking. |
| A new repair verb or a `--closed-by` flag | `set` can read the evidence itself, so no new argument is needed. |

## Outcome

When a plan becomes `done` on main, each row it answers becomes `done` in the store and moves to the archive, with the plan
named as the reason. If a row cannot close, someone is told which one. A row already left open under a finished plan can be
closed with `fgos backlog set`, and the 20 rows found open are each either closed or listed as open on purpose.

## Acceptance criteria

1. [core] A plan set `done` only in the store, with one row at `backlog` and one at `todo`, lands: both rows read `done` in
   the store and the landed tree, both are in the archive, and their reason names the plan. The test fails on `base`.
   `cargo test -p fgos --test session_write_publish`.
2. [core] The same holds when the land that renders `done` belongs to another plan, and for a branch land. Same command.
3. [core] A row that cannot close refuses its own plan's land and names the row and the plan. In another plan's land it
   holds that plan's `done` back, the land succeeds, and the warning names both. `cargo test -p fgos-supervision --test land`
   and the command of criterion 1.
4. [core] A row under `keepOpen` is untouched in every case above. Same commands.
5. [core] `fgos backlog set <row> --status done` succeeds for a `backlog` or `todo` row a `done` plan closes, and
   otherwise refuses `transition-not-allowed` with `condition: plan-closed`. `cargo test -p fgos --test backlog_door`.
6. [core] A close that fails after the publish is recovered by the next portfolio land, and a clone whose store is behind
   is not refused by a row that a `done` plan closed. `cargo test -p fgos --test session_write_publish`.
7. [core] `reports/rows-under-done-plans.md` gives each of the 20 rows a verdict with evidence, and every row judged open on
   purpose is under `keepOpen` in each `done` plan that cites it. `node scripts/plan-contract-check.mjs --all`.
8. [core] No new red against the branch point: `fgos release check --worktree <path>`.
9. [core][live-proof: supervisor] On the activated release, p-35tyozig4z, p-ul4fzg7m7f, p-5lz7q2w5ub and every row judged
   finished read `done`. `fgos backlog show <id>`.

## Non-goals

- The second bullet of p-onhoywwudh, and refusing a hand edit of an unrelated row in general. That row stays open.
- Rows cited by a plan that is still running: the first plan to finish closes a shared row unless it lists it under
  `keepOpen`, as today.
- Edges to `done` from `blocked`, `paused`, `awaiting-human` or `awaiting-approval`. Those states wait on someone, so the
  close refuses or holds.
- The `delivered` to `done` edge and its condition.
- Doing the work of a row judged open.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The condition `plan-closed` and its two edges | work-item | extends `work-item/work-item-vocabulary.v2`; no new contract file |
| The rule "this plan closes this row" over status, `source` and `keepOpen` | work-item | beside `CitingPlan`; survivor: work-item; retired: none |
| `fgos backlog set` reads the evidence from the plan files | work-item/backlog-door.v1 | the reader moves from `session_write_publish.rs` to `portfolio.rs`; one copy |
| The land asks which plans the store turns `done`, and holds another plan's render | supervision | extends `CheckpointPort`; no second close path |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A row can go to done when a done plan closes it](phase-01-plan-closed-condition.md) | - | packages/work-item/contracts/work-item-vocabulary.v2.json, packages/work-item/contracts/work-item-refusals.v1.json, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/rust/src/model/vocabulary.rs, packages/work-item/rust/src/model/transition.rs, packages/work-item/rust/src/render/index.rs, packages/work-item/rust/tests/model/transitions.rs, packages/work-item/rust/tests/render/index.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/backlog_door.rs, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json` | 1 | done |
| 2 | [The land closes the rows of every plan it turns done](phase-02-land-judges-committed-status.md) | 1 | apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs | 2 | done |
| 3 | [Judge the 20 rows left open under done plans](phase-03-judge-open-rows.md) | - | plans/261215-2006-plan-close-brings-source-rows-to-done/reports/rows-under-done-plans.md, plans/261124-1853-confinement-to-rust/plan.md, plans/261125-2137-domain-agnostic-item-component/plan.md, plans/261202-0538-tier-0-process-and-shared-leaves-one-door/plan.md, plans/261202-1059-tier-1-identity-config-holder-lock-one-door/plan.md, plans/261203-0800-tier-2-git-terminal-rotation-one-door/plan.md, plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox/plan.md, plans/261203-1922-tiers-0-3-late-rows/plan.md, plans/261205-1653-stabilize-speed-resources-and-flaky-tests/plan.md, plans/261208-1033-full-gate-green-under-load/plan.md, plans/261208-1813-no-waiting-on-people/plan.md, plans/261213-0816-stop-self-congestion/plan.md, plans/261215-1038-land-ignored-collision-bounded/plan.md | 1 | done |
| 4 | [Docs, integration and the closing gate](phase-04-integration-and-close.md) | 1, 2, 3 | docs/platform/work-state/spec.md, docs/platform/supervision/spec.md, core/skills/_shared/plan-contract.md, core/skills/fgos-lead/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, packages/git/contracts/mutation-census.v1.json, changelog.d/261215-2006-plan-close-brings-source-rows-to-done.md | 3 | done |

Phases 1, 2 and 4 are `code:implement`. Phase 3 is reading and judgment, done by the lead or a read-only unit.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| overlap with other active plans, before waves 1 and 2 | fgos resource-check --portfolio --plan plans/261215-2006-plan-close-brings-source-rows-to-done | lead |
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| after the release that carries this plan is activated: close each row judged finished, one call per row in the report | fgos backlog set <row id> --status done | supervisor |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One branch, landed once: phase 2 without phase 1 would make every close of a `backlog` row refuse, and phase 1 alone changes
nothing at a land. The code touches no outside state before it lands, so the reverse path is a revert of one merge.

## Owner questions

None. The row itself asks for a way from `backlog` and `todo` with the plan as the reason. The condition is the narrowest
reading of that, and no locked law, trust boundary or component changes.

## Risks and rollback

| Risk | Guard |
|---|---|
| A row closes although work remains, because another plan's land rendered `done` before `keepOpen` reached main | The plan contract and the lead skill say that `keepOpen` lands before `done` is set (phase 4). A closed row cannot be reopened through the table, so the order matters. |
| One plan's stuck row stops every land | Another plan's `done` is held, never refused (criterion 3). |
| This plan's own close runs on the old release and meets this same fault | p-5lz7q2w5ub is in the live-proof list, closed with `set` after activation. |
| A land gets slower from one more read of the store | Phase 2 reuses the view one land already folds, and adds no fold per plan. |
| Plan `261213-0816-land-and-run-fail-early-visible` also owns `land.rs` and its test | The second to land merges. The overlap is advice, not an ordering. |

Rollback: revert the merge commit. Status events already written stay valid, because the fold does not consult the table;
rows that were closed stay closed.

## Outstanding questions

None
