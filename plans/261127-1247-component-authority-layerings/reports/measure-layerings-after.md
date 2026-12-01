# Layering Measurement After Phase 6

Refresh: `FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs`. Phase 5 counts come from `measure-layerings.md`. The `count after` column is left for the lead to fill from that run (this sandbox cannot run the test). Violations that came back in the second round, because a file no longer stands at `entry` where it does not belong, are expected and stay in report mode.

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

Hexagon exception lines: 19 net new `hexagon:` lines on exception entries (91 before phase 6, 110 after). Every file carries the value that describes what it does, per the value meanings in `layers.yaml`; a file whose value is the same as its component default carries no exception line.

## How resolved: `hexagon`

### Model fixes (data errors)

| Group | Fix |
|---|---|
| `durable-file` (kernel, 5 sources) | component default `kernel` to `infra`: the crate writes files durably, so it is an adapter |
| `domain-components`, `coding-domain`, `group-thinking` | component default `domain` to `use-case`: the rows hold workflows and doctrine that call kernel and infra, not pure rules |
| `git`, `holder-lock`, `process`, `herdr-transport` | already `infra` as declared; the measured as-declared count only dropped for `durable-file` and the three domain rows (238 to 229, 483 to 479) |

`group-thinking` and `domain-registry-loader` stay as they are (owner question pending).

### Named exceptions

A file that does I/O, process or native-addon work directly, while its component default is a rule layer, stands at `infra`; the specific reason on each line says what the file does. Files that are pure logic or application sequences carry the value they had before phase 6 (their component default, or their old exception value), so the rules still read them; the violations this brings back stay in report mode. Only a real boundary file stands at `entry`.

Files kept at `entry`:

| File | Why |
|---|---|
| `packages/git/node-addon/src/lib.rs` | napi-rs module root: the boundary where Node calls enter native code (git component; the addon mixes roles in the git package, backlog row opened at the plan's close) |
| `src/cli/`, `src/verbs/` (the `host-surface` default, no exception line) | CLI entry points and verb handlers; `src/verbs/merge/`, `src/verbs/state/` and `src/verbs/events/rebuild.mjs` lose their exception lines and take this default |

Every other file labelled `entry` in the first round of phase 6 (about 100 files: the event-store, identity, work-state, runner, workflow, util, setup and report files and every Rust crate root except the addon) lost that exception. Where the file had an exception before phase 6 it is back at that value; otherwise it falls to the component default.

Exception lines that differ from the state before phase 6 (value in brackets):

| Component | Paths |
|---|---|
| `event-store` | `src/event-store/config.mjs` (infra), `src/event-store/consumers.mjs` (infra), `src/event-store/seal-coalescing.mjs` (infra) |
| `runner` | `src/runner/goal-check.mjs` (infra), `src/runner/main-checkout-activity.mjs` (infra), `src/runner/promote-preflight.mjs` (infra), `src/runner/repo-locks.mjs` (infra), `src/runner/stray-writes.mjs` (infra), `src/runner/worker-log.mjs` (infra); `src/runner/operation-choice.mjs` is back to ring `router` with no hexagon line, `src/runner/loop.mjs`, `agent-definitions.mjs` and `work-dispatch.mjs` carry no hexagon line; `src/runner/rigor.mjs` stays at kernel (owner question pending) |
| `platform-foundations` | `src/util/capped-jsonl-log.mjs`, `host-bin-path.mjs`, `identity-mint.mjs`, `payload-root.mjs`, `refuse-symlink.mjs`, `session-identity.mjs`, `spawn-detached-fgos.mjs`, `yaml.mjs` (all infra: each does file, process or native-door work); `fgos-file-registry.mjs`, `git-paths.mjs`, `store-error.mjs`, `unique-tmp-tag.mjs` import no adapter and carry no exception |
| `host-surface` | `src/cli/verb-exit.mjs` (infra), `src/verbs/events/context.mjs` (infra) |
| `config` | `src/config/facade.mjs` (infra) |
| `identity` | `src/identity/directory-store.mjs` (infra) |
| `holder-lock` | `src/holder-lock/hot-guard.mjs` (infra, was kernel) |
| `process` | `src/native/door.mjs` (infra, was kernel) |
| `session-host` | `src/session-host/head-grants.mjs` (infra, was kernel) |
| `workflow` | `src/workflow/admission-peer.mjs` (infra, was use-case) |
| `git` | `packages/git/node-addon/src/lib.rs` (entry) |

`src/workflow/guide-schema.mjs` (imports nothing) and `src/workflow/definition.mjs` (pure validator) are kernel, as before phase 6. `packages/write-scope/src/lib.rs` imports only the standard library and carries no exception. `src/report/knowledge-projection.mjs` is a pure projection and carries no exception.

Components whose exception reason says they mix roles and are not split (a backlog row is opened at the plan's close for each): `config`, `git`, `herdr-transport`, `host-surface`, `identity`, `session-host`, `session-rotation`, `workflow`.

### Ports declared

Five port contracts in `contracts.yaml` now carry `port: {kind, implementers}`, read from each contract's own files:

| Contract | Kind | Implementers | Basis |
|---|---|---|---|
| `git/ports.v1` | driving | `git` | typed ports of the git spec, called by consumers and implemented by the git crate and its addon |
| `holder-lock/holder-lock.port.v1` | driving | `holder-lock` | OS-neutral lock port; callers see the operations and the driver lives in the crate |
| `process/containment.port.v1` | driving | `containment-port` | the run supervisor calls the port; one driver per platform behind it |
| `session-host/host-port.v1` | driven | `terminal-control` | the contract names the terminal adapter (Terminal Control) as its only adapter |
| `terminal-control/terminal-control.port.v1` | driven | `herdr-transport` | herdr is the pane multiplexer driver behind the port |

## How resolved: `stack`

| Group | Edges | How resolved |
|---|---:|---|
| `host-runtime` (T3-event) imported by `config`, `convention`, `holder-lock`, `identity`, `terminal-control` crates (T1/T2) | 5 | model fix: `host-runtime` stack `T3-event` to `T0-native` (it is a leaf the lower crates already depend on) |
| `config` and `identity` crate roots call the `git` crate (T2) | 2 | named exceptions `packages/config/rust/src/lib.rs`, `packages/identity/rust/src/lib.rs` stack `T2-workspace` (stack only, no hexagon line) |
| `herdr-transport` crate root calls `config`, now T2 | 1 (follow-on) | named exception `packages/herdr-fgos-common/rust/src/lib.rs` stack `T2-workspace` |
| `git/node-addon` imports event-store, agent-protocol, run-supervisor, run-result, execution crates | 5 | named exception `packages/git/node-addon/` stack `T5-execution` (the addon mixes tiers in the git package; backlog row to move it out) |
| `domains/coding/harness/enrich-and-validate-contract.mjs` (T7) imports `src/state/domain-registry.mjs` (T8) | 1 | named exception `src/state/domain-registry.mjs` stack `T7-domain` under `work-state`, as the `domain-registry-loader` row says |

## How resolved: `orchestration-ring`

| Group | Edges | How resolved |
|---|---:|---|
| `packaging-distribution` (`src/setup/`, 22) and `learning-docs-registry` (`src/report/`, 4) at `none` calling every ring | 26 | model fix: ring `none` to `surface` (these are T9-surface rows, which also clears the `sameAs` disagreement) |
| Helpers called from every ring: `runner/paths.mjs`, `capability-config.mjs`, `worktree.mjs`, `agent-definitions.mjs`, `rigor.mjs`, `state/domain-registry.mjs`, `state/knowledge-registry.mjs`, `cli/exit-codes.mjs`, `report/knowledge-resolver.mjs`, `workflow/definition.mjs`, `workflow/steps.mjs`, `workflow/guide-schema.mjs`, `dispatch/run-timeout.mjs`, `dispatch/runner-config-error.mjs`, `execution/outcome.mjs`, `execution/legacy-seat-read.mjs` | 14 | model fixes recorded as ring `none` exceptions (they play no orchestration role) |
| `runner/operation-choice.mjs` (router) calls the launcher `work-dispatch` | 6 | not resolved in the model: the file stays at ring `router`, as its reason says it routes work; the violation is a real router-to-launcher edge and stays in report mode |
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

The crate roots this exposed (`packages/execution/checkout`, `packages/session-host/rust`, `packages/work-state/rust`) take their component defaults; the calls they make into adapter crates are violations that stay in report mode.

## `sameAs` disagreements (nine rows)

| Component | Was | Now |
|---|---|---|
| `packaging-distribution`, `learning-docs-registry` | stack T9-surface, ring none | ring `surface` |
| `documentation`, `document-identity`, `write-door` | stack T9-surface, ring none | stack `T8-delivery`, one documentation tier for all three (as `enduser-docs-*` already are) |
| `domain-registry-loader`, `group-thinking` | stack T7-domain, domain-scope core | stack `T6-workflow` (owner question pending, left as is) |
| `enduser-docs-authoring`, `enduser-docs-index` | stack T7-domain, domain-scope core | stack `T8-delivery` |

`every_component_agrees_on_every_same_as_pair` in `packages/component-authority/rust/tests/model_checks.rs` now fails on any disagreement.

## For the phase 9 backlog rows

- Split `src/util/` by role: the per-file infra exceptions under `platform-foundations` (`src/util/capped-jsonl-log.mjs`, `host-bin-path.mjs`, `identity-mint.mjs`, `payload-root.mjs`, `refuse-symlink.mjs`, `session-identity.mjs`, `spawn-detached-fgos.mjs`, `yaml.mjs`, `domain-compile.mjs`) are the list.
- One row per mixed-role component named above (`config`, `git`, `herdr-transport`, `host-surface`, `identity`, `session-host`, `session-rotation`, `workflow`), and one to move `packages/git/node-addon/` out of the git package.
- Hexagon ports: the five port contracts above now declare `port: {kind, implementers}`; no contract names a code file an infra adapter implements beyond them, so the remaining port-wiring edges stay open.
