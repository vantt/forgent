# Phase 01: Component, channel contract, outbox, host door

Capability: `code:implement`. Decisions D2, D4, D10. Prepares every later phase; the dependency half of criterion 9.

## Inputs

- `plan.md` (Facts, Approach); discussion section 6; `core/skills/_shared/write-door.md` before creating the spec.
- Commit `f581ac3b4a` for the file set of a new component; `packages/mailbox/rust/core` and `store` for two crates in one component.
- `core/config-schema/gateway.schema.yaml` for a `global-only` section; the commit that added `core/config-schema/coach.schema.yaml`
  for the files a new section touches.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Declare the component with `fgos coding authority declare --kind component --approved-by discussion:ds-tavwapf4xk#D2` and the
   contract `message-bus/channels.v1`; then `render` and `check --diff <branch point>`. Add the machine locks
   `message-bus` and `message-bus-open` under `<state root>/locks/`.
2. `packages/message-bus/contracts/channels.v1.json`: the three channel rows of the plan, the item file, the answer, the hello, the
   frame limits, and the refusal words (`not-running`, `unknown-channel`, `too-large`, `expired`, `queue-full`, `not-ready`,
   `unreachable`).
3. The three packages `link`, `service` and `program` join the workspace with their dependencies named; `link` and `program` are empty here. In the
   service crate `item.rs` and `outbox.rs`: write an item by temporary file and rename, list oldest first, take, expire, cap at 500 items per
   project (the oldest `cast` goes first). `submit` looks at the lock `message-bus-open` first and answers `not-running` when it is free. It never
   blocks and never fails its caller.
4. Config section `messageBus` with one key, `enabled` (default `true`, `global-only`).
5. Host door `fgos internal message-bus deliver`, dispatched in `main.rs` beside the other internal routes. `message_bus.rs` reads
   the items, picks the module by channel and prints one answer per item. `mail.rs`, `notice.rs` and `status.rs` answer
   `not-ready` until phases 5 and 6 fill them.
6. `docs/platform/message-bus/spec.md`: purpose, how it differs from mail, what it must not own, services, channels, trust,
   limits, failure.
7. Architecture test: the link crate names neither the service crate nor any fgOS receiver; `fgos` does not depend on the link or program crate outside
   its tests; none of the three names the path of the machine key.

## Verify

`cargo test --locked -p fgos-message-bus -p fgos-message-bus-link`, `fgos coding authority render --check`,
`node scripts/run-tests.mjs test/architecture.test.mjs`, and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; nothing calls the door.
