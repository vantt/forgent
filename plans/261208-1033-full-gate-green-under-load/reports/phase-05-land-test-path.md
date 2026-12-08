# Phase 5: land refuses an unrunnable `--test` path

Row: `p-r6xet7742u`

## What ran and counts

- `cargo test -p fgos-supervision --test land`: 147 passed, 0 failed, 0 ignored (`tests/land.rs`).
- `rustfmt --check packages/supervision/rust/src/land.rs packages/supervision/rust/tests/land.rs`: exit 0 (no formatting diff).

## Rule implemented (`land-test-unrunnable`)

- `packages/supervision/rust/src/land.rs`:
  - `gate_program(run)` reads the runner program name from each gate's own `run` string: the first word after any leading `VAR=value` assignments and leading `env`, stripped of quotes, directory prefix, and `.exe`.
  - `program_test_suffixes(program)` maps `node` to `[".mjs", ".js", ".cjs"]` and returns `None` for any unknown runner (no second suffix list elsewhere; unknown runners only check existence).
  - `Lander::check_tests` checks every `--test` path before any gate runs: non-relative/escaping or missing paths refuse `land-test-unknown`; existing files must match the accepted suffixes of every `{tests}` gate's known runner or refuse `land-test-unrunnable` naming the path and accepted suffixes. Directories are judged by existence alone.
- `packages/supervision/rust/tests/land.rs`:
  - `a_test_path_the_tests_gate_cannot_run_is_refused_by_name_before_any_gate_runs` verifies `thing.rs` against an `env FGOS_PHASE_05=1 node ... {tests}` gate refuses `land-test-unrunnable` (detail contains `thing.rs` and `.mjs`), leaves the marker file absent (no gate ran), and leaves `remote_tip()` unchanged; it also verifies `cases.mjs` passes and runs the gate.
- `docs/platform/supervision/spec.md`:
  - Added the refusal table row and 2026-12-08 decision-history entry.

## Result of step 2 (ticket `c-904628-1796706849984`: repeated `--test` collapsing to the last path)

The collapse happens outside `packages/supervision/rust/src/land.rs`, in `apps/fgos/src/wiring/supervision.rs`:

1. Confined request encoding (`apps/fgos/src/routing.rs:886-888`, `:948-950`) already preserves repeated `--test` flags as a JSON `tests` array via `parse_args_repeating(..., &["--writes", "--paths", "--test", "--path"])`.
2. Head request dispatch (`src/session-host/head-request.mjs:365`) expands `tests` back into repeated CLI flags: `for (const t of tests ?? []) argv.push('--test', t);` and invokes `fgos land --json ...`.
3. When the host binary parses `fgos land`, `apps/fgos/src/wiring/supervision.rs:248` constructs `Call::new(args)`, whose parser (`apps/fgos/src/routing.rs:192` -> `packages/host-runtime/rust/src/cli_args.rs:98-99`) calls `parse_args_repeating(args, &[])`. Because `"test"` is not in `REPEATABLE_FLAGS` (`["context-ref", "param"]` at `cli_args.rs:31`), each `--test <path>` overwrites the previous one in `call.flags()`, keeping only the last `--test` value.
4. `land_command` at `apps/fgos/src/wiring/supervision.rs:520` reads `tests: list_of(call, "test")?` from `call.flags()` instead of `repeated_list_of(call, "test")?` (defined at `apps/fgos/src/wiring/supervision.rs:456-468`). (Note: `paths` at line `:506` and `footprint` at line `:511` also use `list_of` rather than `repeated_list_of`, though `head-request.mjs` joins those two with commas.)
5. Inside `packages/supervision/rust/src/land.rs`, `LandCommand.tests` (`:67`), `check_tests` (`:1582`), and `run_gates` (`{tests}` substitution at `:1636-1640`, `:1667`) already preserve and shell-quote every path in `tests`, as covered by `a_tests_gate_receives_the_test_paths_and_an_unknown_test_is_refused` (`packages/supervision/rust/tests/land.rs:922-939`).

`apps/fgos/src/wiring/supervision.rs` is outside this assignment's write scope, so it was not modified and is listed in `needsWrites`.

## Fix for repeated `--test` flags (`apps/fgos/src/wiring/supervision.rs`)

- `apps/fgos/src/wiring/supervision.rs:520`: `land_command` now reads `tests: repeated_list_of(call, "test")?` instead of `list_of(call, "test")?`, so repeated `--test <path>` flags (as emitted by `src/session-host/head-request.mjs:365`) and comma-joined `--test a,b` values both populate every path in `LandCommand.tests`.
- `apps/fgos/src/wiring/supervision.rs` (`#[cfg(test)] mod tests`): added `a_land_call_with_repeated_test_flags_keeps_every_test_path`, verifying that a `land` call with two `--test` flags and a comma-joined `--test` call each yield a `LandCommand` whose `tests` holds both paths in order.
- `paths` (`apps/fgos/src/wiring/supervision.rs:506`) and `footprint` (`apps/fgos/src/wiring/supervision.rs:511`): both still call `list_of`, which would drop earlier uses if a caller passed repeated `--paths` or `--footprint` flags directly to the host binary. Across `src/`, `apps/`, `packages/`, `core/`, and `.agents/`, no real caller repeats those flags to the host: `src/session-host/head-request.mjs` joins both with commas (`paths.join(',')` at `:357`; `plan.footprint.join(',')` at `:349` and `:362`, single string at `:345`), while `apps/fgos/src/routing.rs:888` already aggregates confined callers' repeated `--paths` into JSON and `:933` refuses `--footprint`. Left `paths` and `footprint` unchanged.

### Verification

- `cargo fmt -- apps/fgos/src/wiring/supervision.rs` and `rustfmt --check apps/fgos/src/wiring/supervision.rs`: exit 0.
- `cargo test -p fgos --bin fgos wiring::supervision` (`fgos` is a binary-only crate, so `--lib` fails with `no library targets found in package fgos`): 28 passed, 0 failed, 1 pre-existing `#[ignore]` (`keeper_detached_run_fixture`).
- `cargo test -p fgos-supervision --test land`: 147 passed, 0 failed, 0 ignored.


## Review fixes

1. **Node `.ts`/`.mts`/`.cts` suffixes & loader-flag bypass (`packages/supervision/rust/src/land.rs`)**:
   - `gate_program` (`:168`) now returns `(program, args)` (the stripped runner name and trailing command words).
   - `program_test_suffixes` (`:194`) expands `node` to `[".mjs", ".js", ".cjs", ".ts", ".mts", ".cts"]` (Node 22.18+/23.6+ native type stripping) and returns `None` when the `node` command carries a loader flag (`--import`, `--loader`, `--experimental-loader`, `-r`, `--require`, in `=value` or separate-value form, before `--`).
   - Extended `a_test_path_the_tests_gate_cannot_run_is_refused_by_name_before_any_gate_runs` (`packages/supervision/rust/tests/land.rs:942`) to verify `cases.mjs` + `cases.ts` pass, `thing.rs` is still refused `land-test-unrunnable` before any gate runs, and a `node --import ...` loader gate accepts `cases.tsx`.
2. **`when`-glob gate filtering in `check_tests` (`packages/supervision/rust/src/land.rs:1603`)**:
   - `check_tests` now takes `changed: Option<&[String]>` and applies `any_matches(changed, &gate.when)` on both branch-land paths (`:2244` unslotted gating, `:2386` slotted gating) so `{tests}` gates skipped by `run_gates` do not refuse `--test` paths.
   - On the `--paths` land path (`paths_attempt` at `:3293`), `writes` is not assembled yet before door writes (`run_gates` runs later in `paths_commit` at `:3966`), so `paths_attempt` passes `None` and judges every `{tests}` gate. Extended `a_test_path_the_tests_gate_cannot_run_is_refused_by_name_before_any_gate_runs` to prove a `when`-skipped `node` gate does not refuse `only.rs`.
3. **Neutral test env var (`packages/supervision/rust/tests/land.rs:957`)**:
   - Renamed `FGOS_PHASE_05=1` to `LAND_GATE_ENV=1`.
4. **Spec updates (`docs/platform/supervision/spec.md:236`, `:348`)**:
   - Updated the failure-mode row and 2026-12-08 decision-history entry to document `.ts`/`.mts`/`.cts`, the loader-flag bypass, and branch `when`-filtering vs `--paths` checking all `{tests}` gates before door writes.

## Review verdict (`check_tests` ordering across all three land paths)

Verified in `packages/supervision/rust/src/land.rs` that `check_tests` runs before `run_gates` on all three land paths:
- Unslotted branch land: `check_tests` at `:2244` (previously `~2201`) precedes `run_gates` at `:2246`.
- Slotted branch land (`drive`): `check_tests` at `:2386` (previously `~2343`) precedes `run_gates` at `:2391`.
- `--paths` land (`paths_attempt` -> `paths_commit`): `check_tests` at `:3293` (previously `~3250`) precedes `paths_commit` and `run_gates` at `:3966`.

### Verification after review fixes

- `cargo fmt -- packages/supervision/rust/src/land.rs packages/supervision/rust/tests/land.rs`: exit 0.
- `cargo test -p fgos-supervision --test land`: 147 passed, 0 failed, 0 ignored.

## Probe test reads the machine's global config (a_harness_probe_that_does_not_record...)

Status: FIXED in the test; the scratch-HOME reproduction was not run (see Reproduction).

Fix: the test body now runs through the existing `hermetic(module_path!(), <test name>, false, body)`, a child of the test binary with a scratch HOME, so no machine global config is read. `hermetic` became `pub(crate)`, and `unit_run_host::tests` and `tests::run_unit` became `pub(crate) mod`; no second helper, no production change.

Counts, normal HOME: `wiring::dispatch_subs` 23 passed (before and after); `wiring::unit_run_host` 49 passed, 0 failed.

Reproduction: NOT run. A gemini-only `modelPolicies` config was written to `.fgos/runtime/tmp/gemini-home/.fgos/config.yaml`, but this session's permission layer refused every command that sets `HOME` for cargo (`HOME=... cargo`, `env HOME=... cargo`), so neither the before-change failure nor the after-change pass under that HOME was observed. Run `HOME=<worktree>/.fgos/runtime/tmp/gemini-home cargo test -p fgos --bin fgos wiring::dispatch_subs` to prove it.

Earlier status, kept for the record: BLOCKED on isolation; no test edit made.

Cause chain, read from source. The test passes in this confined worktree (1 passed), where HOME holds no global config, so the red land run was not reproduced here.

- `probes::probe_one_account` (apps/fgos/src/wiring/dispatch_subs/probes.rs:468) pins the test's `cfg` as `runner_config` and calls `execute_assignment`.
- `execute_assignment` (packages/execution/engine/src/assignment_runner/execute.rs:386-390) gives the legality check a `load_runner_config` closure. It reaches `read_snapshot` (apps/fgos/src/wiring/dispatch_decide.rs, `fn read_snapshot`): project over GLOBAL over standard.
- The global layer is `<home>/.fgos/config.yaml`. Home comes from `home_from_os` (packages/holder-lock/rust/src/state_root.rs:55): env `HOME`, else `USERPROFILE`. No other env var or path selects it.
- A machine whose global config defines modelPolicies for gemini only leaves openai with no standard cell, so `tier-cell-missing` (packages/seat-binding/rust/src/rank.rs:289) fires before the `host-unavailable` path.

Isolation: dispatch_subs/tests.rs has no HOME or global-config helper. The only existing one is `hermetic` in apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs:34, which re-runs the test in a child process with a scratch HOME. It is `pub(super)` to that module and tied to a bwrap/git scratch. In-process `set_var("HOME")` would race parallel tests. Reaching `hermetic` needs a write outside this scope; a second helper was forbidden.

needsWrites: apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs (line 34, visibility) and apps/fgos/src/wiring/unit_run_host/tests/mod.rs (re-export to dispatch_subs tests).

## Criterion 14: a red check gate names its repair

Problem: a land refused 35 minutes into the gates because `cargo fmt --all --check` was red, and the operator learned the repair only after reading the log.

Design (`packages/supervision/rust/src/land.rs`, `run_gates` and `check_repair_command`):

- `land.gates` already run in config order and stop at the first red one; the cheap-first order is set in `.fgos/config.yaml` by a later phase. The census is regenerated before gates, so it is not a gate concern.
- When a gate fails and its configured `run` text has `--check` as a whole whitespace-separated argument, the `land-gate-failed` detail gains a last line `repair: <the same command with the --check token removed>` (`cargo fmt --all --check` gives `cargo fmt --all`). A gate without that token gets no repair line.
- Why no config key, verb or `Gate` field: the criterion forbids a new mechanism. The repair is derived from the gate itself, so the configured command stays the one source and no command name is hardcoded in the door. The comparison is on the configured `run` text, before placeholder substitution.
- `land-test-unrunnable` behaviour is unchanged.

Proof: `a_red_check_gate_stops_the_gates_after_it_and_names_its_repair_without_check` in `packages/supervision/rust/tests/land.rs` (a red `--check` gate, then a gate that writes a marker: refused `land-gate-failed`, detail names the gate and the repair without `--check`, marker absent; a red gate without `--check` names no repair).

Counts: `cargo test -p fgos-supervision --test land`: 148 passed, 0 failed, 0 ignored (147 before plus the new test). `cargo fmt -p fgos-supervision`: clean.
