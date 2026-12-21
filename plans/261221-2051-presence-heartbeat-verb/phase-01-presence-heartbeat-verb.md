# Phase 1: Add the presence heartbeat verb and stop mailbox sync publishing

## Files this phase may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/mailbox_sync.rs`, `apps/fgos/src/routing.rs`, `apps/fgos/tests/supervision_verbs.rs`, `packages/host-runtime/contracts/command-manifest.json`, `packages/host-runtime/contracts/command-routes.json`, `test/rust-host/vectors/envelope/version.json`, `docs/platform/scheduler/spec.md`, `docs/platform/supervision/spec.md`, `changelog.d/261221-2100-presence-heartbeat-verb.md`.

## Steps

1. Add `Verb::Heartbeat` (`fgos presence heartbeat`, route `presence`, operation `watcher.tick`) calling `heartbeat_if_due` once.
2. Delete the call in `mailbox_sync.rs`.
3. Add the manifest and route rows and the `presence` word to the version vector.
4. Update the two spec lines and add the changelog fragment.

## Verify

`cargo test -p fgos --test supervision_verbs presence` and the node test of the command routes pass.

## Rollback

Revert the land commit.
