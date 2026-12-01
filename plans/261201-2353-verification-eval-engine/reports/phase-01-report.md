# Phase 1 Report: Check Contract and Eval Suite Schemas

## Authority Locate Results

Running the active shim `fgos authority locate` inside the linked worktree failed with exit 1 (`[not-in-project]`: no `.fgos` directory above the worktree). Using the dev host with `--dir .` succeeded:

1. `npm run fgos:dev -- authority locate --dir . "declared check contract"` — exited 0, 171 matches; top matches were doors (`holder-lock-and-mailbox-doctor-judgments`, `packaging-doctor-judgments`, `run-bounded-child`), components (`host-runtime`, `write-scope`), and existing contracts (`CTR001`, `CTR003`, `CTR004`, `CTR006`, `CTR010`). None owned declared check contracts.
2. `npm run fgos:dev -- authority locate --dir . "eval suite freeze"` — exited 0, 1 match: `contract` `observe/observe.eval.v1` (score 1 on meaning, the retiring eval journal).

## Implemented Artifacts

- [check-contract.v1.json](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/contracts/check-contract.v1.json): Draft-07 schema for declared check contracts (`id`, `checks[]`, `policy`), all six checker kinds (`command`, `assert`, `trace`, `state`, `judge`, `human`) with kind-specific `params` (`allowUnknown: true` fixed on `judge`, mutually exclusive `schema|regex|jsonPath` on `assert`), `policy { repairRounds, onExhausted: escalate|fail, onMissingEvidence: inconclusive }`, and `definitions.verdict` (`pass|fail|inconclusive|not-applicable`, `expected`, `observed`, `evidence`, `severity`, `hint`, `reason` required for `not-applicable`).
- [eval-suite.v1.json](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/contracts/eval-suite.v1.json): Draft-07 schema for eval suites (`id`, `kind: capability|regression`, `subjects[]`, `k`, `passK` in `0..1`, `cases[] { id, prompt, fixture?, shouldTrigger?, contract (id or inline), hardGate }`).
- `fgos_execution::check_contract` ([mod.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/src/check_contract/mod.rs), [types.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/src/check_contract/types.rs), [validate.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/src/check_contract/validate.rs), [discover.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/src/check_contract/discover.rs), [registry.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/src/check_contract/registry.rs), [freeze.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/src/check_contract/freeze.rs)), exported from [lib.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/src/lib.rs):
  - Parses and validates check contracts, eval suites, and verdicts as untrusted data without shell interpolation.
  - Refuses invalid inputs with the named codes `check-kind-unknown`, `check-field-missing`, `check-id-duplicate`, `suite-k-invalid`, `suite-contract-unknown`, and `source-duplicate`.
  - Loads from embedded declarations, release payload (`core/**/checks/*.json`, `domains/**/checks/*.json`, `core|domains/**/eval/suites/<id>/suite.json`), and project (`.fgos/checks/*.json`, `.fgos/eval/suites/<id>/suite.json`) with `MAX_DEPTH = 12` and no symlink following.
  - Computes deterministic `freeze_digest` (`sha256:<hex>`) over `fgos_canonical_json::canonical_json` of `(suite, resolved_contracts)` plus length-framed raw bytes of sorted grader files.
- Golden fixtures under [packages/execution/contracts/fixtures/check-contract/](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/contracts/fixtures/check-contract/README.md): one valid contract per kind (6), one valid suite (`valid-suite.json`), and one broken fixture per refusal code (6).
- Owning tests in [check_contract.rs](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/execution/rust/tests/check_contract.rs).
- Declared both contracts in [contracts.yaml](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/packages/component-authority/model/contracts.yaml) via `npm run fgos:dev -- authority declare --dir . --kind contract --row ... --json`:
  - `execution/check-contract.v1` (`provider: execution-core`, `consumers: [workflow, observe]`)
  - `execution/eval-suite.v1` (`provider: execution-core`, `consumers: [workflow, observe]`)
- Changelog fragment: [261201-2353-check-contract.md](file:///home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01/changelog.d/261201-2353-check-contract.md).

## Notes on Write Scope Constraints

1. **Shared source walk:** Lifting `packages/observe/rust/src/record/registry/discover.rs` into the lowest shared crate (`packages/host-runtime/rust`) requires editing `packages/host-runtime/rust/**` and `packages/observe/rust/**`, which are outside Phase 1's write scope. `discover.rs` under `packages/execution/rust/src/check_contract/` implements the matching depth-12, no-symlink, lexical-sort walk inside scope; unifying the two walkers into `fgos-host-runtime` can be done when both crates are in scope.
2. **Authority view rendering:** `fgos authority declare` automatically updated `docs/platform/architecture-map.md` (`architecture-map-contracts` view), which is outside Phase 1's write scope. `docs/platform/architecture-map.md` was restored to `HEAD` so no out-of-scope file is modified; `fgos authority render --check` reports drift on `architecture-map-contracts` until `fgos authority render` runs on integration (Phase 3/4 also declare model rows).

## Verification Results

- `cargo test -p fgos-execution --test check_contract`: **7 passed, 0 failed, 0 ignored**.
- `cargo test -p fgos-execution`: **all passed, 0 failed, 0 ignored** (35 lib unit tests + `check_contract` 7 + `core_loops` 18 + `core_runner_config` 5 + `core_unit` 12 + `golden_agents` 1 + `golden_bind` 1 + `golden_checks` 1 + `golden_decide` 2 + `golden_executor_model` 1 + `run_result` 17).
- `cargo test -p fgos-component-authority`: **all passed, 0 failed, 0 ignored** (56 unit tests + 29 `model_checks` tests).
- `npm run fgos:dev -- authority model --dir . --json`: lists both `execution/check-contract.v1` and `execution/eval-suite.v1`.
- `git status --short`: only files inside Phase 1's write scope are modified or added.
