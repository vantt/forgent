# Phase 07: The whole path on one machine

Capability: `code:test`. Criteria 1, 2, 4, and the end-to-end half of 3 and 8. Runs on the plan branch.

## Inputs

- Phases 1 to 6 and 11 merged; the fixtures for an activated release that the `apps/fgos` tests already use; the UDP relay of phase 2's recovery test.
- `core/config-standard/mailbox.yaml`: 20 sends per sender, 12 per pair in 10 minutes, 10 waiting per sender, 50 waiting per recipient.

## Files it may write

The phase row's footprint in `plan.md`; a fix in a source file of this plan goes through the widen door.

## Steps

1. Set-up shared by both files: two machines as two temporary homes and state roots, two clones of one local origin, real `fgos` and bus processes (started through the
   program's library), loopback addresses from a stand-in `tailscale`.
2. `apps/fgos/tests/message_bus.rs`, speed: 100 mails from ten senders to five recipients, ten each, so the default limits hold and none is raised. The clock runs from
   the start of `send` to the answer stored at the sender. Print median and p99, require p99 under 2 s. Once with `mailbox.remote.bodyRef` off and once on.
3. Same file, nothing lost: stop a bus while mails are being sent; cut the link with the relay while mails are in flight (the library lets the test name the address and port
   a bus publishes, so traffic passes the relay); kill the receiving side after recording and before answering, and see the next mail use the link again. Then let git carry the rest: every mail is there once. Also all 100 by link first and the git ingest after.
4. Same file, two releases: a peer that does not know a channel, and a project whose active release has no `deliver` door. Mail arrives through git.
5. `apps/fgos/tests/message_bus_notice.rs`: a land on one side starts the other's tick within 2 s; ten notices during a tick the *scheduler's verb* started cause exactly
   one more; status and link lost reach the register.

## Verify

`cargo test --locked -p fgos --test message_bus --test message_bus_notice` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit.
