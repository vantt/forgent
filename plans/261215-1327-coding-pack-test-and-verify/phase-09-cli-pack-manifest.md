# Phase 9 — CLI, `pack.yaml`, changelog A

> Re-plan 261217: the `coding` route row forwards the whole prefix (`pack: coding`): no route data edit.

Wave 2. Depends on the contract of phases 7 and 8 (code against it; compile after merging them, or in phase 10).
One implementer.

## Context links
- Plan 2 phase 2: `domains/coding/rust/src/{main.rs,cli.rs}` (argv projection from the embedded `pack.yaml` through
  `fgos_host_runtime::cli_args::parse_args` and `fgos_host_runtime::packs`), envelope `fgos_host_runtime::envelope`,
  exit and stderr conventions (`fgos: error: …`), `pack.yaml` entry shape (`name`, `invoke`, `description`,
  `subcommands{…parameters,examples}`, `examples`, `prerequisites`)
- `packages/host-runtime/rust/src/cli_args.rs:98-160` (`parse_args` has no `--` handling: split first)
- Changelog scheme: `changelog.d/README.md`; name from `fgos convention name --json`
- <!-- Updated: Rebase on harden-next-round 2026-12-15 --> Harden `2a167d7ad7`: `packages/host-runtime/contracts/command-routes.json`
  and `command-manifest.json` are hand-edited data (no generator; `scripts/export-command-selectors.mjs` deleted;
  invariants are tests beside `apps/fgos/src/routing.rs` and `help.rs`). Plan 2 adds the one prefix row `coding`
  (`route_kind: domain-pack`, no `subcommands`; Plan 2 phase 8); the host checks a pack call's sub-verbs and flags
  against the `parameters` this phase declares in `pack.yaml` (Plan 2 phase 6 req 3), so every flag of `test` and
  `verify` must be declared there, and `test` and `verify` need no route or manifest edit.

## Requirements
1. <!-- Updated: Red Team 2026-12-15 --> `domains/coding/pack.yaml`: add verbs `test` (subs `plan` `--base --defer-over --json`; `run` `--base --only
   --defer-over --record` + runner args after `--`; `refresh` (args after `--`); `report`; no `build`) and
   `verify` (`--base --json`), each with a description, one example, and prerequisites ("`verify.tests` declared" /
   "`verify.checks` declared"). `invoke` strings `fgos coding test …` / `fgos coding verify …`. No permission rows
   (a head's call runs in its own cage, as `node scripts/test-affected.mjs` does today).
2. `src/lib.rs`: `pub mod settings; pub mod test; pub mod verify;`. `src/main.rs` dispatch `test`/`verify` to `cli.rs`.
3. `src/cli.rs`: split argv at the first `--` (rest = runner args), parse the rest of the flags from `pack.yaml`;
   `--base` default `FGOS_RELEASE_BASE` then `main` (B17); build `RunPorts` (real spawn, `fgos_holder_lock` queue,
   `<main>/.fgos/runtime`) and `VerifyPorts`; map refusals: settings errors and `node-runner-undeclared` → exit
   `precondition` with `fgos: error: <code>: <detail>` (also `artifacts-undeclared`, `verify-*`); usage → exit 2; `--json` wraps answers in `fgos.v1`.
4. `domains/coding/rust/Cargo.toml`: add only what the modules need and the crate lacks (`fgos-write-scope`,
   `sha2` if absent; `fgos-git`, `fgos-config`, `fgos-holder-lock`, `fgos-process`, `fgos-durable-file` already there
   per Plan 2 phase 2). No dependency on `apps/fgos`, `fgos-supervision`, `fgos-work-item`.
5. `changelog.d/<name A>.md`: Added `fgos coding test plan|run|refresh|report` and `fgos coding verify`;
   config keys `verify.checks`, `verify.tests.*`.

## Owned files
- Modify: `domains/coding/pack.yaml`, `domains/coding/rust/src/{lib.rs,main.rs,cli.rs}`, `domains/coding/rust/Cargo.toml`
- Conditional: if Plan 2's landed `coding` row in `packages/host-runtime/contracts/command-routes.json` enumerates
  sub-verbs or flags (`subcommands` / `subcommand_flags`) instead of forwarding the whole prefix, this phase owns the
  hand edit adding `test` and `verify` to that row (and only that row); check at start with
  `jq '.coding' packages/host-runtime/contracts/command-routes.json`.
- Create: `domains/coding/rust/tests/test_verbs.rs`, `changelog.d/<name A>.md`

## Tests (rows B17, B30, B31; one wiring proof per verb)
- Unit `cli::tests::the_base_defaults_to_the_release_base_then_main_and_an_explicit_base_wins`.
- Process (`env!("CARGO_BIN_EXE_fgos-coding")`, temp git repo with `.fgos/config.yaml` declaring a stub runner
  `[sh, -c, 'echo "$@" > args.txt', runner]`):
  `test_plan_json_answers_the_node_shape_in_an_envelope`, `test_run_passes_runner_args_after_double_dash_unchanged`,
  `an_unknown_flag_is_a_usage_refusal_and_runner_args_pass_after_double_dash`,
  `verify_exits_one_on_a_failing_check_and_zero_on_a_passing_one`.
  (`#[cfg(unix)]` where a shell stub is used.)

## Verify
```bash
cargo build -p fgos-coding
cargo test -p fgos-coding --test test_verbs
cargo tree -p fgos-coding --prefix none -e normal | grep -E '^fgos(-supervision|-work-item)? ' ; test $? -eq 1
```

## Done when
- The four verbs answer through the binary; help text comes from `pack.yaml` (Plan 2 renderer, no new code).
