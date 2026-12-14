# T7 Work, part A: Work state store and intake, inventory (read-only)

Input to phase 0 (2026-12-14), written by a read-only inventory agent on `74d843425c`. `run-one <file>` is the one-file test door defined in `phase-00-recount.md`. The decisions that settle its open questions are in `phase-00-recount.md` §6; where they differ, §6 wins.

Tree: worktree `261124-1026-harden-next-round` at `74d843425c`. Scope: `src/state/**` (36 files), `src/intake/**` (6),
`src/evolve/**` (1), `src/verbs/state/**` (4), `src/verbs/events/**` (2): 13 665 Node lines. Line counts are `wc -l`.

## 0. Decision 78: evidence and recommended answer

**Decision 78** (`plans/261021-1118-harden-low-layers-bottom-up/plan.md:276`, lessons.md:13/104/152) held Work back
until a council ran, under the owner's frame: (1) a storage core flexible enough for any domain; (2) human touch points
(lifecycle/status per domain, gates and batched questions, input/output artifacts). No Work code changes until the
owner decides.

**What happened since (evidence, not opinion):**

| Frame part | Native owner today | Evidence |
|---|---|---|
| (1) storage core | `packages/work-item` (`fgos-work-item`) + `fgos backlog add/set/link/claim/show/query/import`; facts are Event Store events, view rebuilt by replay | plan `261125-2137` status `done`; `docs/platform/work-state/spec.md:17,33` ("the current model is the work item record of section 1a") |
| (2a) lifecycle/status per domain | three-layer status (a generic, b/c per domain from `domains/<d>/compiled.json`), one transition table | spec §1a; `packages/work-item/rust/src/model/{stage,view}.rs`; `cargo test -p fgos-work-item transitions` |
| (2b) gate and batched questions | `fgos questions ask/answer/list/show/ack/cancel` (structured five parts, `packages/questions/rust/src/shape.rs`) + gate plan `261030-1029` (draft) | route table: `questions` native |
| (2c) artifacts in/out | plan/discussion artifact facts (`backlog set plan:<dir>`, `backlog claim`); chaining by declared artifacts = set B plan `261205-1429` (draft) | plan `261125-2137` criterion 15 |

The owning spec already settles the verdict for the old store: "Work's Node store and status machine (`src/state/store.mjs`,
`src/state/status-fsm.mjs`; the 11 statuses and the verbs of sections 2-16) remain only as the reader of the 298 imported
open items and are **deleted, not ported**, by the last of the item-record plans" (`docs/platform/work-state/spec.md:110`,
again at :1310). The frozen items were imported as `parked` (`plans/261125-2137-.../reports/frozen-work-triage.md`:
286 open, 235 close, 7 keep, 44 uncertain). `status-fsm.mjs` header says "FROZEN STORE FOLD ONLY".

**Recommended verdict: delete Work (shrink to zero), port nothing of it.** The owner's frame is now met by
`work-item` + `questions` + (draft) gate and set B. Only three non-Work jobs that happen to live in `src/state` need
a new home (decision-question hook, knowledge registry, porting store; section 5). This needs one owner confirmation
(Q1 below), because decision 78 asked for a council and the later answer came through ds-3in4yb5thk (D24, D36), not
a council.

**Three other plans already claim pieces of this deletion** (each must be absorbed or waited on; Q2):

| Plan | Status | What it deletes in my scope |
|---|---|---|
| set B `261205-1429-workflow-chaining-by-declared-artifacts` | draft; phases 6-11 parked | phase 8: `src/state/*-pool.mjs`, `src/state/work.mjs`, `src/intake/**`, `src/verbs/state/**` (Work-driven branches), runner loop; phase 9: `step-fsm.mjs`, `store.mjs`, `handoff.mjs`, `iron-law.mjs` "with the frozen store" |
| set C `261205-2218-work-pull-...` | ready; phase 7 parked on set B | phase 7: `frontier.mjs`, `priority-formula.mjs`, `impact.mjs` (`rankImpact`), `graph-harness.mjs`, edits to `store.mjs`, `plan.mjs`, `discovery.mjs` |
| gate `261030-1029-harden-gate-door-two-levels` | draft, nothing built | phase 05: `src/intake/**`, `src/state/{store,replay}.mjs`, `src/verbs/state/read.mjs` (drop `approved`, call `require`); phase 07: `gate-approve` removal |

Backlog row `p-ldv3buicjb` (proposed) already exists for "move Work's unrelated stores out of src/state"
(knowledge-registry, porting, graph-metrics, hot-lock); `components.yaml:650` cites it.

## 1. File table

Live? key: `bin` = a `bin/fgos.mjs` case; `runner` = src/runner or src/verbs/merge (other agent); `doctor` = registrations.mjs
row via the Node doctor bridge; `pkg` = `package.json` export. Tests = count of test files importing it (graph.json).

| Path | Lines | Job | Live? (callers) | Rust owner of same job | Verdict | Tests |
|---|---|---|---|---|---|---|
| src/state/store.mjs | 2037 | Work mutation door + reads; also hosts knowledge-registry writes (topic/doc/capture, :1970-2034) and `addDecision` | bin (all Work verbs, topic, doc, knowledge, decision-index, docs-index), runner, doctor-bridge, report/*, 7 scripts | work-item door (items); none for knowledge part | delete (Work part); knowledge part moves with knowledge registry | 82 (store.test 1314) |
| src/state/replay.mjs | 818 | fold Work stream to view; folds knowledge events via `applyKnowledgeEvent` | store, work-event-store, rebuild, doctor rows, runner/claim-port | `fgos-work-item` fold_replay (items) | delete | 11 (replay.test 858) |
| src/state/work.mjs | 884 | Work item schema/validation | store, intake/*, runner | work-item `model/checks.rs`, schema v2 | delete | 13 (work.test 962) |
| src/state/status-fsm.mjs | 333 | 11-status FSM (frozen fold only) | store, runner/merge, iron-law, step-fsm | work-item `model/transitions` | delete | 3 (fsm.test 511) |
| src/state/step-fsm.mjs | 81 | step transitions | store, iron-law | work-item stage | delete (set B phase 9 lists it) | 1 |
| src/state/work-event-store.mjs | 130 | Work consumer policy over Event Store | store, runner/merge, porting-store, runtime-coordination | event-store crate (bytes), work-item (consumer) | delete | 11 |
| src/state/consumer-event-gate.mjs | 102 | read-check-append gate for Node consumers | work-event-store, porting-store | event-store Rust append + work-item host lock | delete | 1 |
| src/state/hot-lock.mjs | 394 | Node writer of the hot mutex record `state.hot` | store, porting-store, consumer gate, work-event-store; script event-store/store-increment-worker | `packages/holder-lock/rust/src/hot_record.rs` | delete (door row below) | 14 |
| src/state/runtime-coordination.mjs | 339 | runtime claim overlay `.fgos/runtime/claims` | bin (take/pick/unclaim), runner/claim-port, loop, store | none needed (claims retire with runner verbs); work-item `backlog claim` for plans | delete (with runner agent's take/pick/unclaim) | 17 |
| src/state/event-log.mjs | 18 | error type | bin, store, work | none | delete | 1 |
| src/state/envelope.mjs | 21 | `fgos.v1` output envelope | bin, bin/fgos-runner | host `cli_presenter.rs` renders envelopes | delete with bin (host agent) | 4 |
| src/state/cursor.mjs | 106 | list pagination cursor | bin, read.mjs | none (backlog query returns only asked rows) | delete | 2 |
| src/state/awaiting-context.mjs | 95 | parent context for `show` of awaiting item | bin, read.mjs | none | delete | 2 |
| src/state/handoff.mjs | 85 | holder-role legality (handoff verbs) | store, replay | none | delete | 1 |
| src/state/decision-question.mjs | 159 | five-part decision-question text check; AskUserQuestion hook verdict | runner/hook.mjs (`fgos hook decision-question`, agent-hooks.v1.json:34,127), status-fsm (`ask`), discovery, plan | none (questions `shape.rs` checks structured JSON, not free text) | **port -> packages/questions/rust (check) + apps/fgos/src/wiring (native hook kind)** | 1 + test/scripts/decision-question-hook.test.mjs |
| src/state/dep-graph.mjs | 238 | cycle check over deps/parent | store, graph-*, impact | `packages/graph/rust` (fgos-graph), work-item checks | delete | 1 |
| src/state/graph-adapter.mjs | 135 | Work view -> graph/write-scope packages | graph-metrics | work-item query uses fgos-graph | delete | 1 |
| src/state/graph-metrics.mjs | 495 | critical path, top-unblock, what-if, stale, footprint overlap | store, plan.mjs, runner/claim-liveness, scripts/verify-fanout-overlap | `backlog query order/what-if/top-unblock/stale-blocked`; overlap: `packages/write-scope` | delete | 2 |
| src/state/graph-harness.mjs | 458 | merge-order ranking (`merge list/next`) | bin, runner/merge, verbs/merge/merge | none (runner verbs retire) | delete (set C phase 7 lists it) | 1 |
| src/state/impact.mjs | 157 | `triage` rankImpact | bin, discovery, plan, pools | `backlog query order` / set C `pull_order` | delete (set C phase 7) | 2 |
| src/state/priority-formula.mjs | 92 | priority keys | discovery, plan | set C `pull_order` (supervision) | delete (set C phase 7) | 3 |
| src/state/frontier.mjs | 326 | ready frontier, `isResolvedStatus`, `resolveRoot` | 20 importers incl. runner/*, verbs/merge/*, doctor, read.mjs | `backlog query ready` | delete (set C phase 7) | 8 |
| src/state/drift-status.mjs | 264 | fgw/ root-branch drift | doctor (root-drift, delivered-not-on-trunk), verbs/merge/approve, merge | none (Work branches retire) | delete | 1 |
| src/state/cleanup-harness.mjs | 608 | cleanup->done gate, `blockedItemsNowResolvable` | bin (cleanup, recheck-blocked), cleanup-pool, verbs/merge/catchup | none (statuses `retrospective`/`cleanup` retired by D20) | delete | 4 (1089) |
| src/state/retrospective-doors.mjs | 323 | 4-door advisory in `retrospective` sweep | bin | none | delete | 3 |
| src/state/discover-pool.mjs | 112 | pick next discover item | discovery | none | delete (set B phase 8) | 1 |
| src/state/plan-pool.mjs | 63 | pick next plan item | nobody in prod (graph: prod=[]) | none | delete as unused | 1 |
| src/state/retro-pool.mjs | 48 | pick next retro item | nobody | none | delete as unused | 1 |
| src/state/cleanup-pool.mjs | 62 | pick next cleanup item | nobody (retro-pool only) | none | delete as unused | 1 |
| src/state/domain-registry.mjs | 400 | domain registry loader (steps, statuses, operations) | 25 prod importers, mostly Work + runner; also `fgos workflow operations` (read.mjs:15), setup, domains/coding/harness | work-item `lib.rs:41-58` reads `compiled.json` (b/c lists, stages) | delete after last Node reader (Work, runner, workflow operations); remaining reads -> work-item | 16 |
| src/state/domain-compile.mjs | 76 | compile `domains/*/registry.yaml` -> `compiled.json`; drift judge | scripts/build-domain-registry.mjs (`npm run build:domains`), doctor row `domain-registry-compiled` | none | move-to-script (`scripts/build-domain-registry.mjs`); doctor row deleted (repo-file rule belongs in `npm test`) | 3 |
| src/state/knowledge-registry.mjs | 929 | knowledge registry reducer (topic/doc/capture events in the Work `project` stream) | replay, store, bin (topic/doc/knowledge), report/knowledge-lints, knowledge-resolver, docs-index, script knowledge-bootstrap | none (packages/documentation has locate/index only) | out of Work: port -> documentation component (backlog row p-ldv3buicjb, docs agent) | 3 (994) |
| src/state/porting.mjs | 91 | porting transition table | porting-store; pkg export `forgent/state/porting` | none | per Q4: move-to-script (distill) or fold into work-item | 2 |
| src/state/porting-store.mjs | 145 | porting stream write door | pkg export `forgent/state/porting-store`: core/skills/distill/scripts/distill.mjs:607, migrate-porting-state-backfill.mjs; external project forgent-workshop (docs/platform/distillery/spec.md:160) | none | per Q4 | 1 |
| src/state/gate-bypass.mjs | 264 | gate level + auto-approve | read.mjs gateCheckUseCase (`gate-check`), command-registry | `packages/work-state/rust/src/lib.rs` (level reader, native `gate-bypass`) | **EXCLUDED: gate plan** | 2 |
| src/intake/discovery.mjs | 563 | `fgos discover` engine (clarify loop) | bin, runner/loop, step.mjs | none (set B: workflow engine) | delete | 6 (680) |
| src/intake/plan.mjs | 969 | `fgos plan` engine (split children, risk park) | bin, runner/*, store, step.mjs, discovery | none (plans are files + backlog facts) | delete | 6 (1689) |
| src/intake/plan-verdict-from-plan-md.mjs | 310 | plan verdict from plan.md text | runner/loop, operation-choice only | none | delete (runner agent / set B phase 8) | 1 |
| src/intake/verify-pattern-check.mjs | 70 | mechanical verify-command check | bin (add/edit), discovery, plan | none | delete | 2 |
| src/intake/classify.mjs | 100 | submit tiering, heavy keywords | bin (submit), iron-law, runner/loop | none | **EXCLUDED: gate plan** (after `submit` goes: callers = iron-law, loop) | 3 |
| src/intake/risk-keywords.mjs | 52 | heavy keyword list | classify, iron-law, gate-bypass | none | **EXCLUDED: gate plan** | 1 |
| src/evolve/iron-law.mjs | 98 | Iron Law classifier | runner/iron-law-gate (approve/merge) | none | **EXCLUDED: gate plan** | 2 |
| src/verbs/state/edit.mjs | 209 | `fgos edit` | bin | `backlog set`/`link` | delete | 4 |
| src/verbs/state/move.mjs | 57 | `fgos move` | bin | `backlog set --status` | delete | 3 |
| src/verbs/state/read.mjs | 194 | list/graph/stale/gate-check/workflow-operations use cases | bin (`list`,`graph`,`stale`,`gate-check`,`workflow operations`); door row execution-s-node-seam allows it | `backlog show/query`; gate-bypass native | delete list/graph/stale parts; `gateCheckUseCase` -> gate plan; `workflowUseCase` -> workflow agent (T6) | 4 |
| src/verbs/state/step.mjs | 93 | discover/plan use cases | bin | none | delete | 2 |
| src/verbs/events/rebuild.mjs | 45 | `fgos rebuild`: refold every consumer with a `rebuildModule` (work, porting, identity) | bin | event-store owns "the one rebuild door" (event-store spec :94, :505); Rust `events` route has export/seal/status/sync only | fold into native `fgos events` (event-store) or delete when the last Node consumer (identity `src/identity/directory-store.mjs`) leaves | 1 |
| src/verbs/events/context.mjs | 17 | store context for rebuild | rebuild | event-store crate | delete with rebuild | 0 |

Totals: port 159 (decision-question); Work delete about 11 600; out-of-Work moves 1 641 (knowledge 929, porting 236,
domain 476); excluded (gate plan) 514.

## 2. Routes

Native equivalents are compared on semantics. "Callers" = `rg "fgos <verb>"` over core, domains, docs/how-to,
.githooks, scripts (rendered `.claude/` copies omitted), plus Rust callers. Gateway = `apps/fgos-gateway/src/{mcp.rs,gateway.rs}`;
herdr = `packages/herdr-fgos-common/rust/src/fgos.rs` (used by `herdr-dashboard` and the gateway).

| Route | Node handler | bin lines | Native that does the job | Callers | Verdict |
|---|---|---|---|---|---|
| add | bin:829, store.addWork, work.mjs, verify-pattern-check | 119 | `backlog add` (row with id mint, dedupe, no commit) | domains/coding/skills/fgos-coding-{exploring,planning} (4), fgos-routing | delete as superseded by `backlog add` |
| submit | bin:948, classify.mjs, store | 49 | `backlog add` (intake tiering dropped: D4/D26 no score) | fgos-clarifying, fgos-secretary (says *never*), fgos-routing, `_shared/write-door.md:58-61` (admission request id for `knowledge handoff`), gateway `post_work`/`submit_work` | delete as superseded by `backlog add`; write-door step 8 repoints to `backlog add` (knowledge reducer checks `view.work[requestId]`, knowledge-registry.mjs:877) |
| discover | bin:997, step.mjs, discovery.mjs | 43 | none; Work stage engine (set B: workflow engine) | fgos-coding-discovering/driving, task-spec judge-ambiguity | delete (Work engine; coding skills retire with it) |
| plan | bin:1040, step.mjs, plan.mjs | 29 | none; plans are files + `backlog set plan:` facts | fgos-coding-validating/planning/driving | delete |
| move | bin:1069, move.mjs, status-fsm | 45 | `backlog set --status` (layer-a table) | `_shared/catchup-self-recovery.md:52`, fgos-coding-knowledge; gateway `move_work` | delete as superseded |
| edit | bin:1624, edit.mjs | 7 (+209) | `backlog set` (facts), `backlog link` (deps/parent) | fgos-coding-{shaping,planning,discovering}; gateway `patch_work` | delete as superseded |
| resolve-park-reason | bin:1631, store | 12 | `backlog set --reason`/`--status` | none | delete as unused |
| ask | bin:1643, store.putInAwaiting, decision-question | 35 | `questions ask` | coding skills (validating, exploring, implement, task-specs), fgos-routing; gateway | delete as superseded by `questions ask` |
| answer | bin:1678, store.answerAwaiting (`approved`) | 24 | `questions answer` | fgos-routing, coding-exploring refs; gateway (`--approve`, mcp.rs:321) | delete as superseded by `questions answer` |
| handoff | bin:1702, store.recordCall, handoff.mjs | 24 | none needed (holder tracking is the run supervisor's / session's) | coding skills (9 refs) | delete with Work engine |
| handoff-return | bin:1726, store.recordCallReturn | 7 | none needed | coding skills (9 refs) | delete with Work engine |
| decision | bin:1733, store.addDecision | 101 | decision narrative in spec "Lịch sử quyết định" + `fgos identity mint d-adr` (governance) | coding skills (gate audit lines, lock-decisions task-spec); `decision-index` reads `listWork().decisions` (src/report/decision-index.mjs:296) | delete as superseded; `decision-index` keeps committed rows only (docs agent; index has no D-ADR after 0083, last regen 2026-11-22) |
| report | bin:2210, store.addDecision | 11 | `supervisor raise` / closing reports in plan dirs | fgos-coding-driving (3) | delete with Work engine |
| retrospective | bin:1114, retrospective-doors | 53 | none: status retired (D20, now a stage; set B `retro.yaml`) | none | delete as unused |
| cleanup | bin:1167, cleanup-harness | 74 | none: status retired (D20) | coding-driving loop-mechanics:73 | delete |
| list | bin:1973, read.mjs listUseCase, cursor | 25 | `backlog query`/`show` | fgos-routing (orient), coding-driving, scripts/herdr-cockpit-notify.mjs, test-proof-inventory (timing); gateway, herdr (`list --all`) | delete as superseded |
| show | bin:1998, read.mjs, awaiting-context | 29 | `backlog show` | coding-driving refs; gateway | delete as superseded |
| ready | bin:2027, store.readyWork, frontier | 10 | `backlog query ready` | fgos-routing, `scripts/ci-external-consumer.sh:261-266` (+ .ps1); gateway | delete as superseded; CI smoke repoints to `backlog query ready` |
| graph | bin:2037, read.mjs, graph-metrics | 16 | `backlog query order/what-if/top-unblock/stale-blocked` (fgos-graph) | coding-planning/validating; gateway | delete as superseded |
| stale | bin:2188, read.mjs staleUseCase | 22 | `backlog query stale-blocked`; stale claims: supervisor watch | fgos-fanout refs, routing task-spec | delete as superseded |
| conflicts | bin:2223, store.footprintConflicts | 28 | `resource-check --plan/--units` (referee portfolio verdict) | none | delete as superseded |
| recheck-blocked | bin:2251, cleanup-harness | 11 | none | none | delete as unused |
| schedule | bin:2262, store.computedSchedule | 11 | `resource-check --units` (independent groups); set B phase 4 moves fanout to `workflow start --units` | fgos-fanout (`schedule --candidates`) | delete with set B phase 4 (fanout) |
| triage | bin:3212, impact.rankImpact | 7 | `backlog query order` / set C `pull_order` | fgos-routing; herdr (`triage --json`, fgos.rs:417) | delete as superseded |
| rollup | bin:2400, `collectRollupData` in bin | 7 | `backlog query goal <id>` (scope of a goal) | fgos-routing, coding-shaping; gateway (`rollup`) | delete as superseded |
| topic | bin:1241, store.*TopicStore, knowledge-registry | 41 | none | write-door.md (never unless asked), scripts/knowledge-bootstrap | not Work: moves with knowledge registry (docs agent) |
| rebuild | bin:2389, verbs/events/rebuild.mjs | 11 | event-store owns the rebuild door; no native subcommand yet | docs only | fold into native `events` (event-store owner) or delete with last Node consumer |
| request | bin:3310, src/session-host/head-request.mjs | 22 | n/a | fgos-lead/supervisor/secretary/shaping skills, core/agents/lead.yaml | not Work, not mine: port -> session-host/run-supervisor (T9 agent) |
| catchup | bin:3189, src/verbs/merge/catchup.mjs (+ cleanup-harness) | 23 | n/a | `_shared/catchup-self-recovery.md`, coding-implement | runner agent's (merge layer); dies with Work items |
| gate-check / gate-approve | read.mjs gateCheckUseCase / bin | 18/26 | `gate-bypass` native | coding skills | EXCLUDED (gate plan) |

Route-retirement mechanics (from phase-10 report of plan 261125-2137): delete the `src/cli/command-registry.mjs` entry
(~560 lines for the Work verbs above), regenerate `packages/host-runtime/contracts/{command-routes,command-manifest}.json`
(`node scripts/export-command-selectors.mjs`), drop rows in `test/rust-host/fixtures/store-declaration-vectors.json`
and regenerate `test/rust-host/vectors/envelope/version.json` (`test/rust-host/generate-vectors.mjs`). No Rust code
hard-codes these verbs (`rg` over host-runtime and apps/fgos/src: none).

**Rust callers of Work verbs** (must move first, row 54 of ds-3in4yb5thk, gateway owner ds-64l3h22msc, open):
`apps/fgos-gateway/src/mcp.rs:253-388` (list, submit, show, move, ask, answer --approve, ready, graph),
`gateway.rs:622-1128` (list, submit, show, edit, move, answer, ready, rollup, graph, plus runner verbs take/return/approve/reject),
`packages/herdr-fgos-common/rust/src/fgos.rs:417-443` (triage, list --all, merge list).

## 3. Door rows, doctor rows, model rows, contracts

| Item | Action |
|---|---|
| door `read-and-clear-a-hot-mutex-record` | remove allowed `src/state/hot-lock.mjs`; retiredBy rewritten "none: Rust `hot_record.rs` is the only reader and writer" (no step name) when the slice deleting hot-lock lands |
| door `footprint-write-scope-overlap-rule` | remove allowed `src/state/{graph-metrics,graph-harness,store}.mjs`, `src/intake/plan.mjs`, `scripts/verify-fanout-overlap.mjs` (script imports store + graph-metrics: delete it) in the slices that delete them; retiredBy rewritten without "S7" |
| door `execution-s-node-seam` | remove `src/verbs/state/read.mjs` from allowed (with read slice); other entries belong to other agents |
| doctor `work-classification-vocabulary`, `work-step-vocabulary`, `work-recorded-conflicts`, `root-drift`, `delivered-not-on-trunk` (`bridge:S7`, registrations.mjs:766-945) | delete rows (registrations body + `packages/distribution/contracts/doctor-registry.v1.json` rows): each judges the frozen Work view; no pointer row (nothing left to report); `docs/how-to/install-fgos-in-a-project-and-use-doctor.md:323` row removed |
| doctor `domain-registry-compiled` (`bridge:S7`) | delete row: a rule about the repo's own files (install gate: goes to `npm test`, already owned by `test/state/domain-registry-compiled.test.mjs` / `test/scripts/build-domain-registry.test.mjs`) |
| doctor `blind-steps-use-proven-pools` (`bridge:S6b`) | not mine (setup/runner); its pools retire with set B |
| `components.yaml:650-760` work-item row | drop paths `src/state/`, `src/intake/`, `src/evolve/` and every exception for deleted files; owns line "the frozen Work store (read-only until...)" deleted; `components.yaml:133-172` drop `src/verbs/events/`, `src/verbs/state/*` exceptions; `fgos authority render` at land |
| `packages/event-store/contracts/consumers.v1.json` | `work` row: drop `cachePath` and `rebuildModule`, keep `contractFile` (types must stay registered: `registry.rs` `validate_historical_scope` checks every historical type on open); `porting` row: same once porting store goes |
| `packages/holder-lock/contracts/lock-registry.v1.json` | `hot-mutex` (state.hot, rank 60) and `porting-events` rows: retire once no writer; check Rust users of rank 60 first |
| `packages/git/contracts/mutation-census.v1.json` | drop entries for every deleted file |
| `package.json` exports `./state/porting`, `./state/porting-store` | removed with Q4's porting slice (external consumer!) |
| `test/node-files-baseline.txt` | updated per slice |
| `changelog.d/` | one fragment per user-visible verb retirement (install gate) |

## 4. Implementation slices

Ordering assumes Q1 = delete and Q2 = HARDEN absorbs the deletions of sets B/C/gate that touch these files (or those
phases land first; then the matching slice shrinks). "Runner agent" = the agent covering take/pick/return/approve/merge/
sync-root/promote-to-component/unclaim/main-checkout-reset/review/reject (its report owns `src/runner/**`, `src/verbs/merge/**`).

| Id | Title | Depends on | Footprint (writes) | Node deleted / Rust added | Routes retired | Tests retired -> owner now | Proof | Size | Rollback |
|---|---|---|---|---|---|---|---|---|---|
| T7A-0 | Owner decisions Q1-Q6 (no code) | - | plan dir only | - | - | - | answered `q-` ids | - | - |
| T7A-1 | Callers off Work verbs: skills, docs, CI, scripts | T7A-0 (Q1, Q3) | `core/skills/fgos-routing/**`, `core/task-specs/fgos-routing.md`, `core/skills/fgos-clarifying/SKILL.md`, `core/task-specs/fgos-clarifying.md`, `core/skills/_shared/{write-door,catchup-self-recovery}.md`, `core/skills/fgos-fanout/**` (only `schedule`/`stale` lines, if set B phase 4 has not landed), `domains/coding/skills/**`, `domains/coding/task-specs/**`, `docs/how-to/measure-a-real-case.md`, `scripts/ci-external-consumer.{sh,ps1}`, `scripts/herdr-cockpit-notify.mjs`, `scripts/test-proof-inventory.mjs` (list timing -> another verb), renders `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**` | text only; coding Work-lifecycle skills retired or rewritten per Q3 | - | skill tests under `test/skills/**` that pin removed text -> behaviour removed | `npm run build:skills`; `node --test test/skills/`; `rg -n "fgos (add|submit|discover|plan|move|edit|ask|answer|handoff|handoff-return|decision|report|list|show|ready|graph|stale|triage|rollup|schedule|cleanup|conflicts)\b" core domains docs/how-to scripts .githooks` empty | -1 500 to -4 000 skill text (Q3) | revert commit; no outside state |
| T7A-2 | Gateway + herdr dashboard off Work verbs | T7A-0 (Q5), ds-64l3h22msc | `apps/fgos-gateway/src/{mcp.rs,gateway.rs}`, `packages/herdr-fgos-common/rust/src/fgos.rs`, `herdr-dashboard/**` | Rust: rebind list/show/ready/graph/triage/rollup to `backlog show/query`, ask/answer to `questions`, or delete endpoints; -? Rust | - | gateway tests asserting Work argv (mcp.rs:730-732, gateway.rs:2259-2317) -> rebound asserts | `cargo test -p fgos-gateway -p herdr-fgos-common -p herdr-dashboard` | Rust ±400 | revert; no outside state |
| T7A-3 | Porting store out (Q4) | T7A-0 | `src/state/porting{,-store}.mjs`, `core/skills/distill/scripts/{distill.mjs,migrate-porting-state-backfill.mjs}`, `package.json` exports, `docs/platform/distillery/spec.md`, `packages/event-store/contracts/consumers.v1.json` (porting row cache/rebuild), `packages/holder-lock/contracts/lock-registry.v1.json` (porting-events), mutation census, `test/state/porting{,-store}.test.mjs`, distill skill tests | Node -236; script +~80 (option b) | - | porting.test, porting-store.test -> distill script test (option b) | `node --test test/skills/` (distill), `cargo test -p fgos-event-store` (registry still loads) | Node -236, tests -467/+120 | revert; outside: `.fgos/cache/porting-state.json` left untouched (stale); stream history unchanged |
| T7A-4 | Delete intake verbs: add, submit, discover, plan | T7A-1, T7A-2; runner agent's loop/operation-choice/claim-port/work-dispatch/paths deletion (importers of discovery/plan); gate plan phase 05 dropped (Q2) | `src/intake/{discovery,plan,verify-pattern-check}.mjs`, `src/verbs/state/step.mjs`, `bin/fgos.mjs` (cases add/submit/discover/plan), `src/cli/command-registry.mjs`, route contracts, rust-host vectors, `scripts/check-locked-decisions-heading-drift.mjs` (comment only), `test/intake/{discovery,plan,judge-verify-second-pass-stability}.test.mjs`, `test/cli/fgos-intake*.test.mjs`, `test/cli/fgos-stage*.test.mjs`, `test/direct/fgos-step.test.mjs`, `test/parity/step-parity.test.mjs`, `test/state/discover-verdict-override.test.mjs`, baseline, changelog.d | Node -1 694 code, -~290 bin+registry | add, submit, discover, plan | all -> behaviour removed (items: `backlog add` owned by `apps/fgos/tests/backlog_door.rs`, `backlog_add.rs`) | `node scripts/export-command-selectors.mjs --check`; `node --test test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs test/architecture.test.mjs`; `npm test` | Node -1 980, tests -5 840 (split in two sessions if over budget: discover+plan / add+submit) | revert; no outside state (events stay) |
| T7A-5 | Delete lifecycle verbs: move, edit, resolve-park-reason, ask, answer, handoff, handoff-return, decision, report, retrospective, cleanup | T7A-4; runner agent (catchup uses cleanup-harness; merge.mjs uses status-fsm); docs agent (decision-index reads committed rows only) | `src/verbs/state/{edit,move}.mjs`, `src/state/{handoff,step-fsm,cleanup-harness,retrospective-doors,awaiting-context,discover-pool,plan-pool,retro-pool,cleanup-pool}.mjs`, bin cases, registry, contracts, vectors, `test/direct/{fgos-edit,fgos-move,fgos-resolve-park-reason}.test.mjs`, `test/cli/{fgos-edit,fgos-move,fgos-handoff,fgos-decision,fgos-decision-kind}.test.mjs`, `test/state/{handoff,step,cleanup-harness,cleanup-pool,discover-pool,plan-pool,retro-pool,retrospective-doors,awaiting,awaiting-context,decision-relation,decision-scope-field,compound-learn-done-gate,report-verb}.test.mjs`, baseline, changelog.d | Node -1 741 code, -~650 bin+registry | 11 routes | status edits -> `fgos-work-item` transitions tests; ask/answer -> `packages/questions/rust/tests/store_usecases.rs`; rest behaviour removed | as T7A-4 | Node -2 400, tests -4 700 | revert |
| T7A-6 | Delete read verbs, view computations and the five Work doctor rows | T7A-1, T7A-2, T7A-5; runner agent (frontier/graph-harness/drift-status importers in src/runner, src/verbs/merge); workflow agent takes `workflowUseCase`; gate plan takes `gateCheckUseCase` | `src/verbs/state/read.mjs`, `src/state/{cursor,impact,priority-formula,frontier,graph-metrics,graph-adapter,dep-graph,graph-harness,drift-status}.mjs`, `src/setup/registrations.mjs` (5 rows), `packages/distribution/contracts/doctor-registry.v1.json`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, door yaml `footprint-write-scope-overlap-rule`, `execution-s-node-seam`, `scripts/verify-fanout-overlap.mjs`, bin cases list/show/ready/graph/stale/conflicts/recheck-blocked/schedule/triage/rollup, registry, contracts, vectors, `test/direct/fgos-read.test.mjs`, `test/cli/fgos-read*.test.mjs`, `test/cli/fgos-stale-orphaned-runs.test.mjs`, `test/state/{cursor,impact,priority-formula,frontier,graph-*,dep-graph,drift-status,show-list-move-consistency}.test.mjs`, setup-check tests of the 5 rows | Node -2 464 code, -~400 bin+registry+registrations | 10 routes | ready/order/what-if/stale-blocked/top-unblock -> `packages/work-item/rust` query tests, `backlog_door.rs`; overlap -> `packages/write-scope` tests; doctor rows -> behaviour removed | as T7A-4 + `cargo test -p fgos-distribution` (registry rows), `fgos authority check` | Node -2 860, tests -5 540 (two sessions) | revert |
| T7A-7 | Delete the Work store core and `rebuild` | T7A-3..6; knowledge registry moved off store.mjs/replay.mjs (p-ldv3buicjb, docs agent); runner agent's take/pick/unclaim/claim-port deleted (runtime-coordination callers); event-store agent repoints `test/event-store/{work-consumer,work-gate,v-auth-01,background-seal,staging-returns}.test.mjs` to another consumer; identity rebuild decided (Q6) | `src/state/{store,replay,work,status-fsm,work-event-store,consumer-event-gate,hot-lock,runtime-coordination,event-log}.mjs`, `src/verbs/events/{rebuild,context}.mjs`, `src/setup/doctor-bridge.mjs` (`initStore`/`doctorWorkView` lines), `src/report/{enduser-index-generate,decision-index}.mjs` (listWork use -> knowledge view / committed rows), scripts `{probe-storytelling-material,measure-verify-cost,knowledge-canary}.mjs`, `scripts/event-store/{settle-host-proof,store-increment-worker,v-spawn-bench}.mjs`, `test/cli/helpers/fgos-cli-harness.mjs` (Work fixtures), `test/state/{store,replay,work,fsm,hot-lock-*,runtime-coordination,backward-compat,state-cutover,state-tx-static,status-category,work-size-rigor,events-legacy-absence,domain-fields}.test.mjs`, consumers.v1.json, lock-registry, door yaml `read-and-clear-a-hot-mutex-record`, components.yaml, mutation census, `packages/work-state/rust/src/work_source.rs` + `apps/fgos/src/wiring/metrics_sources.rs` (state.json channels, Q6), baseline, changelog.d | Node -5 115 code; Rust -~300 (WorkSource state.json channels) | rebuild (or moved to `events`) | store/replay/fsm -> `fgos-work-item` fold_replay/transitions; hot record -> `packages/holder-lock/rust` hot_record tests; rest behaviour removed | `npm test`; `cargo test --workspace`; `fgos authority check`; `rg -n "src/state/" src bin scripts` only knowledge/domain leftovers | Node -5 400, tests -6 700 (two sessions: hot-lock+runtime-coordination+rebuild / store+replay+work+fsm) | revert; outside: `.fgos/cache/state.json`, `event-history.json`, `.fgos/runtime/claims/`, `locks/state.hot` left on disk, no format change |
| T7A-8 | Native `hook decision-question` | T7A-5 (last Node callers status-fsm/discovery/plan gone; else a twin) | new `packages/questions/rust/src/free_text.rs` (part labels, NFC, letter-boundary, per-stage required parts), `packages/questions/rust/tests/free_text.rs`, `apps/fgos/src/wiring/decision_question_hook.rs` (+ mod.rs, main.rs dispatch), `src/cli/command-registry.mjs` (`hook` native_subcommands + `decision-question`), route contracts, delete `src/state/decision-question.mjs`, `src/runner/hook.mjs` (its only in-process kind; coordinate with runner agent), `scripts/decision-question-hook.mjs`, `test/scripts/decision-question-hook.test.mjs`, `test/cli/hook-native-kinds.test.mjs`, `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json` if argv changes (it does not: `fgos hook decision-question`) | Node -159 (+~60 hook.mjs/script); Rust +~220, tests +~200 | `hook decision-question` becomes native | decision-question-hook.test -> `packages/questions/rust/tests/free_text.rs` + one wiring test in `apps/fgos/tests` | `cargo test -p fgos-questions free_text`; `cargo test -p fgos --test <hook wiring>`; `node --test test/cli/hook-native-kinds.test.mjs test/setup/agent-hooks.test.mjs` | Node -220, Rust +220, tests ±200 | revert; no outside state |
| T7A-9 | Domain registry: compile to script, loader to work-item | T7A-6, T7A-7; runner agent (prompt-templates, work-dispatch, claim-port), workflow agent (`workflow operations`), T8 owner for `domains/coding/harness/enrich-and-validate-contract.mjs` | `src/state/domain-compile.mjs` -> `scripts/build-domain-registry.mjs` (inline), `src/state/domain-registry.mjs` delete, doctor row `domain-registry-compiled` delete, `test/state/domain-registry*.test.mjs`, `test/util/domain-dirs.test.mjs`, `test/scripts/build-domain-registry.test.mjs` | Node -476 (script +~60) | - | compiled drift -> `test/scripts/build-domain-registry.test.mjs`; loader behaviour -> work-item `lib.rs` registry tests | `npm run build:domains -- --check`; `node --test test/scripts/build-domain-registry.test.mjs`; `cargo test -p fgos-work-item` | Node -420, tests -500 | revert |

Parallel groups (disjoint footprints): {T7A-1, T7A-2, T7A-3} first; T7A-4 -> T7A-5 -> T7A-6 serial (they share
`bin/fgos.mjs`, `command-registry.mjs`, route contracts and vectors); T7A-8 after T7A-5; T7A-7 last; T7A-9 after T7A-7.

**Resulting size.** Port: one job, `decision-question` (Node 159 -> Rust ~220 + tests). Everything else in scope is
deletion: about 11 600 Node code lines plus about 1 900 lines in `bin/fgos.mjs` cases and `command-registry.mjs`
entries, and about 22 500 Node test lines. Out-of-Work moves owned elsewhere: knowledge registry 929 (docs agent),
porting 236 (T7A-3), domain registry 476 (T7A-9), gate-plan files 514 (excluded).

**Gate plan (blockedBy) summary.** Files it leaves to me: everything in scope except `gate-bypass.mjs`,
`risk-keywords.mjs`, `classify.mjs`, `iron-law.mjs`, and the `gateCheckUseCase` part of `read.mjs`. Slices that
collide with its phase 05 footprint (`src/intake/**`, `src/state/{store,replay}.mjs`, `read.mjs`) and so must wait for
the owner to drop phase 05 (or for phase 05 to land): T7A-4, T7A-5 (`answer --approve`, `approved` field: phase 03/05),
T7A-6 (`read.mjs`), T7A-7 (`store.mjs`, `replay.mjs`). T7A-1, T7A-2 (except the gateway's `answer --approve`, phase 03),
T7A-3, T7A-8, T7A-9 do not touch its files. After T7A-4..7 and the runner agent's approve/merge deletion, its four
Node files lose their callers except `gate-check` (read.mjs) and `iron-law-gate` (runner): its Node half becomes pure
deletion.

## 5. Hard spots and questions

**Q1 (owner): decision 78.** Is decision 78 answered by ds-3in4yb5thk D24/D36 and `work-state/spec.md:110` ("deleted,
not ported"), so no council is needed? Recommendation: yes; the frame's storage core, lifecycle, questions and artifacts
have native owners (section 0). Default: yes.

**Q2 (owner/planner): who deletes.** Sets B (phase 8, 9), C (phase 7) and the gate plan (phase 05, Work parts of 03/07)
each own part of this deletion, all parked or draft. Options: (a) HARDEN T7 absorbs the deletions and those plans keep
only their new-build parts (set B: seam and chaining; set C: Rust pull order; gate: Rust gate door); (b) HARDEN waits
for them. Recommendation (a): set B phase 8 waits on phases 6-7 (the seam), which wait on design work, while the
Work engine it deletes is already frozen. The harvest set B asked for (phase 2, `reports/harvest-work-layer.md`, not
written) can read git history after deletion. Default: (a).

**Q3 (owner): coding-domain Work lifecycle skills.** `fgos-routing`, `fgos-coding-{driving,discovering,exploring,planning,
validating,implement,knowledge,shaping}`, `fgos-clarifying` (submit), `fgos-fanout` (schedule, stale) drive the frozen
store (~150 command lines). Retire them (the lead/plan/backlog path replaced them) or rewrite onto `backlog` +
`questions`? This is T8/domain-owner work and the biggest unknown in T7A-1's size.

**Q4 (owner): porting store.** `forgent/state/porting-store` is a package export used by the distill skill and by an
external project, forgent-workshop (distillery spec :160), so it is mission #1 code. Options: (a) fold porting rows into
the item record (`backlog` with a `distill` domain's b/c statuses; fits the "flexible storage core" frame, but the
door renders rows into `plans/backlog/`, which porting rows must not reach); (b) distill.mjs keeps its own transition
table and writes `porting-log.md` as the only truth (its own template already calls the log "Nguồn sự thật duy
nhất"), dropping the `project:porting` stream; (c) a new native verb (bigger, against RUL104). Recommendation (b).

**Q5 (owner, ds-64l3h22msc): gateway and dashboard.** Rebind the MCP/HTTP Work endpoints to `backlog`/`questions`, or
delete them with Work. The gateway discussion is open; T7A-2 waits.

**Q6 (event-store/metrics owners): readers of Work-written files after deletion.**
- `packages/work-state/rust/src/work_source.rs:86-131,332` reads `.fgos/cache/state.json` (the Node fold, `VIEW_SCHEMA_VERSION`)
  and `.fgos/runtime/claims/` for `fgos metrics outcomes|entropy|coverage|snapshot`. After T7A-7 nothing refreshes them.
  Choose: retire those channels, or read only the immutable `work.*` event history (`event_reader.rs` already does).
- `fgos rebuild` refolds work, porting and identity (`src/identity/directory-store.mjs`). After T7A-3/7 only identity
  remains: native `events rebuild` (event-store owner) or the identity agent's own door.

**Cross-layer couplings (a file elsewhere still imports my scope):**
- Knowledge registry rides the Work store: `doc.*`, `topic.*`, `capture.handoff` events live in the Work `project`
  stream (`packages/work-state/contracts/event-streams.v1.json`), written by `store.mjs:1970-2034`, folded in
  `replay.mjs:706-722` via `knowledge-registry.mjs`; readers `src/report/{knowledge-lints,knowledge-resolver,
  enduser-index-generate,decision-index}.mjs`, verbs `topic`, `doc`, `knowledge`, `compound`. No Rust owner
  (packages/documentation has locate/index only). T7A-7 is blocked until it moves (p-ldv3buicjb). A port must read
  the existing events byte-compatibly and keep the type names; `capture.handoff` validates `requestId` against
  `view.work` (knowledge-registry.mjs:877), so that check must change to a backlog row id.
- `decision-index` reads `listWork().decisions` (decision events, sealOnWrite); after `decision` retires it must use the
  committed rows only.
- `read.mjs` `workflowUseCase` serves `fgos workflow operations` (workflow agent); `gateCheckUseCase` serves `gate-check`
  (gate plan).
- `domain-registry.mjs` has 25 importers, most in `src/runner/**`; `domains/coding/harness/enrich-and-validate-contract.mjs`.
- `src/runner/hook.mjs` exists only for the `decision-question` kind.
- `envelope.mjs` is the host's Node envelope (bin, fgos-runner): host agent.
- Event-store Node tests use Work as their consumer fixture (5 files under `test/event-store/`).
- `test/cli/helpers/fgos-cli-harness.mjs` (1 176 lines) builds Work fixtures for 45 CLI test files, some outside Work
  (knowledge verbs, setup checks via `test/setup/helpers/setup-checks-harness.mjs`, `test/portfolio/work-questions.test.mjs`,
  `test/session-host/head-list.test.mjs`, `test/identity/mint-door.test.mjs`).

**State formats a Rust side must stay compatible with (no port writes Work events, so these are read or left alone):**
- Event Store `project` stream types of `packages/work-state/contracts/event-streams.v1.json` (work.*, decision, goal.focus,
  topic.*, doc.*, capture.handoff, executor.dispatch): must stay registered forever (`packages/event-store/rust/src/registry.rs`
  validates historical types on open, build.rs embeds consumers.v1.json). Only `cachePath`/`rebuildModule` go.
- `project:porting` stream (`porting-event-streams.v1.json`) and `.fgos/cache/porting-state.json`.
- `.fgos/cache/state.json` (Work view), `.fgos/cache/event-history.json` (checkpoint, `FGOS_FILE.EVENT_HISTORY`; check
  whether the Rust event-store writes the same file before deleting its Node writer), `.fgos/runtime/claims/<id>`,
  `<fgosDir>/locks/state.hot` (`packages/holder-lock/contracts/hot-lock.v1.json`; Rust `hot_record.rs` reads/clears it).

**Mission #1 risk.** Projects outside this repo run fgOS (AGENTS.md mission boundary). Any that still keep Work items
lose the Work verbs. Their events stay readable (`fgos events export`). The one-time import used here (phase 13,
`reports/phase-13-load.py`, a Python script) is not a shipped door. Ask whether to ship a native one-time importer
(Work open items -> `backlog add` as `parked`) before T7A-4, or to announce the removal in `changelog.d/` only.
`scripts/ci-external-consumer.sh:261` smoke-tests `fgos ready`; it must move in T7A-1.
