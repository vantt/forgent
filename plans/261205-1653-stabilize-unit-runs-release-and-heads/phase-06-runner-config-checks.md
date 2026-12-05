# Phase 6: Runner config that cannot work is caught before a run

Capability: `code:implement`. Rows: `p-lqjyc7umub`, `p-h2bwtllngz`, `p-oimxdmixfn`.

## Facts

- p-lqjyc7umub: `config_refusal_text` in `packages/execution/rust/src/hook.rs` (about :168) blocks only refusals with a
  `config-*` code; in `runner_check.rs` only `config-key-retired` carries one, so other config refusals pass the
  dispatch hook.
- p-h2bwtllngz: `with_run_dir_access` (`packages/execution/engine/src/assignment_runner/terminal_args.rs`) grants the
  outbox `--add-dir`, which does nothing for a claude `cli-spawn` invocation without `--permission-mode acceptEdits`;
  nothing warns.
- p-oimxdmixfn: nothing compares a configured model id with what its CLI serves; a stale id fails only at probe time.

## Files

`packages/execution/rust/src/hook.rs`, `packages/execution/rust/src/runner_check.rs`,
`packages/execution/contracts/executor-model.v1.json`, `packages/execution/rust/tests/golden_executor_model.rs`,
`apps/fgos/src/wiring/doctor/execution.rs`, `packages/distribution/contracts/doctor-registry.v1.json`,
`packages/component-authority/model/doors/execution-doctor-judgments.yaml`.

## Steps

1. `RunnerCheckError::config` gives every refusal without its own code `config-runner-invalid`; the hook blocks it.
   Vector in `executor-model.v1.json`.
2. `check_executor_entry` warns for a claude `cli-spawn` invocation whose args lack `acceptEdits`. Vector.
3. One read-only doctor row in `doctor/execution.rs`, next to the existing execution rows, that asks each transport's
   CLI for its model list where the CLI offers one (`agy models`) and names each cell, model and CLI it does not
   serve; it warns, never fails or repairs. Registry row in `doctor-registry.v1.json`, judged by the execution crate;
   the door file names the row. A CLI with no model list is skipped and says so.

## Verify

`cargo test -p fgos-execution --test golden_executor_model` and `cargo test -p fgos doctor` pass.

## Rollback

Revert the phase commit.
