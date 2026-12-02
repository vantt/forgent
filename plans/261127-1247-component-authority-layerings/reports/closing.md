# Closing: component authority declares four layerings

Plan `261127-1247-component-authority-layerings`, lane 2A. All phases landed on main; the integrated tree is main
`10721a9372`. Criteria 6, 15 and 16 moved with phases 10 and 8 to plan
`261201-1206-component-authority-decision-kinds-and-rendered-prose`.

## Lands

| Phase | Land commit(s) | Phase report |
|---|---|---|
| 1 Spec first | `a9f8e28263`, `e1e4fc1a99` | phase file |
| 2 Model shape | `f101b8588e` | `lead-261201-1815-phase-02-model-shape.md` |
| 3 Row cleanup | `e1238aeaa7` | `lead-261201-1906-phase-03-row-cleanup.md` |
| 4 Declare and locate | `4252798e39` | `lead-261201-2030-phase-04-declare-and-locate.md` |
| 5 Rule kinds measured | `27a12f7338` | `lead-261201-2119-phase-05-rule-kinds-measured.md` |
| 11 Every item names its component | `e7257eae96` | `lead-261201-2119-phase-11-every-item-names-its-component.md` |
| 6 Data to clean | `984f3f3bea`, `199dcd38f7` (authority test followed the durable-file re-rank), `766bc8f608` (owner answers) | `lead-261201-2250-phase-06-data-to-clean.md`, `measure-layerings-after.md` |
| 7 Rules block | `51285c55e0` | this report, section Phase 7 |
| 9 Integrate | `10721a9372` | this report |

## Acceptance criteria

| # | Mark | Evidence | Result |
|---|---|---|---|
| 1 | core | `layers.yaml` declares `hexagon`, `stack`, `orchestration-ring`, `domain-scope` with every CAS-D8 field; `cargo test -p fgos-component-authority` (model checks in `rust/tests/model_checks.rs`) green on `766bc8f608`. | met |
| 2 | core | `rg -n "LAYER_NAMES\|TIER_RANGE" packages/component-authority/rust/src packages/component-authority/contracts` prints nothing; no component row carries `layer`, `tier` or `source`; `tierNames`, `tierExceptions`, top-level `layers` and `rules` are gone (checked on main 2026-12-02). | met |
| 3 | core | Fixtures per rule kind, upward Cargo dependency, wrong-rank Rust `use`, and edge reader (`import()`, `require()`, one-hop re-export) in `test/architecture.test.mjs`. `stack` order-downward blocks and owns the A4 Work-reach guard and "lower tiers do not import Dispatch" (`WORK_LAYER_MODULES` and the `lower` list deleted; `rg WORK_LAYER_MODULES test/` empty), including reach through a relay outside the coverage roots. Narrowed by owner answer `q-rvwbfgqkyh` (A): the import-one-way guard (`hexagon`) and the domain-siloing loop (`domain-scope`) stay, because those rules are not yet clean. | met as narrowed |
| 4 | core | `runner` path departures and ports are in the model (`components.yaml` exceptions; five `port: {kind, implementers}` contracts). Narrowed by `q-rvwbfgqkyh` (A): violations a value cannot express are listed with a backlog row per component (`measure-layerings-after.md`, Code fixes by component), not as exception lines; `rigor.mjs` stays `kernel` under the runner row. | met as narrowed |
| 5 | core | `fgos release check` green on main `10721a9372` after the p09 land (ticket `c-9146-1796178967939`: `npm test` exit 0, `cargo test --workspace` exit 0); see Gate. | met |
| 7 | core | `work-state`, `runner`, `supervision` at `T8-delivery`; `domain-components`, `coding-domain`, `group-thinking`, `domain-registry-loader` at `T7-domain` (the last two restored by `q-knmmbjvnve` A in `766bc8f608`); `run-supervisor`, `launch-gate`, `agent-mailbox` at `T4-agent-runtime`. | met |
| 8 | core | `declare.rs` and `locate.rs` tests (phase 4, `4252798e39`): missing declared layering refused; ring-against-stack refused naming both layerings and the pair; `locate` answers four layerings. | met |
| 9 | core | `sameAs` pairs checked by the declare door and `every_component_agrees_on_every_same_as_pair`; `domain-scope.domain` is `distinctFrom` `stack.T7-domain` (`q-knmmbjvnve` A); ring values `surface`..`none`, `source: declared`. | met |
| 10 | core | Model coverage test blocks: every git-tracked file under `coverage.roots` minus `coverage.ignore` has exactly one owner (480 unowned to 0 in phase 6). | met |
| 11 | core | No `retired` row; `agent-mailbox` `live`; `host-runtime` declared and owns `packages/host-runtime/`; `fgos authority locate host-invocation-routing` returns `host-runtime` (checked 2026-12-02). | met |
| 12 | core | No `h-*` row; `docs/platform/runner/` in `runner.paths`; declare refuses a row that owns nothing (phase 4). | met |
| 13 | core | No `team-cognition-engine` or `work-driver` row; `fgos authority locate work-driver` returns `runner`; rows p-glsrogszi7 and p-3kjg52xfaa exist. | met |
| 14 | core | `measure-layerings.md` (phase 5) and `measure-layerings-after.md` (phase 6) record per layering and rule the counts and how each was resolved. Only rules at zero block (`stack`, coverage, `sameAs`). | met |
| 17 | core | Area check in the land's portfolio check and `fgos backlog add` (`area-not-a-component`); plan footprint required for new plans; tests `cargo test -p fgos --test portfolio_check --test backlog_add` and `node --test test/scripts/plan-contract-check.test.mjs` (phase 11). | met |

## Gate

| Run | Tip | Result |
|---|---|---|
| ticket `c-59552-1796174883123` | `e2da132597` (p09) | `runner-gone`: the lead's request gate died mid-run |
| ticket `c-1548-1796176850699`, 09:00-09:32 | `e2da132597` (p09) | red, three failures in tests this plan does not touch, each a known backlog row: `EDQUOT` under `/tmp/r` in `test/runner/loop.test.mjs` (p-q7rjys3wgu), the real-mutant `cargo build` in `test/scripts/test-select-mutate.test.mjs` (p-3rynn6ad5a), `a_ticket_verb_answers_at_once_while_its_detached_runner_outlives_the_route_child` in `packages/run-supervisor/rust/tests/head_request.rs` (p-l46j4fsbcd) |
| ticket `c-9146-1796178967939`, 09:36-10:23 | `10721a9372` (main after the p09 land) | green: `npm test -- --test-concurrency=6` exit 0, `cargo test --workspace` exit 0 |

The p09 land ran no land gate (`gatesRun: []`, docs-only paths), so the third run on main is the gate of record.

## Phase 7

Blocking now: `stack` order-downward (real tree and fixtures; every covered file must carry a value) and model
coverage (every git-tracked file under `coverage.roots` minus `coverage.ignore` has exactly one owner). Report-only,
by owner answer `q-rvwbfgqkyh` (A): `hexagon` order-downward and port-wiring, `orchestration-ring` order-downward and
`domain-scope` isolation, because their counts are not zero (see Measure before and after).

Tests retired in `a6558197ea`, each with the test that now owns its behaviour:

| Retired test | Owner now |
|---|---|
| `every .mjs under src/ and bin/ resolves to exactly one component` | `model coverage: every file under coverage.roots minus coverage.ignore has exactly one owner` |
| `tầng thấp không import Dispatch: ...` | `stack order-downward catches a lower tier importing Dispatch and Dispatch or Workflow reaching delivery, by every import form` |
| `tier: every file has one tier, every tier row names a file, every exception names two files` | `layering rule: stack order-downward has no violation on the real tree` (every covered file must carry a value) |
| `tier: no file imports a higher tier, and every named exception still changes its file tier` | `layering rule: stack order-downward has no violation on the real tree` |
| `tier rule catches an upward import, takes a same-tier or downward one, and honours only the exact named pair` | stack fixtures in the kind-function tests |
| `A4 boundary guard: ... reach nothing in the Work layer, directly or through a re-export` | `stack order-downward catches ... by every import form` |
| `A4 Work-layer guard catches a dynamic import(), a require() and a re-export one hop away` | same |

The import-one-way and domain-siloing guards stay (owner answer A). The content guards that are not dependency edges
stay per CAS-D24 (3). An independent review found that the old Work-reach guard caught an import routed through a file
outside the coverage roots (for example under `scripts/`) and the stack rule did not; `dcb496e6d7` makes the stack
rule follow such relays and adds that fixture. `node --test test/architecture.test.mjs` on main: 101 of 102 pass in the
lead's shell; the one failure needs the native addon the lead's shell lacks, is unchanged by this plan, and passes in
the land gate.

## Area mapping

From `area-mapping.md`: 371 open backlog rows, 217 placed by scan tag, 88 by judgment, 66 `unplaced` (reason per row
there). Open rows per stack tier:

| Stack tier | Open rows |
|---|---:|
| T0-native | 20 |
| T1-identity | 30 |
| T2-workspace | 37 |
| T3-event | 43 |
| T4-agent-runtime | 17 |
| T5-execution | 38 |
| T6-workflow | 15 |
| T7-domain | 8 |
| T8-delivery | 49 |
| T9-surface | 48 |

## Measure before and after

| Layering | Rule kind | Phase 5 | After phase 6 | Mode now |
|---|---|---:|---:|---|
| `hexagon` | `order-downward` | 238 | 225 | report |
| `hexagon` | `port-wiring` | 483 | 478 | report |
| `stack` | `order-downward` | 13 | 0 | blocking |
| `orchestration-ring` | `order-downward` | 48 | 4 | report |
| `domain-scope` | `isolation` | 1 | 1 | report |
| model coverage | unowned files | 480 | 0 | blocking |
| `sameAs` | disagreeing pairs | 9 | 0 | blocking (declare door) |

Detail per component and how each count was resolved: `measure-layerings.md`, `measure-layerings-after.md`.

## Named debt

Every acceptance criterion is `core`; none is left as debt. What remains is code that mixes roles, which the model
now names instead of hiding (CAS-D10, owner answer `q-rvwbfgqkyh` A). One backlog row per component; each ends when its
files carry their true values and the report shows no violation in its paths, after which the matching rule can block.

| Component | Reason | Backlog row |
|---|---|---|
| `host-surface` | verb logic with file and process work, imported by lower levels | p-eoxnl7prii |
| `runner` | run logic with file work; a router calling the launcher (4 ring edges) | p-c6au2dlxpt |
| `workflow` | admission logic with file work; core reading a coding-domain file (domain-scope 1) | p-5w4uk2axh5 |
| `config` | facade logic with file work; crate root calling `git` | p-fzuhplcgan |
| `identity` | store logic with file work; crate root calling `git` | p-4vrkzdsrop |
| `event-store` | event rules with file work | p-mt5ckaxxjk |
| `holder-lock` | guard rule with file work | p-mlfz6seyx3 |
| `session-host` | grant table with file work; launch steps below the launcher ring | p-lbjm77jek7 |
| `session-rotation` | rotation logic with session launch | p-3xq25pxnbk |
| `herdr-transport` | crate root calling `config` | p-5tpnkvzorq |
| `git` | the addon serves execution from inside the git package | p-siokth5z3p |
| `process` | addon loading with the port callers use | p-ppwz4ticiu |
| `platform-foundations` (`src/util/`) | shared helpers with their own ranks | p-3kjg52xfaa |

Rows the discussion asked for, already open: p-glsrogszi7 (`MODEL_DIR`), p-3kjg52xfaa (`src/util/`), p-c6au2dlxpt
(runner split), p-kconyfduxm (step B), p-xtgvunuvxy (CAS-D26 cleanup). No further row is needed from the secretary.

## Cleanup

Delivered to main, handed to the supervisor for `fgos worktree remove --delivered-to main`: worktree
`261127-1247-component-authority-layerings-p09` (branch `component-authority-layerings/p09-gate`, the gate-rerun tree at
`10721a9372`) and worktree `261127-1247-component-authority-layerings-p11` (`2c4590232a`); every other plan branch except
`p01` is merged. Kept, not deleted: branch `component-authority-layerings/p01` (`123eaf5f07`, not on main; phase 1 landed
through `a9f8e28263` and `e1e4fc1a99` instead) and its worktree `261127-1247-component-authority-layerings-p01`, which
holds uncommitted staged edits under `.agents/skills/_shared/`.
