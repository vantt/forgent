# Phase 3: Toolchain port for test selection and run

Capability: `code:implement`. Decision: D-ADR0098. Behaviour-preserving move (design principle 8: tests move, never
weaken; `fgos-coding-implement` "A move proves before it moves").

## Inputs

- `plan.md` Approach, "Toolchain port" and "EdgeReader and Toolchain".
- The port to copy the shape of: `domains/coding/rust/src/authority/check/edges.rs` (`EdgeReader`, `readers()`).
- `domains/coding/rust/src/test/{cargo,node,plan,run,select,depmap}.rs`, `domains/coding/rust/src/cli.rs`
  (`test_verb`: `node::discover_tests`, `cargo::workspace_crates`), `settings.rs` (`TestSettings`).
- The config value from phase 1: `startContext.languages` via `fgos_config::provider::effective_value`.
- Tests: `domains/coding/rust/tests/{test_cargo_adapter,test_run,test_verbs}.rs` and the in-module tests.

## Footprint

domains/coding/rust/src/test/**, domains/coding/rust/src/cli.rs, domains/coding/rust/tests/test_cargo_adapter.rs,
domains/coding/rust/tests/test_run.rs, domains/coding/rust/tests/test_verbs.rs, domains/coding/rust/tests/all.rs,
plans/261219-2224-coding-toolchain-port-rust-first/reports/plan-output-before-after.md

## Steps

1. Before any edit, on the plan branch: run `npm run fgos:dev -- coding test plan --base <branch point> --json` and
   one `--base` a few commits back that touches both Rust and `.mjs` files; save both outputs in the report.
2. Add `test/toolchain.rs`: the `Toolchain` trait (language id; discovery; reach of changed paths; the child spec of
   the run; `default_checks()` returning none for now; `lint_proposal()` returning none for now) and
   `toolchains(languages)`. Register it in `test/mod.rs`.
3. Make `cargo.rs` plus the cargo `ChildSpec` of `run.rs` the Rust adapter, and `node.rs` plus `runner_spec` the Node
   adapter, in their files (renames in a commit of their own if any).
4. Route `plan.rs` (`select_for`, `PlanInput.graph`/`all_tests`), `run.rs` (`job_shape`, `run_body`) and `cli.rs`
   through `toolchains(languages)`; the injected test seams (`Graph`, `RunPorts.spawn`) stay injectable.
5. Move the existing tests with their code; add no assertion-weaker copy. A test title that names `cargo.rs`/`node.rs`
   keeps naming the behaviour.
6. Re-run step 1's commands and record equal output (a diff of zero lines) in the report.
7. `rg -n 'cargo::|node::' domains/coding/rust/src --glob '!**/test/toolchain*' --glob '!**/authority/**'` finds no
   call site outside the adapters.

## Verification

- `cargo test -p fgos-coding` limited to the moved targets: `--test all` filters for `test_cargo_adapter`, `test_run`,
  `test_verbs`, plus `--lib test::`.
- `fgos coding test run --base <branch point>`; `fgos coding authority check --diff <branch point>`.
- Pass: both tests green, the before/after JSON equal, the `rg` empty.

## Rollback

Revert the phase commits on the plan branch; nothing outside the worktree changes.
