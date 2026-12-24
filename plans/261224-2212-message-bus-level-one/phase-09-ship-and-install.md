# Phase 09: The release ships and installs message-bus
Parked: the install door it extends comes with fgosd; lifts: 261224-1547-fgosd-machine-daemon

Capability: `code:implement`. Decisions D6, D10.

## Inputs

- Phase 8; how the `fgosd` plan added `entries.fgosd`, its install door and its doctor rows (follow that file set).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `entries.messageBus` in the release manifest, omitted when absent, so older manifests keep their digest. The builder stages
   `bin/fgos-message-bus`; the test harness and the glibc check cover it.
2. The door that installs `fgosd` also installs this file beside it, from the same release and under the same lock, and puts back both
   together. Each file is compared by its own digest, so a release that changes only `message-bus` replaces it and restarts that part,
   and only from a strictly newer release, by the rule `fgosd` has. A `message-bus` that cannot start never makes a good `fgosd` be rejected. Uninstall removes it.
3. Doctor row `message-bus`, a warning only and with no fix: not running while enabled; a confirmed other machine but no `tailscale`;
   a confirmed machine never reached. With no confirmed other machine it passes.
4. Tests: a manifest with and without the entry; install, replace, put back, uninstall; each doctor case.

## Verify

`cargo test --locked -p fgos-distribution`,
`node scripts/run-tests.mjs test/rust-host/release-tree.test.mjs test/setup/doctor-registry.test.mjs`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; the entry is optional for every reader.
