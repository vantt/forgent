# Layering Measurement After Phase 6

Refresh: `FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs`. Phase 5 counts come from `measure-layerings.md`. The `count after` column is left for the lead to fill from that run (this sandbox cannot run the test; the same rule functions were run over the model through `fgos authority model --json`, and every row below measured 0 except `domain-scope`, see its section).

## Counts by layering and rule

| Layering | Rule kind | Variant | Phase-5 count | Count after |
|---|---|---|---:|---:|
| `hexagon` | `order-downward` | as declared | 238 | |
| `hexagon` | `order-downward` | after re-rank | 229 | |
| `hexagon` | `port-wiring` | as declared | 483 | |
| `hexagon` | `port-wiring` | after re-rank | 479 | |
| `stack` | `order-downward` | as declared | 13 | |
| `orchestration-ring` | `order-downward` | as declared | 48 | |
| `domain-scope` | `isolation` | as declared | 1 | |
| model coverage | unowned files | as declared | 480 | |

Hexagon exception lines: 114 new `hexagon:` lines on exception entries (91 before, 205 after), under the 150 stop line. 59 of the 166 file or directory entries listed below were already in the model (their value changed); the other 107 are new entries.

## How resolved: `hexagon`

### Model fixes (data errors)

| Group | Fix |
|---|---|
| `durable-file` (kernel, 5 sources) | component default `kernel` to `infra`: the crate writes files durably, so it is an adapter |
| `domain-components`, `coding-domain`, `group-thinking` | component default `domain` to `use-case`: the rows hold workflows and doctrine that call kernel and infra, not pure rules |
| `git`, `holder-lock`, `process`, `herdr-transport` | already `infra` as declared; the measured as-declared count only dropped for `durable-file` and the three domain rows (238 to 229, 483 to 479) |

### Named exceptions (real violations)

A file that imports both inner logic and infra adapters directly, with no port between them, can only stand at `entry` (the one place that wires adapters); a kernel, domain or use-case file that does I/O or is imported by adapters stands at `infra`. Each exception line carries a reason; components that mix roles and are not split name a backlog row to be opened (listed in the summary of phase 6 and in the phase 9 input below). Directory lines cover every file under them.

| Component | Lines | New | Changed existing | Paths (value) |
|---|---:|---:|---:|---|
| `event-store` | 27 | 22 | 5 | `packages/event-store/rust/src/append.rs` (entry), `packages/event-store/rust/src/checkpoint.rs` (entry), `packages/event-store/rust/src/cursor.rs` (entry), `packages/event-store/rust/src/diagnostics.rs` (entry), `packages/event-store/rust/src/export.rs` (entry), `packages/event-store/rust/src/fence.rs` (entry), `packages/event-store/rust/src/fsio.rs` (entry), `packages/event-store/rust/src/legacy_import.rs` (entry), `packages/event-store/rust/src/lib.rs` (entry), `packages/event-store/rust/src/lifecycle.rs` (entry), `packages/event-store/rust/src/locks.rs` (entry), `packages/event-store/rust/src/open_read.rs` (entry), `packages/event-store/rust/src/order.rs` (entry), `packages/event-store/rust/src/promote.rs` (entry), `packages/event-store/rust/src/publish.rs` (entry), `packages/event-store/rust/src/read.rs` (entry), `packages/event-store/rust/src/receipt.rs` (entry), `packages/event-store/rust/src/reconcile.rs` (entry), `packages/event-store/rust/src/refs.rs` (entry), `packages/event-store/rust/src/refspec.rs` (entry), `packages/event-store/rust/src/rotate.rs` (entry), `packages/event-store/rust/src/seal.rs` (entry), `packages/event-store/rust/src/sync.rs` (entry), `packages/event-store/rust/src/walk.rs` (entry), `src/event-store/config.mjs` (infra), `src/event-store/consumers.mjs` (infra), `src/event-store/seal-coalescing.mjs` (infra) |
| `work-state` | 27 | 13 | 14 | `src/intake/classify.mjs` (entry), `src/intake/discovery.mjs` (entry), `src/intake/plan.mjs` (entry), `src/state/cleanup-harness.mjs` (entry), `src/state/cleanup-pool.mjs` (entry), `src/state/cursor.mjs` (entry), `src/state/dep-graph.mjs` (entry), `src/state/discover-pool.mjs` (entry), `src/state/domain-registry.mjs` (entry), `src/state/drift-status.mjs` (entry), `src/state/frontier.mjs` (entry), `src/state/gate-bypass.mjs` (entry), `src/state/graph-adapter.mjs` (entry), `src/state/graph-harness.mjs` (entry), `src/state/graph-metrics.mjs` (entry), `src/state/handoff.mjs` (entry), `src/state/impact.mjs` (entry), `src/state/plan-pool.mjs` (entry), `src/state/porting-store.mjs` (entry), `src/state/replay.mjs` (entry), `src/state/runtime-coordination.mjs` (entry), `src/state/status-fsm.mjs` (entry), `src/state/step-fsm.mjs` (entry), `src/state/store.mjs` (entry), `src/state/work-event-store.mjs` (entry), `src/state/work.mjs` (entry), `packages/work-state/rust/src/lib.rs` (entry) |
| `runner` | 22 | 14 | 8 | `src/runner/agent-definitions.mjs` (entry), `src/runner/agent-roster.mjs` (entry), `src/runner/attestation-guard.mjs` (entry), `src/runner/claim-liveness.mjs` (entry), `src/runner/claim-port.mjs` (entry), `src/runner/fanout-batch.mjs` (entry), `src/runner/goal-check.mjs` (infra), `src/runner/iron-law-gate.mjs` (entry), `src/runner/loop.mjs` (entry), `src/runner/main-checkout-activity.mjs` (infra), `src/runner/main-checkout-reset-guard.mjs` (entry), `src/runner/merge.mjs` (entry), `src/runner/operation-choice.mjs` (entry), `src/runner/promote-engine.mjs` (entry), `src/runner/promote-preflight.mjs` (infra), `src/runner/prompt-templates.mjs` (entry), `src/runner/repo-locks.mjs` (infra), `src/runner/root-affinity.mjs` (entry), `src/runner/stray-writes.mjs` (infra), `src/runner/work-compat.mjs` (entry), `src/runner/work-dispatch.mjs` (entry), `src/runner/worker-log.mjs` (infra) |
| `identity` | 15 | 14 | 1 | `packages/identity/rust/src/attempt.rs` (entry), `packages/identity/rust/src/current.rs` (entry), `packages/identity/rust/src/directory.rs` (entry), `packages/identity/rust/src/lib.rs` (entry), `packages/identity/rust/src/machine.rs` (entry), `packages/identity/rust/src/mint.rs` (entry), `packages/identity/rust/src/pins.rs` (entry), `packages/identity/rust/src/project.rs` (entry), `packages/identity/rust/src/provider.rs` (entry), `packages/identity/rust/src/refusal.rs` (entry), `packages/identity/rust/src/resolve.rs` (entry), `packages/identity/rust/src/session.rs` (entry), `packages/identity/rust/src/shared.rs` (entry), `packages/identity/rust/src/signing.rs` (entry), `src/identity/directory-store.mjs` (infra) |
| `platform-foundations` | 13 | 12 | 1 | `src/util/capped-jsonl-log.mjs` (infra), `src/util/domain-compile.mjs` (entry), `src/util/fgos-file-registry.mjs` (infra), `src/util/git-paths.mjs` (infra), `src/util/host-bin-path.mjs` (infra), `src/util/identity-mint.mjs` (infra), `src/util/payload-root.mjs` (infra), `src/util/refuse-symlink.mjs` (infra), `src/util/session-identity.mjs` (infra), `src/util/spawn-detached-fgos.mjs` (infra), `src/util/store-error.mjs` (infra), `src/util/unique-tmp-tag.mjs` (infra), `src/util/yaml.mjs` (infra) |
| `workflow` | 12 | 4 | 8 | `src/workflow/admission-peer.mjs` (infra), `src/workflow/case-start.mjs` (entry), `src/workflow/case-verbs.mjs` (entry), `src/workflow/checked.mjs` (entry), `src/workflow/definition.mjs` (entry), `src/workflow/guide-schema.mjs` (infra), `src/workflow/index.mjs` (entry), `src/workflow/loader.mjs` (entry), `src/workflow/propose.mjs` (entry), `src/workflow/runner.mjs` (entry), `src/workflow/seats.mjs` (entry), `src/workflow/units-source.mjs` (entry) |
| `packaging-distribution` | 8 | 2 | 6 | `packages/distribution/rust/src/lib.rs` (entry), `src/setup/blind-steps-proven-pools.mjs` (entry), `src/setup/checks.mjs` (entry), `src/setup/doctor-bridge.mjs` (entry), `src/setup/registrations.mjs` (entry), `src/setup/seat-binding-checks.mjs` (entry), `src/setup/skill-wrappers.mjs` (entry), `src/setup/workflow-catalog-reader.mjs` (entry) |
| `session-host` | 6 | 1 | 5 | `src/session-host/head-grants.mjs` (infra), `src/session-host/head-list.mjs` (entry), `src/session-host/head-request.mjs` (entry), `src/session-host/head-start.mjs` (entry), `src/session-host/head-stop.mjs` (entry), `packages/session-host/rust/src/lib.rs` (entry) |
| `host-surface` | 5 | 2 | 3 | `src/cli/verb-exit.mjs` (infra), `src/verbs/events/context.mjs` (infra), `src/verbs/events/rebuild.mjs` (entry), `src/verbs/merge/` (entry), `src/verbs/state/` (entry) |
| `learning-docs-registry` | 4 | 1 | 3 | `src/report/decision-index.mjs` (entry), `src/report/enduser-index-generate.mjs` (entry), `src/report/knowledge-lints.mjs` (entry), `src/report/knowledge-projection.mjs` (infra) |
| `execution-core` | 3 | 3 | 0 | `packages/execution/engine/src/lib.rs` (entry), `packages/execution/rust/src/lib.rs` (entry), `packages/execution/checkout/src/lib.rs` (entry) |
| `supervision` | 3 | 1 | 2 | `packages/supervision/rust/src/lib.rs` (entry), `packages/supervision/rust/src/notify.rs` (entry), `packages/supervision/rust/src/watcher.rs` (entry) |
| `config` | 2 | 2 | 0 | `packages/config/rust/src/lib.rs` (entry), `src/config/facade.mjs` (infra) |
| `git` | 2 | 2 | 0 | `packages/git/node-addon/src/lib.rs` (entry), `packages/git/rust/src/lib.rs` (entry) |
| `holder-lock` | 2 | 1 | 1 | `packages/holder-lock/rust/src/lib.rs` (entry), `src/holder-lock/hot-guard.mjs` (infra) |
| `agent-context-engine` | 1 | 1 | 0 | `packages/agent-context-engine/rust/src/lib.rs` (entry) |
| `agent-mailbox` | 1 | 1 | 0 | `packages/mailbox/rust/store/src/lib.rs` (entry) |
| `agent-start-context` | 1 | 1 | 0 | `packages/agent-start-context/rust/src/lib.rs` (entry) |
| `coding-domain` | 1 | 1 | 0 | `domains/coding/harness/enrich-and-validate-contract.mjs` (entry) |
| `component-authority` | 1 | 1 | 0 | `packages/component-authority/rust/src/lib.rs` (entry) |
| `herdr-transport` | 1 | 1 | 0 | `packages/herdr-fgos-common/rust/src/lib.rs` (entry) |
| `observe` | 1 | 1 | 0 | `packages/observe/rust/src/lib.rs` (entry) |
| `process` | 1 | 0 | 1 | `src/native/door.mjs` (infra) |
| `questions` | 1 | 1 | 0 | `packages/questions/rust/src/lib.rs` (entry) |
| `run-result` | 1 | 1 | 0 | `packages/run-result/rust/src/lib.rs` (entry) |
| `run-supervisor` | 1 | 1 | 0 | `packages/run-supervisor/rust/src/lib.rs` (entry) |
| `seat-binding` | 1 | 1 | 0 | `packages/seat-binding/rust/src/lib.rs` (entry) |
| `session-rotation` | 1 | 0 | 1 | `src/session-rotation/rotate.mjs` (entry) |
| `terminal-control` | 1 | 1 | 0 | `packages/terminal-control/rust/src/lib.rs` (entry) |
| `write-scope` | 1 | 1 | 0 | `packages/write-scope/src/lib.rs` (infra) |

Components whose reason says they mix roles and are not split (a backlog row is to be opened for each): `agent-context-engine`, `agent-mailbox`, `agent-start-context`, `coding-domain`, `component-authority`, `config`, `event-store`, `execution-core`, `git`, `herdr-transport`, `holder-lock`, `host-surface`, `identity`, `learning-docs-registry`, `observe`, `packaging-distribution`, `process`, `questions`, `run-result`, `run-supervisor`, `runner`, `seat-binding`, `session-host`, `session-rotation`, `supervision`, `terminal-control`, `work-state`, `workflow`, `write-scope`, and `platform-foundations` (one row to split `src/util/` by role).

## How resolved: `stack`

| Group | Edges | How resolved |
|---|---:|---|
| `host-runtime` (T3-event) imported by `config`, `convention`, `holder-lock`, `identity`, `terminal-control` crates (T1/T2) | 5 | model fix: `host-runtime` stack `T3-event` to `T0-native` (it is a leaf the lower crates already depend on) |
| `config` and `identity` crate roots call the `git` crate (T2) | 2 | named exceptions `packages/config/rust/src/lib.rs`, `packages/identity/rust/src/lib.rs` stack `T2-workspace` |
| `herdr-transport` crate root calls `config`, now T2 | 1 (follow-on) | named exception `packages/herdr-fgos-common/rust/src/lib.rs` stack `T2-workspace` |
| `git/node-addon` imports event-store, agent-protocol, run-supervisor, run-result, execution crates | 5 | named exception `packages/git/node-addon/` stack `T5-execution` (the addon mixes tiers in the git package; backlog row to move it out) |
| `domains/coding/harness/enrich-and-validate-contract.mjs` (T7) imports `src/state/domain-registry.mjs` (T8) | 1 | named exception `src/state/domain-registry.mjs` stack `T7-domain` under `work-state`, as the `domain-registry-loader` row says |

## How resolved: `orchestration-ring`

| Group | Edges | How resolved |
|---|---:|---|
| `packaging-distribution` (`src/setup/`, 22) and `learning-docs-registry` (`src/report/`, 4) at `none` calling every ring | 26 | model fix: ring `none` to `surface` (these are T9-surface rows, which also clears the `sameAs` disagreement) |
| Helpers called from every ring: `runner/paths.mjs`, `capability-config.mjs`, `worktree.mjs`, `agent-definitions.mjs`, `rigor.mjs`, `state/domain-registry.mjs`, `state/knowledge-registry.mjs`, `cli/exit-codes.mjs`, `report/knowledge-resolver.mjs`, `workflow/definition.mjs`, `workflow/steps.mjs`, `workflow/guide-schema.mjs`, `dispatch/run-timeout.mjs`, `dispatch/runner-config-error.mjs`, `execution/outcome.mjs`, `execution/legacy-seat-read.mjs` | 14 | model fixes recorded as ring `none` exceptions (they play no orchestration role) |
| `runner/operation-choice.mjs` (router) calls the launcher `work-dispatch` | 6 | named exception: ring `launcher` (router and launcher roles mixed; backlog row to separate them) |
| `session-host/head-start.mjs`, `head-list.mjs`, `head-request.mjs`, `head-stop.mjs` and `session-rotation/rotate.mjs` at `none` or `dispatcher` calling launcher and dispatcher files | 6 | named exceptions: ring `launcher` on those files |
| `git/node-addon` at `none` calls the execution crate | 1 | named exception `packages/git/node-addon/` ring `dispatcher` |

## How resolved: `domain-scope`

| Group | Edges | How resolved |
|---|---:|---|
| `src/workflow/propose-classify.mjs` (core) reads `domains/coding/slice-kinds.yaml` | 1 | **not resolved in the model**: `domain-scope` has `source: fromPaths`, so its values come from paths and take no exception line. Left for the lead: either move the read behind the domain (code) or give the layering an exception form (model change). |

## How resolved: model coverage (480 unowned files to 0)

| Directory prefix | Files | Owner | Change |
|---|---:|---|---|
| `apps/fgctl/` | 8 | `host-surface` | path added (the `fgctl` onboarding CLI is a surface entry) |
| `apps/fgos/` | 142 | `host-surface` | path added (the Rust host binary is the standard door) |
| `packages/config/` | 8 | `config` | path `packages/config/` added |
| `packages/convention/` | 3 | `convention` | path `packages/convention/` added |
| `packages/event-store/` | 9 | `event-store` | path `packages/event-store/` added |
| `packages/execution/` | 214 | `execution-core` | path `packages/execution/` added (checkout crate and contracts) |
| `packages/git/` | 6 | `git` | path `packages/git/` added |
| `packages/holder-lock/` | 12 | `holder-lock` | path `packages/holder-lock/` added |
| `packages/identity/` | 7 | `identity` | path `packages/identity/` added |
| `packages/observe/` | 7 | `observe` | path `packages/observe/` added |
| `packages/run-supervisor/` | 26 | `run-supervisor` | path `packages/run-supervisor/` added |
| `packages/seat-binding/` | 2 | `seat-binding` | path `packages/seat-binding/` added |
| `packages/session-host/` | 24 | `session-host` | path `packages/session-host/` added |
| `packages/terminal-control/` | 5 | `terminal-control` | path `packages/terminal-control/` added |
| `packages/work-state/` | 8 | `work-state` | path `packages/work-state/` added |

The new crate roots this exposed (`packages/execution/checkout`, `packages/session-host/rust`, `packages/work-state/rust`) each call adapter crates directly and are `entry` exceptions under `hexagon` above.

## `sameAs` disagreements (nine rows)

| Component | Was | Now |
|---|---|---|
| `packaging-distribution`, `learning-docs-registry` | stack T9-surface, ring none | ring `surface` |
| `documentation`, `document-identity`, `write-door` | stack T9-surface, ring none | stack `T1-identity` (documents and ids, not a surface) |
| `domain-registry-loader`, `group-thinking` | stack T7-domain, domain-scope core | stack `T6-workflow` |
| `enduser-docs-authoring`, `enduser-docs-index` | stack T7-domain, domain-scope core | stack `T8-delivery` |

`every_component_agrees_on_every_same_as_pair` in `packages/component-authority/rust/tests/model_checks.rs` now fails on any disagreement.

## For the phase 9 backlog rows

- Split `src/util/` by role: the per-file exceptions under `platform-foundations` (`src/util/capped-jsonl-log.mjs`, `fgos-file-registry.mjs`, `git-paths.mjs`, `host-bin-path.mjs`, `identity-mint.mjs`, `payload-root.mjs`, `refuse-symlink.mjs`, `session-identity.mjs`, `spawn-detached-fgos.mjs`, `store-error.mjs`, `unique-tmp-tag.mjs`, `yaml.mjs`, `domain-compile.mjs`) are the list.
- One row per mixed-role component named above (wiring separated from logic), and one to move `packages/git/node-addon/` out of the git package.
- Hexagon ports: no contract in `contracts.yaml` names a code file an infra adapter implements, so none could carry a `port` that clears a measured edge; the port declarations stay open.
