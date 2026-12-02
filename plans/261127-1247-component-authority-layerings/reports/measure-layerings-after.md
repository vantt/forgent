# Layering Measurement After Phase 6

Refresh: `FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs`. Phase 5 counts come from `measure-layerings.md`. Counts below are from the final data (components.yaml and contracts.yaml at the tip of this change). Owner answer q-rvwbfgqkyh (A, 2026-12-02): every file keeps its true value; a rule that is still violated stays report-only and the old hand guard it replaces keeps blocking; each remaining violation is code work on the backlog row of its component (section Code fixes by component). Owner answer q-knmmbjvnve (A): `domain-scope.domain` is declared `distinctFrom` `stack.T7-domain`, and the two Domain rows are back at `T7-domain`.

## Counts by layering and rule

| Layering | Rule kind | Variant | Phase-5 count | Count after |
|---|---|---|---:|---:|
| `hexagon` | `order-downward` | as declared | 238 | 225 (report-only by q-rvwbfgqkyh A) |
| `hexagon` | `port-wiring` | as declared | 483 | 478 (report-only by q-rvwbfgqkyh A) |
| `stack` | `order-downward` | as declared | 13 | 0 |
| `orchestration-ring` | `order-downward` | as declared | 48 | 4 (`src/runner/operation-choice.mjs`, a router, calls the launcher; report-only by q-rvwbfgqkyh A) |
| `domain-scope` | `isolation` | as declared | 1 | 1 (`src/workflow/propose-classify.mjs`; report-only by q-rvwbfgqkyh A) |
| model coverage | unowned files | as declared | 480 | 0 |
| `sameAs` | disagreeing pairs | as declared | 9 | 0 |

Hexagon exception lines: 119 `hexagon:` lines on exception entries at the final tip (91 before phase 6).

## Held files

The blocking one-way import guard in `test/architecture.test.mjs` reads the `hexagon` value of each file. A file that does infra work (file, process or native work) but is imported by lower or equal levels cannot stand at `infra` without breaking that guard, so its value is held at the level its importers need. Each exception reason names what the file does, says the value is held because the guard stays under owner answer q-rvwbfgqkyh (A), and points at its component's row below. The hold ends when that row splits the file in code.

Held at `use-case` (host-surface and runner, and `workflow`):

- `src/cli/verb-exit.mjs`, `src/verbs/events/context.mjs`
- `src/verbs/merge/approve.mjs`, `catchup.mjs`, `iron-law-level.mjs`, `merge.mjs`, `promote-to-component.mjs`, `reject.mjs`, `review.mjs`, `sync-root.mjs`
- `src/verbs/state/edit.mjs`, `move.mjs`, `read.mjs`, `step.mjs`
- `src/runner/main-checkout-activity.mjs`, `src/runner/promote-preflight.mjs`, `src/runner/worker-log.mjs`
- `src/workflow/admission-peer.mjs`

Held at `kernel`:

- `src/config/facade.mjs`
- `src/event-store/config.mjs`, `src/event-store/consumers.mjs`, `src/event-store/seal-coalescing.mjs`
- `src/identity/directory-store.mjs`
- `src/holder-lock/hot-guard.mjs`, `src/session-host/head-grants.mjs`, `src/native/door.mjs`
- `src/util/capped-jsonl-log.mjs`, `host-bin-path.mjs`, `identity-mint.mjs`, `payload-root.mjs`, `refuse-symlink.mjs`, `session-identity.mjs`, `spawn-detached-fgos.mjs`, `yaml.mjs`

That is 34 files in the data at the final tip (18 held at `use-case`, 16 held at `kernel`); every one carries its own exception line with that reason. `src/runner/goal-check.mjs`, `repo-locks.mjs` and `stray-writes.mjs` also lost their `hexagon:` lines but keep an exception line for their stack value, and their reasons no longer claim infra.

## How resolved: `hexagon`

### Model fixes (data errors)

| Group | Fix |
|---|---|
| `durable-file` (kernel, 5 sources) | component default `kernel` to `infra`: the crate writes files durably, so it is an adapter |
| `domain-components`, `coding-domain`, `group-thinking` | component default `domain` to `use-case`: the rows hold workflows and doctrine that call kernel and infra, not pure rules |
| `git`, `holder-lock`, `process`, `herdr-transport` | already `infra` as declared |

`group-thinking` and `domain-registry-loader` stand at stack `T7-domain` (acceptance 7) after owner answer q-knmmbjvnve (A). `src/runner/rigor.mjs` stays `kernel` because the blocking guard reads it; acceptance 4's `domain` for it is narrowed by q-rvwbfgqkyh (A) to its runner row.

### Named exceptions

A file that does I/O, process or native-addon work directly and no upper level imports it stands at `infra`; the reason on each line says what the file does. A file that is pure logic or an application sequence carries its component default or its old exception value. Only a real boundary file stands at `entry`: `packages/git/node-addon/src/lib.rs` (the napi-rs module root, where Node calls enter native code) and the `src/cli/`, `src/verbs/` default of `host-surface`.

Files at `infra` through an exception at the final tip: `src/convention/convention-client.mjs`; event-store `fsio.rs`, `refs.rs`, `publish.rs`, `sync.rs`, `locks.rs`, `src/event-store/native.mjs`, `maintenance.mjs`, `index.mjs`; identity `proc_tree.rs`, `machine.rs`, `cli_dirs.rs`; `src/state/` `drift-status.mjs`, `store.mjs`, `gate-bypass.mjs`, `porting-store.mjs`, `cleanup-harness.mjs`, `cleanup-pool.mjs`, `hot-lock.mjs`, `consumer-event-gate.mjs`, `work-event-store.mjs`, `runtime-coordination.mjs`; supervision `watcher.rs`, `notify.rs`; `src/report/` `enduser-index-generate.mjs`, `decision-index.mjs`, `capability-plan-lint.mjs`, `knowledge-lints.mjs`; `src/util/domain-compile.mjs`, `host-bin.mjs`, `start-context.mjs`; `src/runner/paths.mjs`, `github-adapter.mjs`, `worktree.mjs`; `packages/mailbox/rust/store/`.

Files held (see above) are not in this list: their value is the component default.

Reasons that said a component "mixes roles and is not split" now say what in the file mixes roles; the split of such a component stays its own item, done when worth doing (`config` and `identity` crate roots, `session-host` and `session-rotation` launcher files, `herdr-transport`, `git`, `workflow`, `host-surface`).

### Ports declared

Five port contracts in `contracts.yaml` carry `port: {kind, implementers}`. A driven port is one whose adapter sits in infra (the side that needs the capability declares the port, `docs/platform/component-authority/spec.md` section 2.1); a driving port has its adapter at entry. None of the five has its adapter at entry.

| Contract | Kind | Implementers | Basis |
|---|---|---|---|
| `git/ports.v1` | driven | `git` | callers reach the git adapter behind the typed ports; the git crate and its addon implement them |
| `holder-lock/holder-lock.port.v1` | driven | `holder-lock` | OS-neutral lock port; callers see the operations and the driver lives in the crate |
| `process/containment.port.v1` | driven | `containment-port` | the run supervisor calls the port; one driver per platform behind it |
| `session-host/host-port.v1` | driven | `terminal-control` | the contract names the terminal adapter (Terminal Control) as its only adapter |
| `terminal-control/terminal-control.port.v1` | driven | `terminal-control` | the port and its herdr driver live in the terminal-control crate (`packages/terminal-control/rust/src/port.rs`, `driver/herdr.rs`) |

## How resolved: `stack`

| Group | Edges | How resolved |
|---|---:|---|
| `host-runtime` (T3-event) imported by `config`, `convention`, `holder-lock`, `identity`, `terminal-control` crates (T1/T2) | 5 | model fix: `host-runtime` stack `T3-event` to `T0-native` (a leaf the lower crates already depend on) |
| `config` and `identity` crate roots call the `git` crate (T2) | 2 | named exceptions on `packages/config/rust/src/lib.rs`, `packages/identity/rust/src/lib.rs`: stack `T2-workspace` |
| `herdr-transport` crate root calls `config`, now T2 | 1 | named exception `packages/herdr-fgos-common/rust/src/lib.rs`: stack `T2-workspace` |
| `git/node-addon` imports event-store, agent-protocol, run-supervisor, run-result, execution crates | 5 | named exception `packages/git/node-addon/`: stack `T5-execution` |
| `domains/coding/harness/enrich-and-validate-contract.mjs` (T7) imports `src/state/domain-registry.mjs` (T8) | 1 | named exception `src/state/domain-registry.mjs`: stack `T7-domain` under `work-state` |

Count after: 0.

## How resolved: `orchestration-ring`

| Group | Edges | How resolved |
|---|---:|---|
| `packaging-distribution` (`src/setup/`) and `learning-docs-registry` (`src/report/`) at `none` calling every ring | 26 | model fix: ring `none` to `surface` |
| Helpers called from every ring (`runner/paths.mjs`, `capability-config.mjs`, `worktree.mjs`, `agent-definitions.mjs`, `rigor.mjs`, `state/domain-registry.mjs`, `state/knowledge-registry.mjs`, `cli/exit-codes.mjs`, `report/knowledge-resolver.mjs`, `workflow/definition.mjs`, `workflow/steps.mjs`, `workflow/guide-schema.mjs`, `dispatch/run-timeout.mjs`, `dispatch/runner-config-error.mjs`, `execution/outcome.mjs`, `execution/legacy-seat-read.mjs`) | 14 | exceptions: ring `none` (they play no orchestration role) |
| `session-host/head-start.mjs`, `head-list.mjs`, `head-request.mjs`, `head-stop.mjs` and `session-rotation/rotate.mjs` | 6 | exceptions: ring `launcher` |
| `git/node-addon` at `none` calls the execution crate | 1 | exception: ring `dispatcher` |
| `runner/operation-choice.mjs` (router) calls the launcher `work-dispatch` | 4 remaining | not resolved in the model: the file routes work, so the edge is a real router-to-launcher call and stays in report mode |

## How resolved: `domain-scope`

| Group | Edges | How resolved |
|---|---:|---|
| `src/workflow/propose-classify.mjs` (core) reads `domains/coding/slice-kinds.yaml` | 1 | not resolved in the model: `domain-scope` has `source: fromPaths`, so its values come from paths and take no exception line. Either move the read behind the domain (code) or give the layering an exception form (model change). |

## How resolved: model coverage (480 unowned files to 0)

| Directory prefix | Files | Owner | Change |
|---|---:|---|---|
| `apps/fgctl/` | 8 | `host-surface` | path added |
| `apps/fgos/` | 142 | `host-surface` | path added |
| `packages/config/` | 8 | `config` | path added |
| `packages/convention/` | 3 | `convention` | path added |
| `packages/event-store/` | 9 | `event-store` | path added |
| `packages/execution/` | 214 | `execution-core` | path added |
| `packages/git/` | 6 | `git` | path added |
| `packages/holder-lock/` | 12 | `holder-lock` | path added |
| `packages/identity/` | 7 | `identity` | path added |
| `packages/observe/` | 7 | `observe` | path added |
| `packages/run-supervisor/` | 26 | `run-supervisor` | path added |
| `packages/seat-binding/` | 2 | `seat-binding` | path added |
| `packages/session-host/` | 24 | `session-host` | path added |
| `packages/terminal-control/` | 5 | `terminal-control` | path added |
| `packages/work-state/` | 8 | `work-state` | path added |

## `sameAs` disagreements (nine rows to 0)

| Component | Was | Now |
|---|---|---|
| `packaging-distribution`, `learning-docs-registry` | stack T9-surface, ring none | ring `surface` |
| `documentation`, `document-identity`, `write-door` | stack T9-surface, ring none | stack `T8-delivery` |
| `domain-registry-loader`, `group-thinking` | stack T7-domain, domain-scope core | stack `T7-domain` kept; the pair is `distinctFrom`, not `sameAs` (q-knmmbjvnve A) |
| `enduser-docs-authoring`, `enduser-docs-index` | stack T7-domain, domain-scope core | stack `T8-delivery` |

`every_component_agrees_on_every_same_as_pair` in `packages/component-authority/rust/tests/model_checks.rs` fails on any disagreement.

## Code fixes by component

Owner answer q-rvwbfgqkyh (A): one backlog row per component whose files mix roles. Each row ends when its files carry their true values with no held exception and the report shows no violation in its paths; then the matching rule can block.

| Component | Files | What mixes | Backlog row |
|---|---|---|---|
| `host-surface` | `src/cli/verb-exit.mjs`, `src/verbs/events/context.mjs`, `src/verbs/merge/{approve,catchup,iron-law-level,merge,promote-to-component,reject,review,sync-root}.mjs`, `src/verbs/state/{edit,move,read,step}.mjs` | verb logic with file and process work, imported by lower levels | p-eoxnl7prii |
| `runner` | `src/runner/main-checkout-activity.mjs`, `promote-preflight.mjs`, `worker-log.mjs`; `operation-choice.mjs` (4 ring edges); `rigor.mjs` (kernel, acceptance 4 asks domain) | run logic with file work; a router calling the launcher | p-c6au2dlxpt |
| `workflow` | `src/workflow/admission-peer.mjs`; `src/workflow/propose-classify.mjs` (domain-scope 1) | admission logic with file work; core reading a coding-domain file | p-5w4uk2axh5 |
| `config` | `src/config/facade.mjs`, `packages/config/rust/src/lib.rs` | facade logic with file work; crate root calling `git` | p-fzuhplcgan |
| `identity` | `src/identity/directory-store.mjs`, `packages/identity/rust/src/lib.rs` | store logic with file work; crate root calling `git` | p-4vrkzdsrop |
| `event-store` | `src/event-store/config.mjs`, `consumers.mjs`, `seal-coalescing.mjs` | event rules with file work | p-mt5ckaxxjk |
| `holder-lock` | `src/holder-lock/hot-guard.mjs` | guard rule with file work | p-mlfz6seyx3 |
| `session-host` | `src/session-host/head-grants.mjs`; `head-start.mjs`, `head-list.mjs`, `head-request.mjs`, `head-stop.mjs` (ring launcher) | grant table with file work; launch steps below the launcher ring | p-lbjm77jek7 |
| `session-rotation` | `src/session-rotation/rotate.mjs` (ring launcher) | rotation logic with session launch | p-3xq25pxnbk |
| `herdr-transport` | `packages/herdr-fgos-common/rust/src/lib.rs` | crate root calling `config` | p-5tpnkvzorq |
| `git` | `packages/git/node-addon/` (stack T5-execution, ring dispatcher) | the addon serves execution from inside the git package | p-siokth5z3p |
| `process` | `src/native/door.mjs` | addon loading with the port callers use | p-ppwz4ticiu |
| `platform-foundations` | `src/util/capped-jsonl-log.mjs`, `host-bin-path.mjs`, `identity-mint.mjs`, `payload-root.mjs`, `refuse-symlink.mjs`, `session-identity.mjs`, `spawn-detached-fgos.mjs`, `yaml.mjs`, `domain-compile.mjs`, `host-bin.mjs`, `start-context.mjs` | shared helpers with their own ranks | p-3kjg52xfaa |

The remaining `port-wiring` edges outside these files stay report-only until their contracts declare a port; only the five contracts above do.
