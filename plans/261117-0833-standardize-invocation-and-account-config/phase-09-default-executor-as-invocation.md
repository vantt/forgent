---
phase: 9
title: "Mount the default runner.executor as an invocation"
status: ready
capability: code:implement
---

# Phase 9: Mount the default `runner.executor` as an invocation

Backlog p-w7ycay7zhm; owner decision D5 A (2026-11-17, `decisions.md`: "Convert `runner.executor` to
an invocation"), kept in scope by D-R3. S5 removed launch fields from `executors.<id>` but left the
mounted default carrying entry-level `command`/`args`/`adapter`/`env`
(`plans/261115-2328-execution-read-door/reports/phase-261117-1356-erd-p15-legacy-invocation.md`).
The Node readers it lists were since deleted with the Node execution closure (`92a633d514`); the
live readers are in Rust.

## Decided shape (planner, inside D5 A)

The file shape of `runner.executor` does not change: `command`, `args`, `adapter`, `env` stay its
schema properties, PATH detection (`packages/config/contracts/detected.v1.json`) still yields them,
and no key is added (RUL104). What changes is the in-memory mount:
`with_default_executor` (`packages/execution/rust/src/executor_model.rs:166`) builds one invocation
`{id: "<program>-cli", via: "cli", command, args, adapter?, env?}` from the default and puts it first
in the `invocations` of the entry it fills (`claude`, and the entry named by its command), instead
of copying the default's keys onto the entry. The entry keeps its own `invocations`, `supports`,
`provider` and the rest. Every reader then takes the default through that invocation only, and
the entry-level branches that read `command`/`adapter`/`env` off the mounted default are deleted in
the same change (L10).

Rejected: making `runner.executor` a reference to an executor id (changes the file contract and the
detection contract for every project, beyond the backlog's "Done when"); keeping the flat copy and
only adding the invocation (two shapes in memory, the thing this phase removes).

## Inputs

- `packages/execution/rust/src/executor_model.rs` (`with_default_executor`, `names_default_executor`)
- `packages/execution/rust/src/executor_config.rs:218-275` (`default_executor`, `own_launch`, `via_agent_type`, `default_cli`)
- `packages/execution/rust/src/checks.rs:184` (`invocation_git_write_grants` reads `runner.executor.args`) and `:523` (agy env scan reads `runner.executor.command|env`)
- `packages/execution/rust/src/decide.rs:731`, `packages/execution/rust/src/dispatch_policy.rs:334`
- callers: `packages/execution/engine/src/assignment_runner/execute.rs:414`, `apps/fgos/src/wiring/unit_run_host/session_attempt.rs:340`
- proofs: `packages/execution/contracts/executor-model.v1.json` (vectors, `defaultExecutor` op), `packages/execution/rust/tests/golden_executor_model.rs`
- spec: `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` (RUL105 and the settled fact beside RUL65 on executor launch fields)

## Files it may write

`packages/execution/rust/src/**`, `packages/execution/rust/tests/**`,
`packages/execution/contracts/executor-model.v1.json`, `packages/execution/contracts/checks.v1.json`,
`packages/execution/engine/src/assignment_runner/**`, `apps/fgos/src/wiring/unit_run_host/**`,
`core/config-schema/runner.schema.yaml` (description text only), the runner spec above, and test
fixtures under `test/**` that build a runner config with `runner.executor`.

## Steps

1. `fgos dispatch decide --for impact-analysis --json`; follow the impact-analysis gate (Full,
   Degraded or Inactive). Run upstream impact on `with_default_executor` and `resolve_executor_config`
   (or the function holding `executor_config.rs:218`), and cross-check every reader with
   `rg -n 'get\("executor"\)' packages apps --type rust`.
2. Prior art: `git log -S'with_default_executor' -- packages/execution` and
   `git log -S'withDefaultExecutor'` (the Node twin it replaced); reuse the existing invocation
   helpers (`first_cli`, `invocation_block`).
3. Change `with_default_executor` to mount the invocation as decided above.
4. Move each reader to the invocation: `executor_config.rs` (drop the `default_executor.get("env")`,
   `get("provider")` and `via_agent_type` reads of entry fields where the invocation now carries them;
   `own_launch` stays only if a raw `executors.<id>` can still carry launch fields, which S5 refuses at
   load, so expect to delete it), `checks.rs` (scan the mounted invocation's `args` and `env`, not
   `runner.executor.*`). `checks.rs` runs on the raw config: make it read the default through the same
   mount, not a second copy of the rule.
5. Proofs (design principle 8): extend the `defaultExecutor` vectors in
   `executor-model.v1.json` so they assert the mounted invocation (first in `invocations`, entry keeps
   its own) and that the entry carries no `command`/`args`/`adapter`/`env`; retire the vectors whose
   behaviour (flat copy onto the entry) is gone and name in the commit message which vector now owns
   each. One end-to-end wiring proof that a default run spawns the same argv as before stays where it
   is today (find it with `rg -n defaultExecutor test packages`; do not add a second).
6. Update the runner spec's settled fact: the default executor is mounted as one invocation; no entry
   field carries launch data. No changelog fragment: nothing a user of fgOS sees changes (the file
   shape and the spawned argv are the same).
7. `cargo fmt`, `cargo clippy -p fgos-execution -- -D warnings`, `cargo test -p fgos-execution`, then
   the Node files that use `runner.executor` (`rg -ln "executor:" test | xargs rg -l "command"`
   narrowed to runner/workflow/cli suites), one file per run.

## Verify

`cargo test -p fgos-execution` and the executor-model vector check green;
`rg -n 'get\("executor"\)' packages/execution/rust/src` shows no read of `command`, `args`, `adapter`
or `env` off the default other than inside `with_default_executor`; `npm run fgos:dev -- dispatch
explain --for execute` from a scratch project whose config has only `runner.executor` names the
mounted `<program>-cli` invocation. The full `npm test` and `cargo test --workspace` run in phase 13.

## Rollback

Revert the phase's merge commit on main.
