# Phase 11: Tool as a player through fgos run

Decision: OS-D15 (a `kind: tool` executor that declares a job invocation is chosen for a capability and run by the
runner like an agent Unit; lookup-only tools keep their old meaning; no second execution door). A feature the owner
chose in the discussion (round 26, option B).

## Inputs

- `packages/execution/rust/src/tools.rs` (tool presence from the first invocation's `via`: `cli`, `mcp`, ...;
  `ToolProbe`, `ToolProvider`), `capability_resolve.rs` (`served_capabilities`), `bind.rs` (agent seats filter out
  `kind: tool`), `executor_model.rs` (`missing_clis`, `mechanism`), `decide.rs` (`PurposeAnswer::Tool`).
- `packages/execution/engine/src/unit_run/` (`run.rs`, `start.rs`, `verify.rs`, `partial_writes.rs`) and
  `transport/` (`mechanism.rs`, `worker_session.rs`): the run path of an agent Unit.
- `packages/execution/engine/src/assignment_runner/lease.rs` (a tool takes no account lease; read only).
- `core/config-schema/runner.schema.yaml` (invocation `via` enum `[cli, task, mcp]`),
  `packages/execution/contracts/executor-model.v1.json`, `bind.v1.json`.
- `fgos run --help` (`--provider` is filtered like the pool).

## Footprint

`packages/execution/rust/src/tools.rs`, `packages/execution/rust/src/bind.rs`,
`packages/execution/rust/src/executor_model.rs`, `packages/execution/rust/src/capability_resolve.rs`,
`packages/execution/rust/tests/golden_bind.rs`, `packages/execution/contracts/executor-model.v1.json`,
`packages/execution/contracts/bind.v1.json`, `packages/execution/engine/src/unit_run/`,
`packages/execution/engine/src/transport/`, `packages/execution/engine/tests/unit_run.rs`,
`core/config-schema/runner.schema.yaml`.

## Steps

1. Executor model and schema: invocation `via: job` with `{ "command": [argv...], "params": {...}, "writes": [...],
   "timeoutSec": N }`. The command is an argv list, never a shell string; parameters are passed as discrete argv
   elements. Add `job` to the schema's `via` enum with its required keys and to the executor-model contract.
2. Binding: a tool executor may fill a seat for a capability it serves (`for`) only when it declares a `job`
   invocation; a tool with only lookup invocations stays unbindable as a player (unchanged). `--provider <tool>`
   with a job tool is accepted; with a lookup-only tool it keeps its refusal.
3. Run: a job seat runs through the same unit run as an agent seat: the child is started through the process door
   in the Unit's worktree, exit code and output are captured into the run result, `writes` are committed by the runner
   after a passing round, and the Unit settles with the same events. No account lease (as today for tools). Past
   `timeoutSec` the seat ends with reason `job-timeout`.

## Verify

`cargo test -p fgos-execution-engine --test unit_run tool_job`, `cargo test -p fgos-execution --test all golden_bind`,
plus `fgos coding test run --base <branch point>`. Pass: a capability binds to a job tool and the Unit settles with
exit code 0 and its `writes` committed in a fixture repo; a failing job settles failed with its exit code; a timeout
gives `job-timeout`; a lookup-only tool is still refused for `--provider` and never bound.

## Rollback

Revert the phase commit; no executor in shipped config declares a `job` invocation.
