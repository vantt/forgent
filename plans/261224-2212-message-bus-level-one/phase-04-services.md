# Phase 04: The services: rules and delivery

Capability: `code:implement`. Decisions D2, D4. The rule half of criteria 2, 7 and 8.

## Inputs

- Phase 1; `activated_host_bin` in `packages/host-runtime/rust/src/activation.rs`; `packages/process` for starting a child.

## Files it may write

`packages/message-bus/rust/service`. No new dependency: phase 1 already named them.

## Steps

1. `decide.rs`, pure, with the clock passed in: what to send, deliver, merge, drop or give back. The link is a port here; this crate has no network
   code.
2. Slots: up to 4 `mail` deliveries at once, one `notice` per project directory, one `status`. No channel takes another's slot. `mail` goes in batches of up to
   20 per process and is sent again every 2 s until its 30 s are over, or until the peer confirms receipt.
   The receiver's answer comes back later as an item of its own; an id whose delivery is running is not delivered a second time.
3. Merge rule for `notice`, key project directory: a receiver that has not said `began` absorbs every new notice; after `began` one more may wait. A waiting one
   starts at once, unless three have started in the last 30 s; then they start 5 s apart. For `status` the key is source machine and kind, and there are two kinds: `machine` and `link`. The latest
   `link` state wins. The bus reports the link state of every confirmed machine when it starts and again each minute, so a lost delivery corrects itself; these items use any one project
   shared with that machine, or any listed one.
4. Limits per peer: 20 items a second with a burst of 100, and a bounded queue; what is over answers `queue-full`.
5. `deliver.rs`: start the project's active release with the environment of its project entry. An item is accepted from a peer, and sent to one, only for a project
   in which that peer's bridge record was found. With several clones of one project: a notice goes to each; mail is tried on each until one does
   not answer `not-ready`. An answer goes back to the directory the item came from.
6. Only the exact answer of a release without the door (`host-version-mismatch`) marks that release, and it is not asked again until the project activates another. Any other failure of a child
   is `not-ready` and is tried again after 30 s for a new item. A delivery over 20 s is ended, except `notice`.
7. Tests with a fake clock and a fake link: each rule above; four projects with waiting notices do not delay mail; ten notices before `began` make one run,
   ten after it make one more; a project not shared with the peer; two clones, the second not waiting for the first; one crash, then a delivery that works; a receiver that takes 5 s while other items pass; link state after a restart;
   a full outbox; an unknown channel.

## Verify

`cargo test --locked -p fgos-message-bus` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; nothing starts the services.
