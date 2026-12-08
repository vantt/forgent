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
