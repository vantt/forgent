# Phase 3: A mapped spawn always reports its exec error

Capability: `code:implement`. Row: `p-3cqqsdefmb`.

## Facts

`with_command` in `packages/process/rust/src/mapped.rs` (about :376-383) reserves only the target slots that are free
when it checks. If another thread closes a slot after the check, `Command`'s exec-error pipe can land there and is
overwritten by `dup2`, so spawning a missing program returns Ok. Owning test:
`with_command_closes_leaks_and_gaps_without_a_close_loop_and_reports_exec_errors` (about :1070). Found in the tier-2
gate (`plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/lead-261203-1510-tier-2-closing-report.md`, run 9).

## Files

`packages/process/rust/src/mapped.rs` (code and its in-file tests).

## Steps

1. In `pre_exec`, refuse when a target slot is open, close-on-exec and not one of the sources (that slot is the error
   pipe); the parent then puts a placeholder on the now-free slot and spawns once more. No loop beyond that one retry.
2. Test: a thread closes a slot between the check and the spawn, and spawning a missing program still returns the exec
   error.

## Verify

`cargo test -p fgos-process mapped` passes; the new case fails on the old code.

## Rollback

Revert the phase commit.
