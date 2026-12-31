# Remove the checkpoint

Capability: `code:implement`. Decision D3. Criterion 8 of [plan.md](plan.md), its code half.

## Inputs

- Everything that names the old path: `rg -l 'backlog checkpoint|backlog_checkpoint|work-item-checkpoint|pending-files' apps packages core`.
- `backlog_print.rs` as phase 8 left it. `packages/holder-lock/contracts/lock-registry.v1.json`: how a retired lock is recorded.

## Files it may write

The footprint of phase 9 in `plan.md`.

## Steps

1. Move what other modules still use (`artifact_facts`, `widen_refusal`, the record port) to the module that owns it, in a commit of its own.
2. Delete `backlog_checkpoint.rs`, its test file, the reverse load inside `session write`, the pending row files, the render ledger and the `work-item-checkpoint` lock. A pending row file an old release left is still read by `import --text`.
3. For each deleted test name the test that owns the behaviour now, or say the behaviour is gone. Write the list to the commit message.
4. Remove the `checkpoint` verb from the manifest, the routes and the door contract. Old command answers `unknown` like any other word; no alias.
5. Permissions: remove `backlog checkpoint` and `plans/backlog/*` from every persona. The planner and the supervisor keep `plans`, which still covers these files; a hand edit there is left alone and named by the print. Allow `backlog print` for the supervisor and the secretary only and deny it for the others, so that no owner question is filed.
   `session write` on a printed file is refused and names the `backlog set` command. No other permission changes.
6. Update the component model's row for the removed lock and module.

## Verify

```bash
cargo test -p fgos --test session_write_publish
cargo test -p fgos --test backlog_door
cargo test -p fgos --test supervision_verbs
cargo test -p fgos-session-host
cargo test -p fgos-holder-lock
cargo test -p fgos-land
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green, and the `rg` of Inputs finds in `apps` and `packages` only the reader of an old release's pending row files.

## Rollback

Revert the phase's commits on the plan branch.
