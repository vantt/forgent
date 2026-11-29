# Phase 3: Diagnose and fix write-git-unavailable

Serves acceptance criterion 5 (R8, owner question q-n3ewcrasqv). Capability: `code:debug` for steps 1-2, then
`code:implement`.

## Inputs

- Discussion rows R8, E9.
- `apps/fgos/src/wiring/session_write_publish.rs` `open()`: `GitDriver::new(&state)` and `resolve_repo` both map to
  `write-git-unavailable` with `e.cause` only.
- `packages/git/rust/src/driver.rs` `GitDriver::new` (line ~272) and `fgos_holder_lock::state_root()`.
- Supervisor head logs under `.fgos/assignments/head-supervisor-forgent-*/runs/*/supervisor.log` for the refusal lines.

## Files it may write

apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs,
packages/git/rust/src/driver.rs, plans/261129-0800-confined-heads-locks/reports/.

## Steps

1. Reproduce from the run supervisor of a head: grep the supervisor logs for `write-git-unavailable` and its
   detail; then reproduce in a test with the state root the run supervisor sees (env, cwd, state root resolution).
2. Write `reports/write-git-unavailable-diagnosis.md`: the root, the evidence, why it failed outside the cage.
3. Fix the root in the owning file. If the root is outside this footprint, widen through `fgos supervisor widen`.
4. Make the refusal name which step failed (`driver` or `resolve-repo`) and carry the underlying error with its
   code, so the next one is diagnosable from the reply alone.
5. Owning proof: one case in `apps/fgos/tests/session_write_publish.rs` that reproduced the root and now passes,
   and one that asserts the refusal carries the cause.

## Verify

```bash
cargo test -p fgos --test session_write_publish
cargo test -p fgos-git
```

Pass: green; the diagnosis report names a root backed by a reproduction.

## Rollback

Revert the phase's commit.
