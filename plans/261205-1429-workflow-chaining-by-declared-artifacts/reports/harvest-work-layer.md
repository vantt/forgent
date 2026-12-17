# Harvest of the deleted Work layer (DB8, phase 2)

Written 2026-12-16 by the planner, from git history only. The Work engine was deleted by HNR under D-ADR0093 ("delete
Work, port none"). The owner chose option A for this harvest on 2026-12-16 (in chat). Option A means:

- every behaviour gets one disposition;
- a behaviour that fits as data in the six workflows is carried there by a named phase;
- a behaviour that would need new code is listed as an idea and is not built (RUL104).

## Sources

Each module was read at the parent of the commit that deleted it (`git show <commit>^:<path>`). The commit's retired
tests (`git show --stat --diff-filter=D <commit>`) were used to confirm the behaviours.

| Module | Lines | Deleting commit (land point) |
|---|---|---|
| `src/runner/loop.mjs` (with `recovery.mjs`, `root-affinity.mjs`, `write-queue.mjs`, `frozen-judge.mjs`) | 1743 | `6943966d04` 5d (main) |
| `bin/fgos-runner.mjs` | 159 | `6943966d04` 5d (main) |
| `src/runner/fanout-batch.mjs` | 213 | `6943966d04` 5d (main) |
| `src/runner/operation-choice.mjs` | 2463 | `471aa547aa` 5g (main) |
| `src/intake/discovery.mjs` (the `fgos discover` engine) | 588 | `471aa547aa` 5g (main) |
| `src/verbs/state/step.mjs` (Work branches of `fgos step`/`discover`/`plan`) | 92 | `471aa547aa` 5g (main) |
| `src/state/retro-pool.mjs`, `src/state/cleanup-pool.mjs` | 48, 62 | `0cc9002e66` 5h (main) |
| `src/state/discover-pool.mjs`, `src/state/plan-pool.mjs` | 112, 63 | `0ba83e898c` sweep after 5g/5h (main) |
| `src/runner/work-dispatch.mjs`, `src/runner/anti-loop.mjs` | 488, 256 | `c59e306753` 5m (LP2) |
| `src/state/step-fsm.mjs`, `src/state/store.mjs` (old store core) | 81, 1749 | `c59e306753` 5m (LP2) |
| `src/state/domain-registry.mjs` (step and operation lookup the engine read) | 399 | `bebe5a70f5` 5n (LP2) |

**Retired tests that pinned these behaviours:**

- `test/runner/loop/*.test.mjs` (startup reap, discovery capture and dispatch, driver steps, validate-plan staleness,
  verify retry and breaker)
- `test/e2e/runner-loop.test.mjs`
- `test/runner/fanout-batch-runner-commit.test.mjs`
- `test/runner/operation-choice.test.mjs` (5119 lines)
- `test/intake/discovery.test.mjs`
- `test/direct/fgos-step.test.mjs`
- `test/state/{cleanup,retro,discover,plan}-pool.test.mjs`
- `test/runner/{anti-loop,spawn-worker,work-unit-for,prompt-templates}.test.mjs`
- `test/state/frontier.test.mjs`

**How to read the table.** A source is written `<file>:<line>` at the deleting commit's parent: `L` is
`src/runner/loop.mjs`, `OC` is `src/runner/operation-choice.mjs`, `D` is `src/intake/discovery.mjs`, `WD` is
`src/runner/work-dispatch.mjs`, `AL` is `src/runner/anti-loop.mjs`, and `ST` is `src/state/store.mjs`. Other files
are named in full.

The dispositions are:

- **present**: the behaviour lives in today's code, at the path cited.
- **carry**: the behaviour is carried as data by a phase of this plan.
- **idea**: the behaviour would need new code; see "Ideas for the owner".
- **dropped**: the behaviour is gone on purpose; the reason is given.

## Behaviours

### Runner loop and its CLI

| # | Behaviour | Source | Disposition | Where now / why |
|---|---|---|---|---|
| 1 | One sequential runner pass: reap, pick the frontier head, dispatch a headless worker on its own branch, goal-check, write the outcome. `--once` drains once; `--watch` re-derives the frontier on each commit. | `bin/fgos-runner.mjs:1-12`, `L:1280`, `L:1694` | present | The supervisor keeper and watcher do the scheduling (`packages/supervision/rust/src/keeper.rs`, `watcher.rs`). Units run on the case engine (`fgos workflow start`). |
| 2 | Only one runner per repository: a second one answers `busy` (exit 6) and leaves. | `L:134`, `L:212`, `L:1295` | dropped | There is no loop process any more. The keeper's wake and the holder-lock registry serialise their own work. |
| 3 | The runner, not the worker, re-runs the item's `verify` in the worktree, and never trusts the worker's own report (goal-check). | `L:1-7`, `L:912`, `L:1035` | present | A unit's `verify` (`packages/workflow/rust/src/definition/validate.rs:297`); the `verify-receipt` guard (`definition/guide.rs:17`, admission refusals `receipt-missing`/`receipt-stale`, `admission/rules.rs:28`). |
| 4 | Every state write goes through the store's one door with an expected status (CAS). A conflict on the runner's own write halts the runner; it never overwrites and never retries. | `L:9-16` | present | Work-item door `--base` CAS (`packages/work-item`, `backlog-door.v1.json`); the case ledger's advance lock (`packages/workflow/rust/src/lock.rs`). |
| 5 | Each attempt gets a fresh worktree reset to the item's dispatch baseline, so a retry never builds on a failed attempt's debris. The branch `fgw/<id>` survives teardown. | `L:17-29`, `L:860` | present | Each unit run has its own worktree and base (`packages/execution/engine/src/unit_run/`). |
| 6 | A round whose runner commit failed, or that stopped over its own partial writes, keeps its worktree, and the next attempt resumes the same unit run. | `L:243-285`, `L:1090`, `L:1453` | present | `--resume` on the run and workflow verbs (`command-manifest.json`). |
| 7 | Worker output goes to the console tail and to `.fgos/logs/`, never to a tracked path. The item log names the unit run as soon as it exists. | `L:30-46`, `L:1020` | present | The unit run's `stdout.log` and capture under the runs root (`packages/execution/engine/src/unit_run/`). |
| 8 | Startup reap of leftover `fgw/` branches: re-check their attestation and goal; clean up merged branches; keep a branch that a still-needed child depends on. | `L:341-510` | present | The land door removes a landed worktree; `fgos worktree remove --delivered-to` refuses undelivered work (standing cleanup rule). |
| 9 | A recovery matrix maps each error class to retry, park or halt (`resolveAction`). | `L:1124`, `recovery.mjs` | present | Unit-run outcomes and run-result attribution (`packages/execution/rust/src/run_result/attribution.rs`); a case parks at a gate (`gate.park`, `packages/workflow/rust/src/records.rs`). |
| 10 | Every park or halt stamps a friction record with a five-layer attribution table. | `L:106-120`, `L:1172` | dropped | Agents record friction themselves through `fgos friction record --layer` (rule record-friction-and-metrics). Automatic stamping had no consumer after the loop went. |
| 11 | Parallel waves of up to 4 roots × 4 leaves, with root affinity so that each root stays with one owner. | `L:148`, `L:187`, `L:553`, `L:1620` | dropped | Belongs to set C, which decides which items are pulled, how many, and where (`261205-2218`); capacity lives in supervision lanes. |
| 12 | A worker may print `fgos-discovered` blocks. The runner reads them once per dispatch, caps them, dedupes them by source item and lowercased title, sanitises titles before logging, and creates `discoveredFrom` items with no special trust (RUL45). | `L:613`, `L:705`, `L:731-800`, `L:1212`, `L:1394` | carry + idea | Carry: phase 3 declares `output: [{ items: discoveredFrom }]` on `discover.yaml` and `deliver.yaml` (DB7). Idea 1: the capture itself needs code. |
| 13 | A worker's `fgos-verdict` block (clear/unclear plus a proposed classification) drives the item's discovery outcome. | `L:645`, `L:1418` | carry | Phase 3: `discover.yaml` puts out a discussion that is `settled` (clear) or `open` (unclear). Phase 4: the `discussion:settled` and `discussion:open` rows route it. The artifact's status replaces the stdout parse. |
| 14 | A wave of each pass skips any item over its visit cap: 3 visits since the last human event. | `AL:32`, `AL:105-164`, `L:1560`, `L:1605` | carry | Phase 1 adds `runner.maxRounds`; phase 3 sets it per workflow (planner 1, as `sources::Discussions` did); phase 5 copies it into the record's `needs.maxRounds`, which the keeper already enforces (`keeper.rs:108`, `keeper.rs:228`). |
| 15 | A breaker halts after 3 consecutive goal-check misses on one item. | `AL:80`, `AL:234`, `L:1039`, `L:1080`, `L:1125` | dropped | The goal-check loop is gone. A case is bounded by its frame (`dispatches`, `deviationsBeforeAsk`, `fallbackPerSeat`; `packages/workflow/rust/src/projection.rs:521-551`) and by the reviewed pattern's `maxRounds`. |
| 16 | The event store is maintained (sealed, compacted) between passes. | `L:1707` | present | The event-store crate's own maintenance (`packages/event-store`). |

### Operation choice (Work-driven stage operations)

| # | Behaviour | Source | Disposition | Where now / why |
|---|---|---|---|---|
| 17 | At each step, either the primary stage owner runs or a secondary operation is chosen from the step's legal operations; a human-only operation is never dispatched. | `OC:703-1079` | carry | Phase 3: the `decisions` (`should`, `mayInstead`) of the six workflows; `platform:human-only-op` is already a platform guard (`definition/guide.rs:25`). |
| 18 | A result recorded with inline provenance never drives an advance (ADR-007 §3). | `OC:703-760` | present | Admission takes only proposals and receipts recorded in the case ledger (`packages/workflow/rust/src/admission/`). |
| 19 | Validation is due only once a `plan.md` exists and carries constraints. | `OC:42`, `OC:70` | present | The plan contract and its checker (`scripts/plan-contract-check.mjs`) run before `ready`. |
| 20 | A validate-plan verdict is pinned to the digest of the `plan.md` it judged; a later edit makes the verdict stale. | `OC:103-127`, `OC:128` | idea | Idea 3. Today `plan_guard.rs` keeps the footprint, host and claim lines of a running plan, but not the rest of its body. |
| 21 | A validate-plan claim counts only if it has a reality gate and a feasibility matrix covering every medium+ risk of the plan, each backed by a citation. | `OC:1139-1390` | carry + idea | Carry: phase 3 adds an `unenforced` row to `plan.yaml` naming the `validate-plan` task spec's required report (`domains/coding/task-specs/validate-plan.md:11-14`). Idea 2: the mechanical check. |
| 22 | A review-item claim must cite a resolvable candidate diff and a verify result (`evidence:candidate-diff`/`diff:`, `evidence:verify-*`/`verify:`); candidate refs are derived from the item's branch. | `OC:476-700`, `OC:1406-1482` | carry + idea | Carry: phase 3 adds an `unenforced` row to `deliver.yaml` naming the `review-item` task spec's `evidenceRefs` shape (`domains/coding/task-specs/review-item.md:14`). Idea 2: the mechanical check. |
| 23 | A read-only operation that left writes is a failure, not a pass. | `OC:1760` | present | Activity `effects: none` plus write-scope isolation and confinement (`must` row `no-writes-outside-unit`; the `platform:confinement` guard). |
| 24 | The report text is read from the first non-empty of report, `stdout.log` and claim summary; evidence is located by the run directory the runner owns, never by result fields a worker could write. | `OC:1483-1700` | present | Run-result claim and attribution (`packages/execution/rust/src/run_result/claim.rs`, `attribution.rs`). |
| 25 | The chosen operation runs as a Unit, and its RunResult is consumed conservatively. | `OC:1781`, `OC:2257` | present | `fgos workflow start`/`advance` with admission over receipts (`apps/fgos/src/wiring/workflow_start.rs`, `workflow_advance.rs`). |

### Work dispatch and fan-out

| # | Behaviour | Source | Disposition | Where now / why |
|---|---|---|---|---|
| 26 | The worker's agent type and prompt come from the step's task-spec header; a coding step's prompt points at its skill (RUL44/RUL52). | `WD:60`, `WD:110`, RUL52 | carry | Phase 3: each role workflow's single step names the head skill, and each case step names its task spec; the assignment builder renders it (`packages/execution/engine/src/assignment/builder.rs`). |
| 27 | Unit rigor: the operation's rigor first, the item's `rigor` only raises it, and `risk: heavy` reads as `high` when no rigor is declared. | `WD:315-358` | present | The frame's `rigorFloor` and admission's floor (`definition/guide.rs` `RIGOR_ORDER`, `admission/rules.rs`). |
| 28 | Only safe repo-relative refs enter a Unit; `unit-run:` and `gate-answer:` forms never come from an item's editable refs. | `WD:358-420` | present | Unit validation (`packages/workflow/rust/src/definition/units.rs`) and the execution checks (`packages/execution/rust/src/runner_check.rs`). |
| 29 | The Unit run commits only declared writes; the worker never commits. | `WD:110-273`, `fanout-batch-runner-commit.test.mjs` | present | Unit-run runner commit (`packages/execution/engine/src/unit_run/mod.rs`, `packages/execution/rust/src/checks.rs`). |
| 30 | Fan-out: one Unit run per picked candidate, with the failure isolated to that candidate; a failed candidate is returned `blocked`, never left claimed. | `src/runner/fanout-batch.mjs:20-36` | present | `fgos workflow start --units <file>` runs one unit per entry with failures isolated per unit; nothing is claimed in the old store. |
| 31 | The `fgos` binary used is the project's own host, never another checkout's. | `src/runner/fanout-batch.mjs:12` | present | Host resolution through the activation manifest (rule legacy-node-cli-boundary). |

### Discovery engine and the step verbs

| # | Behaviour | Source | Disposition | Where now / why |
|---|---|---|---|---|
| 32 | One verdict-driven verb walks `clarify → discovery → exploring → planning`, choosing the edge by the item's stage. | `D:1-60`, `D:159` | carry | Phase 4: route rows `item:init → coding/discover`, `discussion:open → coding/shape`, `discussion:settled → coding/plan`. |
| 33 | `fgos discover`/`fgos plan` use cases accept a caller verdict for one item. | `src/verbs/state/step.mjs:8`, `:34` | carry | Phase 3: `discover.yaml` (runner `case`) and `plan.yaml` (runner role `planner`) are the doors; the verdict is the artifact status. |
| 34 | A worker-proposed classification patch is checked against the vocabulary: a bad value from stdout is logged and dropped, and a bad typed flag is refused before anything is written. | `D:204-300` | present | The work-item door checks classification on every write (`check_classification`, `packages/work-item/rust/src/render/item.rs:355`); classification is set at `fgos backlog add`. |
| 35 | `verify` is never set by an agent directly: a placeholder is used until a research pass fills it (`FALLBACK_VERIFY`, `hasRealVerify`). | `D:88-122` | dropped | Items no longer carry `verify`; checks live in a plan's acceptance criteria and the units' `verify`, which a person or planner writes and the validator reviews. |
| 36 | The context gate: a `CONTEXT.md` is accepted through the human gate over the paths the item will write. | `D:305` | present | The human gate door (`fgos gate`, `packages/human-gate`); in the new chain the settled discussion is the accepted decision record. |

### Pools

| # | Behaviour | Source | Disposition | Where now / why |
|---|---|---|---|---|
| 37 | Pick the next item in clarify, discovery or exploring for a discover session. | `src/state/discover-pool.mjs:98` | dropped | Ordering and picking belong to set C (preparation pull); the seam emits a record for every item. |
| 38 | Pick the next item for a planning session. | `src/state/plan-pool.mjs:50` | dropped | Set C. |
| 39 | Pick the next item at `retrospective` for compound-learn synthesis. | `src/state/retro-pool.mjs:33` | carry | Phase 4: route row `plan:done → coding/retro`; phase 3: `retro.yaml` runs `fgos-coding-knowledge` compound-learn. |
| 40 | Cleanup waits a TTL after release (`ttlDays`, `leafTtlDays`). | `src/state/cleanup-pool.mjs:1-45` | dropped | The module's own header calls the TTL "a scheduling optimization, not a correctness guard"; cleanup now acts only on delivered refs (`fgos worktree remove --delivered-to`). |
| 41 | Deps-and-lineage readiness, and impact ranking of the frontier. | `ST:1622`, `frontier.mjs` | dropped | Set C (B9 second half). |

### Step machine and the old store core

| # | Behaviour | Source | Disposition | Where now / why |
|---|---|---|---|---|
| 42 | A step move is legal only along the workflow's `transitions`, with `expectedStep` CAS. | `src/state/step-fsm.mjs:42`, `ST:1288` | present | The work-item record derives the stage and refuses a hand-written one (`packages/work-item/rust/src/model/stage.rs` `reject_hand_written`); a case advances only through admission. |
| 43 | The store is one mutation door: a consumer gate catches up before locking, then acknowledges one staged event batch. | `ST:1-23`, `ST:461` | present | Work-item door on the Event Store (D-ADR0087). |
| 44 | An item cannot reach `delivered` while an acceptance clause has no evidence. | `ST:293` | present | Rule ready-plan-runs-unattended: a plan is `done` only when every merge-provable `[core]` criterion has evidence; checked at integration. |
| 45 | A `risk: heavy` item cannot reach `delivered` without a `plan.md` risk map. | `ST:330` | present | The plan contract requires a "Risks and rollback" section (`scripts/plan-contract-check.mjs`); `riskPaths` human gate. |
| 46 | Ask-and-answer on an item (awaiting). | `ST:1216`, `ST:1270` | present | The owner-question store (`packages/questions`, `fgos questions`). |
| 47 | Discovery and decision records on an item. | `ST:1464`, `ST:1501` | present | Discussion D-IDs, spec decision history and `fgos decision-index`. |
| 48 | Knowledge registry events (topics, docs, captures). | `ST:1676-1749` | present | The documentation crate (`packages/documentation/rust/src/knowledge`, HNR 5k). |
| 49 | Claims and their settlement. | `ST:920` | present | `fgos backlog claim` refs on origin (`packages/work-item/rust/src/lib.rs` `ClaimRef`). |
| 50 | Agent call records (`recordCall`, `recordCallReturn`). | `ST:1383`, `ST:1436` | dropped | No caller after the Work verbs went (D-ADR0093); run and session facts live in the run-supervisor and observe records. |
| 51 | Rebuild the view from the store. | `ST:1656` | dropped | Deleted with `fgos rebuild` (5m); the work-item view rebuilds itself from its own stream. |

## Carry-as-data rows, by phase

| Row | Phase | What the phase writes |
|---|---|---|
| 14 | 1 | `runner.maxRounds` (optional, non-negative integer) in the head key `runner` |
| 12 | 3 | `output` of `discover.yaml` and `deliver.yaml` includes `{ items: discoveredFrom }` (DB7) |
| 13 | 3 | `discover.yaml` output: discussion `settled` (clear verdict) or `open` (owner needed) |
| 14 | 3 | `runner.maxRounds: 1` on `plan.yaml` (as `sources::Discussions` did), and on `shape.yaml`; `deliver.yaml` leaves it unset (the `plans` source and admission keep one lead per plan) |
| 17 | 3 | the `decisions` of the six workflows carry `feature.yaml`'s `should`/`mayInstead` rows at the matching milestones |
| 21 | 3 | `plan.yaml` `unenforced`: `{ id: validate-report-shape, becomes: the receipt verdict of validate-plan, note: reality gate and a feasibility matrix for every medium+ risk, per task-specs/validate-plan.md }` |
| 22 | 3 | `deliver.yaml` `unenforced`: `{ id: review-cites-diff-and-verify, becomes: the receipt verdict of review-item, note: evidenceRefs name a candidate diff and a verify result, per task-specs/review-item.md }` |
| 26 | 3 | each role workflow's single step names the head skill; each case step names its task spec |
| 33 | 3 | `discover.yaml` runner `case`, `plan.yaml` runner role `planner` |
| 39 | 3 | `retro.yaml` runs `fgos-coding-knowledge` compound-learn |
| 13, 32 | 4 | rows `item:init → coding/discover`, `discussion:open → coding/shape`, `discussion:settled → coding/plan` |
| 39 | 4 | row `plan:done → coding/retro` (`mayInstead: [coding/cleanup, none]`) |
| 14 | 5 | the selector copies `runner.maxRounds` into the record's `needs.maxRounds` |

## Ideas for the owner (need new code; not built, RUL104)

1. **Capture worker-discovered work again (RUL45).**
   - Problem: no code reads `fgos-discovered` blocks any more. Work a worker finds is lost unless someone runs
     `fgos backlog add` by hand.
   - Evidence: the always-loaded rule untrusted-input still names RUL45 as the standing rule. Contract CTR003
     (`packages/component-authority/model/contracts.yaml:31`) still says "RUNNER đọc và tự tạo item
     `discoveredFrom`". `rg fgos-discovered` finds no code. So two live documents describe a channel that is gone.
   - Benefit: work found by workers enters the backlog with `discoveredFrom` (DB7), capped, deduped and untrusted,
     ready for set C's pull.
   - Size: one parser in run-result settle, plus a `backlog add` through the work-item door (about 1 session).
   - If not built, CTR003 and the untrusted-input text should be corrected; that is a doc fix this plan can make in
     phase 7 if the owner prefers.
2. **A mechanical evidence check on review and validate claims.**
   - Problem: a review-item or validate-plan receipt passes whatever its prose says. The required shape (diff plus
     verify refs; reality gate plus a feasibility matrix per medium+ risk) is only task-spec text.
   - Evidence: `OC:1139-1482` held these checks, `test/runner/operation-choice.test.mjs` pinned them, and both were
     deleted with no Rust successor (`rg candidate-diff` finds only the task spec).
   - Benefit: thin or uncited receipts are refused at admission, not found later.
   - Size: one check under the `verify-receipt` guard (about 1-2 sessions).
3. **Re-validate a plan edited after validation.**
   - Problem: a `ready` plan's body can change after the planner validated it, and nothing notices.
   - Evidence: `OC:103-127` pinned the verdict to the `plan.md` digest; `plan_guard.rs` guards only the footprint,
     host, marker and claim lines.
   - Benefit: a lead never runs a plan that differs from the one that was validated.
   - Size: a digest on the `ready` write plus a check at admission (about 1 session).

## Counts

Each of the 51 rows has exactly one disposition.

| Disposition | Rows | Count |
|---|---|---|
| present | 1, 3-9, 16, 18, 19, 23-25, 27-31, 34, 36, 42-49 | 29 |
| carry (as data, in this plan) | 13, 14, 17, 26, 32, 33, 39 | 7 |
| carry + idea (data now; the mechanical part is an idea) | 12, 21, 22 | 3 |
| idea only | 20 | 1 |
| dropped | 2, 10, 11, 15, 35, 37, 38, 40, 41, 50, 51 | 11 |
| **total** | | **51** |

There are 3 ideas for the owner. They cover rows 12, 20, 21 and 22.
