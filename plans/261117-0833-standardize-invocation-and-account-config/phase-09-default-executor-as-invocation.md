---
phase: 9
title: "Mount the default runner.executor as an invocation"
status: done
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

## Fix round after review (lead, 2026-11-30)

Review of `fdd760f819` (branch `standardize-invocation-and-account-config/p09-r2`) found one blocking defect, which the lead confirmed against `main`. On `main`, `resolve_executor_config` took the entry's own first cli invocation before the flat default keys layered on it. The commit puts the mounted invocation first and drops an own invocation with the same id. As a result, on fg-server2 a default or unpinned `claude` run, or one pinned to `claude-cli`, now spawns the global `runner.executor.args` (with `--allowedTools …`) instead of the standard's `claude-cli`. An entry's own `<program>-cli` that carries `credentialStore`, `confinement` or `env` is silently replaced. This breaks "the default's spawned argv must equal today's" (Risks).

Corrected shape (lead decision, keeps today's argv): the mounted invocation goes **first only when the entry it fills has no cli invocation of its own**. When the entry already has one, the mounted invocation is appended **last**, and it is skipped entirely if an own invocation already has its id. An own invocation is never replaced. The entry still carries no `command`/`args`/`adapter`/`env`.

Fix unit, in the same worktree (`…-p09`), writes as before plus the two widened paths:

1. `executor_model.rs` `with_default_executor`: apply the corrected shape; fix its doc comment.
2. Vectors: rewrite `executor-model.v1.json` "a default naming the registered program mounts first … in place of its own invocation of the same id" to assert that the own invocation stays first and the mount is appended or skipped; keep one line per case like the rest of the file.
3. Wiring proof in `packages/execution/engine/tests/assignment_runner.rs`: restore an input on which `main` and the fix spawn the same argv, assert that argv unchanged, and rename the test for what it now proves. Commit the worker's earlier uncommitted edit with it.
4. `packages/execution/contracts/planning/resolve.json`: migrate the registry entries that still carry flat `command/args/provider/env/carries` to `invocations` and re-record expectations, so `planning.rs::executor_resolution_gates_egress_and_picks_the_invocation` is green.
5. Non-blocking, same unit: `names_default_executor` reads the non-schema `default.invocations[0]`; read the default through `default_invocation` like `checks.rs`. In `executor_config.rs:227`, keep the old behaviour that a raw default with an agent type does not take the agent-type build (it had `own_launch`).
6. Summary lines must name which vector now owns each retired vector (design principle 8).
7. Verify: `cargo test -p fgos-execution`, `cargo test -p fgos-execution-engine --test planning --test assignment_runner` (pre-existing unrelated failures listed by name), `cargo clippy -p fgos-execution --all-targets -- -D warnings`.

Verify item correction: `fgos dispatch explain` does not apply the mount (`explain.rs` never calls `with_default_executor`), so the scratch-project `explain` check is replaced by the executor-model vectors.

## Done (lead, 2026-11-30)

Landed on main as `8a230fb22c` (branch `standardize-invocation-and-account-config/p09b`, land gates green). Commits: `fdd760f819` (mount), `77e6959aa6` (fix round: own cli invocation stays first, mount appended or skipped), `1f34681c75` (schema, fixture and `resolve_executor_config` wording), `73d835f954` (wiring proof `a_direct_run_mounts_the_default_executor_as_the_entrys_first_cli_invocation` in `packages/execution/engine/tests/assignment_runner.rs`, same input on `main` and the branch spawns the same argv).

Verify (unit `unit-run-1796012781221-680da350`): `cargo fmt --check`, `cargo clippy -p fgos-execution --all-targets -- -D warnings` pass; `cargo test -p fgos-execution` 93/0; `fgos-execution-engine --test assignment_runner` 23 passed, 5 failed; `--test planning` 20 passed, 1 failed. All six failures fail the same at clean HEAD: five supervisor-scope end-to-end tests that need a user systemd bus the unit sandbox lacks, and `planning::run_admission_fences_retries_and_materializes_the_attempt_directory_atomically` (staging-tree fixture). They go to the phase-13 full run, not this phase.

Second review of the branch (no blocking finding). Dispositions: two runs that `main` refused now launch the mounted default (a pin to `claude-cli` when the entry has only `claude-herdr`; an entry with only non-cli invocations): accepted as an intended consequence of the mount, no argv of a run that worked before changes. The default's block carries no `provider`: rejected, `runner.executor` has no provider property and `executor_command.rs` falls back to `governance.providerFamily`. Stale wording in the schema, fixture and docstring: accepted, fixed in `1f34681c75`.

The `…-p09` worktree (branch `p09-r2`) is superseded by `p09b` and holds an uncommitted copy of the wiring-proof edit; it goes to the supervisor for removal.
