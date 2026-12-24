# Phase 04: The services: rules and delivery

Capability: `code:implement`. Decisions D2, D4. The rule half of criteria 2, 7 and 8.

## Inputs

- Phase 1; `activated_host_bin` in `packages/host-runtime/rust/src/activation.rs`; `packages/process` for starting a child.

## Files it may write

`packages/message-bus/rust/service`. No new dependency: phase 1 already named them.

## Steps

1. `decide.rs`, pure, with the clock passed in: what to send, deliver, merge, drop or give back. The link is a port here; this crate has no network
   code.
2. Slots: up to 4 `mail` deliveries at once, one `notice` per project, one `status`. No channel takes another's slot. `mail` goes in batches of up to
   20 per process and is sent again every 2 s until its 30 s are over.
3. Merge rule for `notice`, key project: a receiver that has not said `began` absorbs every new notice; after `began` one more may wait. A waiting one
   starts at the earliest 5 s after the previous start. For `status` the key is source machine and kind, so link lost is never replaced by
   another machine's status.
4. Limits per peer: 20 items a second with a burst of 100, and a bounded queue; what is over answers `queue-full`.
5. `deliver.rs`: start the project's active release with the environment of its project entry. An item is accepted from a peer, and sent to one, only for a project
   in which that peer's bridge record was found. With several clones of one project: a notice goes to each; mail is tried on each until one does
   not answer `not-ready`. An answer goes back to the directory the item came from.
6. A child that ends with an error, or prints no valid answer, counts as `not-ready`; this is how a project on an older release looks. That release is not tried again
   until the project activates another. A delivery over 20 s is ended, except `notice`.
7. Tests with a fake clock and a fake link: each rule above; four projects with waiting notices do not delay mail; ten notices before `began` make one run,
   ten after it make one more; a project not shared with the peer; two clones; a full outbox; an unknown channel.

## Verify

`cargo test --locked -p fgos-message-bus` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; nothing starts the services.
