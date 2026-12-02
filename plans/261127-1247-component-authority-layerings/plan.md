---
contract: plan-v1
title: "Component authority declares four layerings as data, with fixed rule kinds in code"
description: "Step A of CAS-D5 against CAS-D1..D26: the model declares hexagon, stack, orchestration-ring and domain-scope with their definitions; values sit on component rows; the checks run per fixed rule kind read from the model, measured before they block; ownerless and retired rows are cleaned; decision kinds give way to component rows; architecture-map renders the layerings and every row has a summary; no hardcoded layer or tier list remains."
status: running
priority: P1
blockedBy: []
base: 9a85e2ab0d858d455b328654c7451eef56863149
source:
  - plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md
  - p-adv35azsca
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
created: 2026-11-27
footprint:
  - plans/261127-1247-component-authority-layerings/**
  - docs/platform/component-authority/spec.md
  - packages/component-authority/model/**
  - packages/component-authority/contracts/model.v1.json
  - packages/component-authority/rust/src/**
  - packages/component-authority/rust/tests/**
  - apps/fgos/tests/authority.rs
  - test/architecture.test.mjs
  - test/report/decision-index.test.mjs
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/README.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/workflow/spec.md
  - changelog.d/261127-1247-component-authority-layerings.md
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - core/skills/_shared/plan-contract.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/tests/backlog_add.rs
  - apps/fgos/tests/portfolio_check.rs
  - packages/portfolio/contracts/backlog-item.schema.v1.json
  - plans/backlog/*.md
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
lead: head:lead-forgent-261127-1247-compon-477ba
host: fg-server2-jdp2bv
---

# Component authority declares four layerings

Park lifted 2026-12-01 17:25: Step 1b plans 261201-1155 and 261201-1157 are done (1157 closed in 67539ec413); `ready` again by the owner order of 2026-12-01 12:50 (answer A), relayed by lead:SUPERVISOR. Restart from [the park note](reports/lead-261201-1255-park-note-step-1b.md).

Mode: standard (cross-module model and schema change, hot shared data files, no runtime
behaviour change outside the model reader, the declare and locate doors, and the checks).

Re-planned 2026-11-28 against CAS-D1..D24 (owner answer `q-to4kq6l5bw` = A). The first version
was written from CAS-D1..D13. Phase 1's branch `component-authority-layerings/p01` (123eaf5f07,
reviewed, not landed) is reused: phase 1 amends it for CAS-D14..D24 instead of starting over.
The decisions that replace earlier ones are applied as the discussion orders them: CAS-D15 keeps
only its parts (1) definition, (2) `T8-delivery` and (3) `sameAs`; CAS-D16 sets the ring values
and `source: declared`; CAS-D12 stands (no `fromLayering`); CAS-D22 replaces the `work-driver`
parts of CAS-D15 and CAS-D19.

Amended 2026-11-28 15:50 for CAS-D25 and CAS-D26, which the discussion settled after the
re-plan. CAS-D25 is the new phase 10. It runs between phases 2 and 3 and is numbered 10 so the
other phase numbers stay as they were. CAS-D26's step-A part goes into phase 2 (the `summary`
field), phase 3 (a summary on every row) and phase 8 (the layering render layout and the
reading path).

Amended 2026-12-01 for lane 2A of the order of all work (discussion `ds-mqxkeqf44j` D4, owner approved; owner
order of 2026-11-30 evening in `plans/standing-orders.md`): lane 2A is phases 1-7 plus "every item names its
component" (new phase 11, R16 of that discussion), then the integration. Phases 10 (decision kinds retired) and 8
(rendered definitions and prose) come later by that order, so they moved, unchanged, to the draft plan
`261201-1206-component-authority-decision-kinds-and-rendered-prose`, with their acceptance criteria (6, 15, 16).
Phase 3 now follows phase 2 directly and leaves decision kinds alone. `q-o2r2zblera` is answered (A), so every phase
is `ready`. Re-based on current main: since `89a347aeab` the model changed only in four door rows, and the facts the
phases cite (8 `h-*` rows, `work-driver`, `team-cognition-engine`) still hold.

## Outcome

`packages/component-authority/model/layers.yaml` declares four layerings, `hexagon`, `stack`,
`orchestration-ring` and `domain-scope`, each with the CAS-D8 fields and a `meaning` per value.
Every live or designed component row carries `hexagon`, `stack` and `orchestration-ring`
values; path departures sit in the component's `exceptions` (CAS-D9, CAS-D10). The schema, the
Rust crate and the Node architecture test read the value lists from the model; no list of value
names or tier range is written in code. Three rule kinds fixed in code, `order-downward`,
`isolation` and `port-wiring`, run per layering as the model's `rules` choose (CAS-D5); every
new rule was measured in report mode first and blocks only once clean (CAS-D23). The
hand-written layering guards are folded into the layering that owns them. `source` is merged
into `paths`, and every file under the model's `coverage.roots` belongs to exactly one component
(CAS-D17). The declare door sees every layering at once, checks the ring against the stack and
`sameAs` words, and refuses a row that owns nothing (CAS-D14, CAS-D15, CAS-D20). The model has
no retired rows, no `h-*` rows, no `team-cognition-engine` and no `work-driver`; old ids resolve
through `aliases`; `host-runtime` owns `packages/host-runtime/` (CAS-D20..D22). `stack` is
`T0-native` .. `T9-surface` with `T4-agent-runtime`, `T7-domain`, `T8-delivery` (CAS-D7, D13,
D15, D18). Every component row carries a one-sentence `summary` that `declare` requires (CAS-D26 (5)).
Every open backlog row names its component (or `unplaced`) in `area`, and every new plan carries a footprint, so
every item sits on a `stack` tier mechanically (phase 11). Rendering the layerings into `architecture-map.md`,
the prose, and retiring decision kinds are the later plan's.

## Acceptance criteria

Numbers in brackets are the hand-off acceptance numbers of the discussion.

1. [core] `layers.yaml` declares the four layerings with every CAS-D8 field (`id`, `aliases`,
   `questions`, `meaning`, `granularity`, `distinctFrom`, `values` each with `meaning`, `rules`,
   `source`), `source` only `declared` or `fromPaths`; checked by
   `cargo test -p component-authority` (model test in `rust/tests/model_checks.rs`). (1)
2. [core] Every `live`/`designed` component carries `hexagon`, `stack`, `orchestration-ring`;
   no row carries `layer`, `tier` or `source`; `tierNames`, `tierExceptions`, top-level
   `layers` and `rules` are gone. `rg -n "LAYER_NAMES|TIER_RANGE" packages/component-authority/rust/src packages/component-authority/contracts`
   prints nothing, and the schema's value enums are filled from the model, not written by hand. (2, 11)
3. [core] Each rule kind has one fixture violation its check catches, in
   `test/architecture.test.mjs`; `stack` catches an upward Cargo crate dependency and `hexagon`
   catches a wrong-rank Rust `use`, each by a fixture; the A4 Work-layer guard and "lower tiers
   do not import Dispatch" run as `stack` `order-downward` (the hand lists `WORK_LAYER_MODULES`
   and the `lower` directory list are deleted), and the edge reader still catches a dynamic
   `import()`, a `require()` and a one-hop re-export. (3, 11)
4. [core] `runner` declares its hexagon departures by path in `exceptions` (`anti-loop`,
   `recovery`, `rigor` domain; `github-adapter`, `worktree` infra) and its ring departures
   (`loop.mjs` orchestrator, `operation-choice.mjs` router, `work-dispatch.mjs` launcher; default
   launcher); ports are declared on `contracts.yaml` rows (`port: {kind, implementers}`); every
   remaining real violation is a named `exceptions` line with a reason (no baseline list). (4, 15, 16)
5. [core] `npm test` and `cargo test --workspace` green on the integrated tree;
   `fgos release check --worktree <integration worktree>` passes. (5)
7. [core] `stack` values: Work rows (`work-state`, `runner`, `supervision`) carry `T8-delivery`;
   Domain rows (`domain-components`, `coding-domain`, `group-thinking`, `domain-registry-loader`)
   carry `T7-domain`; `run-supervisor`, `launch-gate`, `agent-mailbox` carry
   `T4-agent-runtime`; `src/report/knowledge-resolver.mjs` is a `T8-delivery` exception. (7, 9, 12)
8. [core] `fgos authority declare` refuses a component missing a value for any `declared`
   layering, and refuses an `orchestration-ring` order that runs against `stack`, naming both
   layerings and the component pair; `fgos authority locate` answers all four layerings; each by
   a test in `declare.rs` / `locate.rs`. (8)
9. [core] Values sharing a word across layerings carry `sameAs` (or the declared
   `distinctFrom` of `hexagon.domain`); the declare door refuses a `sameAs` pair whose two sides
   disagree on a component; `orchestration-ring` has the values `surface`, `orchestrator`,
   `launcher`, `router`, `driver`, `dispatcher`, `none`, `source: declared`. (9, 10)
10. [core] Every file under `coverage.roots` (`src/`, `bin/`, `packages/`, `apps/`, `domains/`,
    declared in the model) minus `coverage.ignore` belongs to exactly one component by longest
    prefix; the crate pairs of CAS-D17 (1) are split parent/child by directory. (11)
11. [core] No `retired` row remains; every `live` contract has a `live`/`designed` provider;
    `agent-mailbox` is `live`; `host-runtime` is declared through `fgos authority declare` and
    owns `packages/host-runtime/` and the 11 former `host-invocation-routing` contracts;
    `fgos authority locate <old id>` returns the successor. (12, 14)
12. [core] The declare door refuses a row that owns nothing (CAS-D20); the 8 `h-*` rows are
    gone, `docs/platform/runner/` is in `runner.paths`, and the governance holder table still
    lists every runner spec file; each `documentation` family row points to a plan or is
    removed. (13)
13. [core] No `team-cognition-engine` or `work-driver` row; `fgos authority locate work-driver`
    returns `runner`; backlog rows exist for the hardcoded `MODEL_DIR` (p-glsrogszi7) and for
    splitting `src/util/` to its owning components (p-3kjg52xfaa). (15)
14. [core] `reports/measure-layerings.md` records, per layering and rule, the violation count
    measured in report mode, and how each was resolved (model fix or named exception); no new
    rule blocks before its count is zero. (16)
17. [core] Every open backlog row's `area` is a model component id or alias, or `unplaced` (listed with its reason in
    `reports/area-mapping.md`); a land that writes a row with any other area is refused; `fgos backlog add` refuses
    `area-not-a-component`; a plan created on or after phase 11's land day fails the contract check without a
    footprint at any status (`cargo test -p fgos --test portfolio_check --test backlog_add`,
    `node --test test/scripts/plan-contract-check.test.mjs`). (D4, R16 of `ds-mqxkeqf44j`)

## Non-goals

- Phases 10 and 8 and criteria 6, 15, 16: moved to `261201-1206-component-authority-decision-kinds-and-rendered-prose`
  (D4 of `ds-mqxkeqf44j`: later).
- Step B, `fgos authority check` (CAS-D24): the checks stay in `test/architecture.test.mjs`.
- `paths: []` of `domain-components`, `coding-domain`, `group-thinking` (hand-off "open").
- Splitting `runner` or any other mixed-role component (CAS-D10 "áp dần", CAS-D22 (2)); the
  departures are path exceptions.
- Splitting `src/util/` into owning components (CAS-D19: a separate item; here each file gets
  its rank by exception).
- Fixing the hardcoded `MODEL_DIR` (CAS-D22 (3): its own backlog row).
- `fromLayering`, a general rule interpreter, a baseline file (CAS-D12, RUL104, CAS-D24 (5)).
- Refactoring code to satisfy a rule (CAS-D23: A changes data and checks only).
- The rest of CAS-D26, which is backlog row p-xtgvunuvxy: the brief-card layout of
  `component-boundary.md`, merging the duplicate component tables, moving the content that
  belongs elsewhere (CAS-D26 (6)), rewriting `owns`/`mustNotOwn` as full sentences on about 70
  rows with the owner's trial read, and retiring the six old roles (CAS-D26 (7)).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Layering rows in `layers.yaml` (`layerings`, `sameAs`, `distinctFrom`) and their schema def | component-authority | `fgos authority locate "the model declares each layering with its definition, values and rule kinds"` returns `component-authority`. survivor: `layerings`; retired: `layers.yaml` `layers`, `rules`, `tierNames`, `tierExceptions`. |
| Layering value fields on component rows and in `exceptions` | component-authority | survivor: field named after the layering; retired: component and exception fields `layer`, `tier`. |
| `coverage.roots` / `coverage.ignore` in the model | component-authority | survivor: model-declared coverage; retired: the hardcoded `src/`+`bin/` `.mjs` scan in `test/architecture.test.mjs:225`. |
| `paths` as the one ownership field | component-authority | survivor: `paths`; retired: component field `source` (render "Source links" reads `paths`). |
| Three rule kinds `order-downward`, `isolation`, `port-wiring` | component-authority | One function per kind in `test/architecture.test.mjs` (step A). survivor: the kind functions; retired: the import-one-way test, the two tier tests, the domain-siloing loop, the "lower tiers do not import Dispatch" test, the A4 `WORK_LAYER_MODULES` reach guard. |
| Edge readers: Rust `use`/`mod` and Cargo crate dependencies | component-authority | Reuse `lexRust` (`scripts/lib/rust-source.mjs`) and the Cargo.toml reading already in `test/architecture.test.mjs:1947-1990`; no new module. |
| Declare-door checks: every declared layering, ring-vs-stack, `sameAs`, owns-something, live-contract provider | component-authority | Extends `rust/src/declare.rs`; no new door. |
| `locate` answers four layerings and resolves old ids by `aliases` | component-authority | Extends `rust/src/locate.rs`. |
| Port on a contract row (`port: {kind, implementers}`) | component-authority | Extends the contract index (CAS-D10). |
| Component `host-runtime` | declare: component host-runtime | CAS-D21; owner approval `q-o2r2zblera`; row draft `reports/host-runtime-row.json`. Overlaps retired `host-invocation-routing`: survivor: host-runtime; retired: components.yaml row `host-invocation-routing`. |
| Component field `summary` | component-authority | Extends the component row and the declare door (CAS-D26 (5)); no new door. |
| Backlog `area` is a component id, alias or `unplaced`; plan footprint required at every status for new plans | portfolio/backlog-item.schema.v1 | check in `check_portfolio` (the land's index regeneration) and `fgos backlog add`; ids and aliases read from the component-authority model; no new door |
| Rows merged into survivors | component-authority | survivor: runner; retired: rows `work-driver` and `h-*` (CAS-D20, CAS-D22). survivor: fgos-gateway; retired: rows `herdr-web-dashboard`, `ui-spec`. survivor: workflow and run-result; retired: row `agent-coordination` (CAS-D21). |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Spec first](phase-01-spec-first.md) | - | docs/platform/component-authority/spec.md | 1 | done |
| 2 | [Model shape, values and every caller](phase-02-model-shape.md) | 1 | packages/component-authority/model/, packages/component-authority/contracts/model.v1.json, packages/component-authority/rust/src/, packages/component-authority/rust/tests/, apps/fgos/tests/authority.rs, test/architecture.test.mjs, test/report/decision-index.test.mjs, docs/platform/component-boundary.md, docs/platform/architecture-map.md, docs/platform/README.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, docs/platform/observe/spec.md, docs/platform/workflow/spec.md | 2 | done |
| 3 | [Row cleanup: owners, retired rows, merges, summaries](phase-03-row-cleanup.md) | 2 | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, packages/component-authority/contracts/model.v1.json, packages/component-authority/rust/src/model.rs, packages/component-authority/rust/src/render.rs, packages/component-authority/rust/tests/, docs/platform/component-boundary.md, docs/platform/architecture-map.md, docs/platform/README.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, docs/platform/observe/spec.md, docs/platform/workflow/spec.md | 3 | done |
| 4 | [Declare and locate see every layering](phase-04-declare-and-locate.md) | 3 | packages/component-authority/model/layers.yaml, packages/component-authority/rust/src/declare.rs, packages/component-authority/rust/src/locate.rs, packages/component-authority/rust/src/model.rs, packages/component-authority/rust/tests/, apps/fgos/tests/authority.rs | 4 | done |
| 5 | [Rule kinds in report mode, measured](phase-05-rule-kinds-measured.md) | 3 | test/architecture.test.mjs, plans/261127-1247-component-authority-layerings/reports/measure-layerings.md | 4 | done |
| 6 | [Data to clean: ranks, exceptions, ports, owners](phase-06-data-to-clean.md) | 4, 5 | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, packages/component-authority/rust/tests/model_checks.rs, plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md, docs/platform/component-boundary.md, docs/platform/architecture-map.md, docs/platform/README.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, docs/platform/observe/spec.md, docs/platform/workflow/spec.md | 5 | done |
| 11 | [Every item names its component](phase-11-every-item-names-its-component.md) | 4 | apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_add.rs, apps/fgos/tests/portfolio_check.rs, packages/portfolio/contracts/backlog-item.schema.v1.json, plans/backlog/*.md, scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, core/skills/_shared/plan-contract.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, plans/261127-1247-component-authority-layerings/reports/area-mapping.md | 5 | done |
| 7 | [Rules block, hand guards folded](phase-07-rules-block.md) | 6 | test/architecture.test.mjs | 6 | ready |
| 9 | [Integrate](phase-09-integrate.md) | 7, 11 | changelog.d/261127-1247-component-authority-layerings.md, plans/261127-1247-component-authority-layerings/reports/closing.md, `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` | 7 | ready |

Every phase is `ready`: `q-o2r2zblera` is answered (A).

Why mostly serial: `components.yaml`, `contracts.yaml`, `test/architecture.test.mjs` and the
seven rendered docs are hot files with one writer per wave. Phases 4 and 5 run together (the
door code and the test file are disjoint); phases 6 and 11 run together (model data vs. the
portfolio check, the plan check and the backlog rows). Phase 11 waits for phase 4 so the ids,
merges and aliases it writes into `area` are final. Every phase leaves `npm test` and
`cargo test --workspace` green on its own, so the gate holds on a tree with only the first
phases landed. Contract check:
`node scripts/plan-contract-check.mjs --plan plans/261127-1247-component-authority-layerings`;
footprint check: `fgos resource-check --plan plans/261127-1247-component-authority-layerings`.

Prior art reused: the component `exceptions` field carries every path departure (no second
store; `tierExceptions`, 0 lines, is deleted, CAS-D9); the render door and its markers carry the
new view; the contract index carries ports; the Node import lexer in the test, `lexRust`, and the
Cargo.toml reading of `test/architecture.test.mjs:1947-1990` stay the edge sources (CAS-D17 (3));
the declare door's existing approval, alias and provider checks are extended, not duplicated.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| declare `host-runtime` before the model shape changes (phase 2 step 1, in the phase-2 worktree) | fgos authority declare --kind component --row plans/261127-1247-component-authority-layerings/reports/host-runtime-row.json --approved-by q-o2r2zblera --dir <phase-2 worktree> | lead |
| render the ownership views after each model change (phases 2, 3, 6) | fgos authority render --dir <phase worktree> | lead |
| full gate on the integrated tree (phase 9) | fgos release check --worktree <integration worktree> | lead |

`fgos can-i` on 2026-11-28 answered `ask` for `authority declare` (no head row grants it), so
that run files one owner question carrying the exact argv; `q-o2r2zblera` already approves its
content. `release check` is `allow` for the lead. Render after phase 2 runs from the worktree's
own code (`npm run fgos:dev -- authority render`), since the activated release reads the old
model shape; a unit sandbox runs it as part of its phase.

### Cleanup

Standing rule. The p01 worktree (`forgent-worktrees/261127-1247-component-authority-layerings-p01`)
is reused by phase 1, not superseded.

### Beyond the rule

| item | question |
|---|---|
| new component `host-runtime` (`fgos authority declare --kind component`) | q-o2r2zblera |

### Split

Parallel where footprints are disjoint (phases 4 with 5, 7 with 8), otherwise serial because the
model files and the test file are hot; one big step per phase rather than staged
compatibility, since CAS-D23 already makes each new rule land report-only and the revert path is
a per-phase merge revert with no state outside the worktree.

## Owner questions

- `q-rvwbfgqkyh` (answered A, 2026-12-02): true values; a layering rule still violated stays report-only and the old
  hand guard keeps blocking; one backlog row per mixed component. This narrows acceptance 4 ("every remaining real
  violation is a named exceptions line") and the hexagon part of acceptance 3 to "listed with its component's backlog
  row" (reports/measure-layerings-after.md, Code fixes by component); `rigor.mjs` stays `kernel` under its runner row.
- `q-knmmbjvnve` (answered A, 2026-12-02): `domain-scope.domain` is `distinctFrom` `stack.T7-domain`; acceptance 7 holds.

- `q-o2r2zblera` (answered A): Approve declaring the new component host-runtime (CAS-D21) so the layerings
  plan can go ready?
- `q-v6wpep7z2b` (answered A, 2026-12-01 17:52): the owner side ran the phase-2 host step `fgos authority declare`
  for host-runtime into the p02 worktree (can-i answered `ask` for heads and refused `--dir`).

Decided by the planner inside the approved frame, not asked:

- **Named debt lives in `exceptions`, not in a `debt` list on the layering.** p01's spec added
  a `debt` list; CAS-D23 ("vi phạm thật thì ghi ngoại lệ có tên và lý do") and CAS-D24 (5) ("không
  thêm baseline") place every real violation in `exceptions`. Phase 1 removes `debt` from p01.
- **When the hexagon count is "too large to name" (CAS-D23).** The phase-5 measure stops the
  plan when resolving the `hexagon` violations would need more than 150 new `exceptions` lines
  after the CAS-D4 re-rank and the CAS-D19 rows; the lead then asks the owner with the measure
  attached and does not loosen a rule. 150 is about twice today's 84 exception lines.
- **`host-runtime` stack value.** Declared `tier: 3` (T3-event) because `observe` (T3) and
  `execution` (T5) depend on it (CAS-D21 note); phase 6 splits its routing part by path
  exception if the measure demands it.
- **The enduser-docs spec text stays a spec.** CAS-D25 makes the authoring practice an ACE unit
  only "if it is a rule". `knowledge-registry.md`'s enduser-docs-authoring section describes
  behaviour (the `retrospective` status, the `fgos compound` producer), which is spec, so no ACE
  unit is added (RUL104).
- **Summaries in this plan, sentence rewrites in the backlog row.** Acceptance (18) asks for a
  `summary` on every row, so phase 3 writes them. CAS-D26 (5)'s full-sentence rewrite of
  `owns`/`mustNotOwn` and the owner's trial read of the two rendered pages belong to the
  brief-card page, which backlog row p-xtgvunuvxy builds.
- **Representative components are chosen, not declared.** The layering render shows the first two
  or three live rows carrying a value, in model order; no new field (RUL104).
- **`sameAs` pairs.** `orchestration-ring.surface` sameAs `stack.T9-surface`;
  `domain-scope.domain` sameAs `stack.T7-domain`; `hexagon.domain` distinctFrom all three
  (CAS-D15 (3)). Phase 4 checks there is no other shared word.

## Risks and rollback

- **The field rename breaks other projects' models** (`.fgos/authority/model/` with
  `layer`/`tier`/`source`). The loader refuses each old field by name and names its new field
  (no compatibility reader, L10); the changelog fragment says so. The empty bootstrap model
  declares no layering, so a new project's declare needs no layering value.
- **The measure finds too many hexagon violations.** Stop rule above; proof point for
  validating: `reports/measure-layerings.md` counts per layering before phase 6.
- **Removing retired rows drops history readers rely on.** `locate` resolves the old id through
  the successor's `aliases` (acceptance 11), and the decision history keeps the narrative.
- **`authority declare` is `ask` for heads.** The run waits for one owner answer at phase 2
  step 1; the content is pre-approved by `q-o2r2zblera`, so the answer is mechanical.
- **Ring values on ~60 rows need judgment.** The ring-vs-stack check of phase 4 catches a
  reversed pair; the §7 scan table of the discussion is the input.
- **No baseline proof here.** The planner's sandbox cannot load the native addon
  (`git-addon-not-shipped`), so `test/architecture.test.mjs` was not run on `base`; phase 2's
  first step records the baseline result.
- **Phase 11 regenerates shared render surfaces** (`.agents/skills/`, `plugins/fgOS/skills/`,
  `.claude/skills/`) that other plans also regenerate. The lead reruns
  `npm run build:skills` on the rebased branch right before land, so the generated bytes come
  from the merged sources rather than being hand-merged.
- **Rewriting `area` on ~366 open rows (phase 11).** Rows are edited by the secretary too; a row
  changed on main after phase 11's base is merged at land like any file, and the phase's land
  regenerates the index once. A bad area later refuses only the land that writes it.
- **Rollback**: each phase is one branch; revert its merge commits in reverse wave order.
  Phase 2 is the only shape change; reverting it restores `layer`/`tier`/`source`. The
  `host-runtime` row is removed by reverting phase 2.

## Outstanding questions

None open. `q-o2r2zblera` is answered (A).
