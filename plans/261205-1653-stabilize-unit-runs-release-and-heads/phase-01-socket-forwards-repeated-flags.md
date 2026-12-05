# Phase 1: Every repeated flag reaches the worker through the request socket

Capability: `code:implement`. Row: `p-45ttz25w25`.

## Facts

`Call::new` in `apps/fgos/src/routing.rs` parses a head's argv with `parse_args`
(`packages/host-runtime/rust/src/cli_args.rs`), which keeps only the last use of any flag outside
`REPEATABLE_FLAGS` (`context-ref`, `param`). The `run` arm of `confined_head_call_with_reader` then reads
`list("writes")` and gets one path, so a head's `fgos run --writes a --writes b` hands the worker only `b`. `land
--paths` and `--test` read the same way. `supervisor widen --path` was fixed by re-parsing with
`parse_args_repeating(&cli_args[1..], &["--path"])`.

## Files

`apps/fgos/src/routing.rs` (code and its in-module tests).

## Steps

1. The `list` closure of `confined_head_call_with_reader` reads repeated flags through `parse_args_repeating` for
   `--writes`, `--paths` and `--test`, the same call the widen arm uses; no second parser.
2. Tests next to `a_widen_call_builds_its_plan_phase_every_path_and_criterion`: `run` with two `--writes`, `land`
   with two `--paths` and two `--test`, each forwarded whole.

## Verify

`cargo test -p fgos routing` passes; the new cases fail on the old code.

## Rollback

Revert the phase commit.
