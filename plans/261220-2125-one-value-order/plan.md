---
contract: plan-v1
title: "One value order: every reader of next work (ready, order, supervisor pull, backlog.md) reads one criteria vector folded incrementally in work-item, with a one-line reason per item; P1-P3 retired"
status: draft
priority: P1
blockedBy: []
base: 18810b0832e1b85ef6a17be23528ec1d886b0bbd
footprint:
  - plans/261220-2125-one-value-order/**
  - packages/work-item/rust/**
  - packages/work-item/contracts/**
  - packages/supervision/rust/**
  - packages/supervision/contracts/plan-vocabulary.v1.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/src/wiring/**
  - apps/fgos/tests/**
  - domains/coding/rust/src/plan/rules.rs
  - domains/coding/rust/tests/plan_check.rs
  - core/watcher/definitions/plan-priority-changed.query.json
  - core/skills/_shared/plan-contract.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/work-state/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/**
source:
  - plans/discussions/ds-sknrxghtdg-next-work-value-order/DISCUSSION.md
  - p-77sfl6uiyu
created: 2026-12-20
---

# One value order, with a reason for every pick

Written from the settled discussion `ds-sknrxghtdg` (VO-D1 to VO-D15, settled 2026-12-20, round 16). Bound row
`p-77sfl6uiyu`. Every design choice below cites the decision it follows; none is reopened here.

Mode: high-risk (it replaces the order the supervisor admits plans in, and removes a field `backlog add` requires).

Facts checked on main at `18810b0832`:

- Three orders answer "what next" today: `pull_order` in `packages/supervision/rust/src/pull_order.rs` (P0 with its
  dependency closure, flow-blockers, one slot for the oldest goal-less item, active goals by `goalRank` with unblockers
  first by `what_if`, then `created`), `ready` in `packages/work-item/rust/src/query/ready.rs` (`created`, then id) and
  the `plans/backlog.md` render in `packages/work-item/rust/src/render/index.rs` (P0..P3, then `created`).
- `pull_order` calls `what_if` once per goal member, and `what_if` runs `ready` twice over the whole view, so the goal
  step is quadratic; the bench `packages/work-item/rust/benches/query.rs` does not measure it.
- Callers of `pull_order` (GitNexus impact on a fresh index of `67f3f757af`: HIGH, 9 dependents over 3 levels):
  `packages/supervision/rust/src/wake.rs` (`admit_ready` at `EXECUTE`, `report_pull` at `PLAN`) and the workflow seam
  `preparation_pull` in `apps/fgos/src/wiring/supervision.rs` (read by `keeper_workflow_cases`, `project_workflow_records`,
  and through `collect` by `records` in `apps/fgos/src/wiring/workflow.rs`), with its in-file test
  `the_seam_is_fed_each_ready_plan_then_the_preparation_pull_with_each_items_work_type_and_ceiling`.
  Admission takes the plan claim through the work-item claim door (`record.claim(...)` in `wake.rs`, door in
  `apps/fgos/src/wiring/backlog_door.rs`), the same door `fgos backlog claim` uses: one place to record a take.
- `View::fold` (`packages/work-item/rust/src/model/view.rs`) replays the work-item stream on every read; `apply` is the
  one per-event step. Friction lives in `packages/observe` and owner questions in `packages/questions`; `work-item`
  depends on neither and must not (design principle 2).
- Part 1 is on main: plan `261220-1727-goal-chain-themes-and-goals` is `done`; `fgos backlog set <row> --goal <id>`
  exists, so criterion 1 (goal, `goalRank`) has its input. Part 2 (`ds-h3mryszto4`, typed edges) is a soft dependency:
  criteria 4 and 5 run on today's graph.
- The decide component (`p-ufct7fpugf`) is still being shaped (`ds-hdz2aqwonh`, open question `q-3dnydxhnaf`). Only
  phase 07 waits on it (VO-D12, hand-off constraint "C4 sau component decide").
- P1-P3 readers: the `backlog add` contract (`packages/work-item/contracts/backlog-door.v1.json`), the plan rule
  `plan-priority-unknown` (`packages/supervision/rust/src/portfolio.rs`), the fast-lane copy
  (`packages/supervision/rust/src/fast_lane.rs`), the wake kind `plan-priority-changed` (`wake.rs` `CAPACITY_KINDS`,
  `core/watcher/definitions/plan-priority-changed.query.json`, `core/skills/fgos-supervisor/SKILL.md`), the plan
  contract table (`core/skills/_shared/plan-contract.md`) and the coding plan rules
  (`domains/coding/rust/src/plan/rules.rs`). Phase 05 traces the rest with `rg` (command in its file).

Prior art: the weighted formula `priority-formula.mjs` was deleted in `ff458fddbb` (2026-12-16) because its inputs were
sparse and hand-set; this plan keeps the bucket chain of `ds-3in4yb5thk` D4 (`cd0f939f90`) and extends it (VO-D1).
`fgos pick`/`take` were deleted in `6943966d04`; nothing here rebuilds them (VO-D4). Reused: the `pull_order` chain and
its proof file, `top_unblock`, `goals`, `View::apply`, the claim door, the `backlog set` flag wiring set of
`abf4c8e76e`. Missing and added: the criteria facts on an item, the value projection, the lens, the deviation record.

## Outcome

One function in `work-item` orders every open non-goal item. It reads a value vector per item that a projection folds
incrementally from three streams (work-item events, owner questions, friction) through one `apply`; cold start is the
same `apply` over every event. The owner lens (P0 and its dependencies, flow-blockers, one goal-less slot, goals by
rank, the goal-less tail; inside each goal and the tail: mission, tier, Done-when facet and unblocks, waiting, effort
then risk, age, id) is the one order that `backlog query ready`, `backlog query order`, the supervisor's pull and
`plans/backlog.md` read; each only filters it. Every listed item carries a one-line reason with criterion codes. An
agent may query the same vectors with its own filters and criterion order, read only. A take that is not the owner
lens's top item records one line: the advice, the choice and why. P1-P3 are gone from input and plans; P0 stays. The
secretary maps the owner's plain words onto the seven existing levers. Once the decide component exists, mission, tier
and effort/risk are classified through it and written as facts.

## Acceptance criteria

1. [core] `fgos backlog query ready`, `fgos backlog query order`, the supervisor pull and the `plans/backlog.md` render
   give the same relative order on one view; owning test in `packages/work-item/rust/tests/query/value_order.rs`,
   wiring proofs in `apps/fgos/tests/backlog_door.rs` and `packages/supervision/rust/tests/wake.rs` (phases 02, 03, 05;
   VO-D2).
2. [core] For every generated sequence of work-item, question and friction events, the projection folded event by event
   equals the projection folded from zero over the same sequence (property test in
   `packages/work-item/rust/tests/query/value_projection.rs`); unblock counts come from the reverse `dependsOn` index,
   with no `what_if` call per item (phase 02; VO-D7, VO-D15).
3. [core] Each bucket of the owner lens moves an item exactly as the Outcome states, including the goal-less slot taking
   the head of the tail by vector, effort before risk, waiting as open owner questions before unsettled friction (never
   a sum), and the Done-when facet with the most open rows first; a judged criterion under its threshold is switched off
   and the reason line says so. Owning tests in `value_order.rs` (phase 02; VO-D1, VO-D8, VO-D13, VO-D14).
4. [core] Every item of `ready`, `order` and the pull carries at least one reason with a criterion code
   (`p0`, `p0-dependency`, `flow-blocker`, `goal-less-slot`, `goal`, `mission`, `tier`, `done-when`, `unblocks`,
   `waiting`, `effort-risk`, `age`), printed as one line (phases 02, 03; VO-D6).
5. [core] `fgos backlog query order --lens <criteria> --area|--component|--domain|--stage <v>` answers each item with
   its vector and reasons and writes nothing; with no `--lens` it is the owner lens (phase 03; VO-D3).
6. [core] `fgos backlog set <row> --mission|--tier|--effort|--risk <v> --evidence <text>` records each fact with its
   evidence and source, refuses an unknown value by name, and a later set corrects it; `--done-when-facet <label>` is
   refused on a row with no goal (phase 01; VO-D9, VO-D13).
7. [core] With a fake decide adapter in a test, the classification pass writes mission, tier and effort/risk facts
   with source `decide` and evidence for every open row it is given (phase 07; VO-D12).
8. [core][live-proof: secretary] One classification pass over the real open rows through the decide component; the
   share of open rows carrying mission, tier and effort/risk each reaches the threshold below, with the measured numbers
   in the plan's closing report (phase 07).
9. [core] A plan or discussion claim, by admission or by `fgos backlog claim`, whose item is not the owner lens's top
   item under the same stage filter records exactly one deviation (advice, choice, why) on the claim event; a claim of
   the top item records none; `fgos backlog query deviations` lists them (phase 04; VO-D5).
10. [core] `fgos backlog add` refuses P1-P3 and accepts no priority or `P0`; a plan without `priority` passes
    `fgos coding plan check`; the fast lane copies no priority; the kind `plan-priority-changed` is gone; the P column
    of `plans/backlog.md` shows P0 or the tier and the rows sort by the owner lens; `rg` finds no reader of P1-P3 outside
    event history and archived plans; the work-state and supervision specs match the code (phase 05; VO-D10).
11. [core] `core/skills/fgos-secretary/SKILL.md` carries the owner-words-to-lever table of VO-D11 and
    `npm run build:skills` is clean (phase 06).
12. [debt-ok] A report in this plan directory compares the new owner-lens order with today's `pull_order` and `ready`
    on the real backlog and gives the share of rows each criterion reaches (phase 08).

## Non-goals

- Designing the decide component (`p-ufct7fpugf`, discussion `ds-hdz2aqwonh`); phase 07 only uses two kinds on it.
- A door that takes one bare row (`pick` stays deleted); the typed edge graph (`ds-h3mryszto4`); the `ceiling` guard
  (`p-dn7fygs5ae`); a "push up" field or button (VO-D11); an aggregation verb over the query (point 13); a strategic
  theme as an order key (`ds-paus4buons` D6).
- An on-disk cache of the projection: it is a view rebuilt from events (L3); one process folds it once per read.
- Changing what admission holds (`commitment_hold`, `admission_hold`); only the order it admits in changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Item facts mission, tier, effort, risk (with evidence and source) and Done-when facet; their `backlog set` flags and refusals | work-item | extends the item model and `backlog set`; no new verb (L10) |
| Value projection: vector per open item, one `apply` over work-item events and value signals, reverse `dependsOn` index | work-item | new module under packages/work-item/rust/src/query/; overlaps ready order: survivor: work-item query; retired: the `created` sort of packages/work-item/rust/src/query/ready.rs |
| Owner lens and agent lens over the vectors, reasons with criterion codes | work-item | overlaps supervision pull order: survivor: work-item; retired: the body of packages/supervision/rust/src/pull_order.rs |
| Signals from owner questions and friction, resolved to item ids | work-item | the signal type lives in work-item; the host adapter in apps/fgos/src/wiring reads packages/questions and packages/observe and passes data, so work-item knows neither |
| Lens flags on `backlog query order` and the `deviations` query | work-item | extends `backlog query`; no new verb |
| Deviation record on the claim event | work-item | the claim door is the one take door (admission calls it) |
| P1-P3 retirement in plans and the fast lane, wake kind removed | supervision | survivor: P0 on items; retired: plan `priority` rule, `plan-priority-changed` |
| Plan rule without required priority | coding-domain | domains/coding/rust/src/plan/rules.rs |
| Owner-words-to-lever table in the secretary skill | session-host | skill prose; generated copies rebuilt |
| Classification of a row through the decide component (phase 07) | work-item | host adapter calls the decide component's port and writes facts through `backlog set`; no new component here |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 01 | [Item facts and their set flags](phase-01-item-facts.md) | - | packages/work-item/rust/src/model/**, packages/work-item/rust/tests/model/**, packages/work-item/contracts/**, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_door.rs, docs/platform/work-state/spec.md, changelog.d/261220-2126-value-facts-on-rows.md | draft |
| 02 | [Value projection and the owner lens in work-item](phase-02-value-projection-and-lens.md) | 01 | packages/work-item/rust/src/query/**, packages/work-item/rust/tests/query/**, packages/work-item/rust/benches/query.rs, packages/work-item/rust/src/lib.rs | draft |
| 03 | [Every reader on the one order](phase-03-readers-on-one-order.md) | 02 | packages/supervision/rust/src/pull_order.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/pull_order.rs, packages/supervision/rust/tests/wake.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/value_signals.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/tests/backlog_door.rs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, packages/work-item/contracts/backlog-door.v1.json, docs/platform/supervision/spec.md, docs/platform/work-state/spec.md, changelog.d/261220-2127-one-value-order.md | draft |
| 04 | [Record a take that differs from the advice](phase-04-deviation-record.md) | 03 | packages/work-item/rust/src/model/**, packages/work-item/rust/src/query/**, packages/work-item/rust/tests/**, packages/work-item/contracts/**, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_door.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, docs/platform/work-state/spec.md | draft |
| 05 | [Retire P1-P3; render backlog.md by the owner lens](phase-05-retire-p1-p3.md) | 04 | packages/work-item/rust/**, packages/work-item/contracts/**, packages/supervision/rust/**, packages/supervision/contracts/plan-vocabulary.v1.json, apps/fgos/src/wiring/**, apps/fgos/tests/**, domains/coding/rust/src/plan/rules.rs, domains/coding/rust/tests/plan_check.rs, core/watcher/definitions/plan-priority-changed.query.json, core/skills/_shared/plan-contract.md, core/skills/fgos-supervisor/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, docs/platform/work-state/spec.md, docs/platform/supervision/spec.md, changelog.d/261220-2128-retire-p1-p3.md | draft |
| 06 | [Secretary maps owner words onto levers](phase-06-secretary-levers.md) | - | core/skills/fgos-secretary/SKILL.md, .agents/skills/**, plugins/fgOS/skills/** | draft |
| 07 | [Classify rows through the decide component](phase-07-classify-through-decide.md) | 01, 08 | apps/fgos/src/wiring/value_classify.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/tests/value_classify.rs, docs/platform/work-state/spec.md, plans/261220-2125-one-value-order/reports/classification-pass.md | draft |
| 08 | [Integration: combined gate and the order report](phase-08-integration.md) | 01, 02, 03, 04, 05, 06 | plans/261220-2125-one-value-order/reports/integration.md, plans/261220-2125-one-value-order/reports/order-comparison.md | draft |

Waves come from `fgos resource-check --plan`: 01 and 06 start at once; 02, 03, 04 and 05 are serial because each
reads the layer before it and they share the work-item crate and the backlog door; 08 closes the first land point;
07 runs after it. Capabilities: 01-05 and 07 `code:implement`; 06 `docs:write`; 08 `code:test`.

Two land points: the end of 08 (everything but the decide kinds), and the end of 07 (its own closing gate), because
07 waits on a component that does not exist yet and nothing else does (hand-off constraint "Các hạng mục khác không chờ
`decide`"). Phase 07 is parked until `p-ufct7fpugf` lands its component; the lead lifts it.

Decided by the planner (discussion point 26, recorded here):

- (a) The goal-less slot takes the head of the goal-less tail by vector, not the oldest goal-less item, to agree with
  VO-D8's tail order, as point 26 delegated.
- (b) Criterion 6 orders by effort first (smaller first), then risk (higher risk later); risk only brakes.
- (c) Threshold: a judged criterion (mission, tier, effort/risk, Done-when facet) is on when at least 80% of the items
  it would order carry the fact. Measured 2026-12-20: 0 of 210 open rows carry any of them. Why 80%: the retired
  formula failed with inputs absent on 98.8% of rows; at 80% an absent fact ties at most one item in five. Derived
  criteria (goal, unblocks, waiting, age) are never gated: their absence is a true zero.

Pinned assumptions (not material; the discussion is silent, the value follows its words): mission is `project` (#1),
`workflow` (#2) or `self` (#3), with #1 and #2 equal and before #3 (criterion 2 "phục vụ project khác (#1/#2) hay chỉ
fgOS tự-host (#3)"); tier is `ship-faster`, `release-humans`, `dod`, `polish` in `product-priority-order`'s order;
effort is `S`, `M`, `L`; risk is `low`, `medium`, `high`; the Done-when facet is a free label the secretary writes,
compared as text inside one goal.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate at the first land point (after 08) | fgos release check --worktree <plan-branch worktree> | lead |
| first land of the plan branch | fgos land --branch one-value-order/plan | lead |
| lift phase 07 once `p-ufct7fpugf`'s component is on main | fgos backlog set plan:261220-2125-one-value-order#phase-07 --status ready | lead |
| closing gate at the second land point (after 07) | fgos release check --worktree <plan-branch worktree> | lead |
| second land of the plan branch | fgos land --branch one-value-order/plan | lead |
| classification pass on the real rows, on a release carrying 07 (criterion 8) | fgos backlog set <row> --mission <v> --tier <v> --effort <v> --risk <v> --evidence <text>, as written by the pass | secretary |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Serial in the work-item crate by layer (facts, projection, readers, take record, retirement), because each reads the
one before and they share the crate and the backlog door; the secretary skill runs beside it. One big step per land
point, no compatibility shims: the old `pull_order` body, the `created` sort of `ready` and the P1-P3 readers go in the
same land as their replacement (L10), and the land commit is the reverse path.

## Owner questions

None. Every choice is settled by VO-D1 to VO-D15 or delegated by point 26; nothing here widens a trust boundary, adds a
component or touches a locked law.

## Validation

Verdict: **READY WITH CONSTRAINTS** (validating pass 2026-12-20, same session as planning, on main `3ca6782a03`).

Gate `validateApprove` on `work:p-77sfl6uiyu`: the door answered `ask` (`size-not-covered`); the owner granted it from a
terminal on 2026-12-20 after the impact re-run (`fgos gate require` answers `granted`). One honest piece: no split
children are opened.

Reality gate:

| Dimension | Result | Evidence |
|---|---|---|
| Mode fit | PASS | high-risk: replaces the admission order (`wake.rs` calls `pull_order` at `EXECUTE` and `PLAN`) and a required add field |
| Repo fit | PASS after fixes | verify commands corrected to the real targets: `fgos-work-item` and `fgos-supervision` have one aggregate target `tests/all.rs`; `backlog_door_schema` and `portfolio_check` are modules of `apps/fgos/tests/all.rs`; the coding crate is `fgos-coding` |
| Assumptions | PASS after fixes | `what_if` stays (read by `fgos backlog query what-if`, `backlog_door.rs`); `Created.priority` is a `String`, kept as one so a rollback parses new events |
| Smaller path | PASS | one function moved down, not a new one; facts on the existing item; no new verb or component |
| Proof surface | PASS | owning proofs named per criterion; no `proptest` in the workspace, so the property test is a seeded loop with no new dependency |
| Impact analysis | PASS (HIGH risk named) | The repo index (`e9340ee`, 2026-12-10) could not be rebuilt in place (`.gitnexus` and `~/.gitnexus` are read-only in the planner cage); a fresh index of `67f3f757af`'s `packages`, `apps`, `domains` was built in a scratch copy. `impact pull_order` (file `pull_order.rs`): **HIGH**, 9 dependents, including the workflow seam `preparation_pull` the first draft missed (now in Facts and phase 03 step 2). `ready`: LOW (`what_if`, bench). `what_if`: LOW (bench; the `what-if` query is found by `rg`, not the index). `top_unblock`: LOW. `render_index`, `Created`: no edges resolved; `rg` finds the callers (phase 05 Inputs). The implementing units of phases 03 and 05 run `impact` again on their own diff |
| Authority map | PASS | `locate` puts the projection on `work-item` first; the deviation row maps to `work-item` because both takes go through the one claim door (`apps/fgos/src/wiring/supervision.rs` `fn claim` calls the door's `claim`) |
| Unattended run | PASS with constraint | `land`, `backlog set` allowed for lead and secretary by `fgos can-i`; `release check` is granted to `lead` in `packages/session-host/contracts/head-permissions.v1.json` (row added by `316509a052`), but a local `FGOS_HEAD_PERSONA=lead fgos can-i release check` answers `deny` (friction recorded). Constraint: the lead asks `fgos can-i` from inside its own head before the closing gate; on `deny` it raises `coordination-help` with the argv, it does not substitute another gate |

Feasibility matrix (risks marked medium or higher):

| Assumption | Risk | Proof required | Evidence found | Result |
|---|---|---|---|---|
| Admission and `backlog claim` share one claim door (phase 04 records once) | high | the admission port's claim implementation | `apps/fgos/src/wiring/supervision.rs` `fn claim` builds a `DoorCall { sub: "claim" }` to the backlog door | PASS |
| Host can read questions and friction to feed signals without work-item depending on them | medium | crate deps of `apps/fgos` | `apps/fgos/Cargo.toml` depends on `fgos-questions`, `fgos-observe`, `fgos-work-item`, `fgos-supervision` | PASS |
| `backlog.md` can follow the same order as the pull | medium | callers of `render_index` | callers are `backlog_checkpoint.rs` and `portfolio.rs`, both in `apps/fgos/src/wiring` (phase 05 footprint); phase 05 now passes the lens order in | PASS after fix |
| Retiring P1-P3 stays reversible | medium | event field type | `Created.priority: String` (`model/event.rs`), `FactsSet.priority: Option<String>`; phase 05 keeps the type | PASS after fix |
| The old quadratic step can go | medium | callers of `what_if` | only `pull_order` and `backlog query what-if`; the query keeps it | PASS |

Defects found and fixed in this pass: four phases named test targets that do not exist; phase 03 told the implementer to
delete `what_if` while a verb reads it; phase 05's rollback relied on a parse it did not prove; phase 05 left the render
without the facts criterion 1 needs. Each is recorded as a plan defect.

## Outstanding questions

None

## Risks and rollback

- The admission order changes on the live supervisor. Proof point at validating: the moved `pull_order` cases (P0 and
  its closure, flow-blockers, goal order, ceiling filter, `order_fights_graph`, `p0_over_flow_blockers`) keep every
  assertion in `value_order.rs`; with no goal and no judged fact (today's backlog), the owner lens differs from today's
  pull only in the tail order and the goal-less slot, which the phase 08 report shows on the real backlog.
- Removing P1-P3 breaks any reader still parsing `priority: P1..P3`. Proof point: the `rg` list in phase 05, and the
  plan check and portfolio tests over every existing plan, since old plans keep their `priority` line and the rule only
  stops requiring it.
- A projection that disagrees with its cold rebuild would order differently per process. Proof point: the property test
  of criterion 2 over generated sequences, including retracted links and a question closed after it opened.
- Event history keeps old P1-P3 and is never rewritten; a new event field defaults when absent, so old events fold.
- Rollback: each land point is one merge commit of the plan branch; revert it. Facts written by phase 07's live pass
  are store events; they are corrected with `fgos backlog set` and stay inert if the reader is reverted.
