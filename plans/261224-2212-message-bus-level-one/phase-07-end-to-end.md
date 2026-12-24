# Phase 07: Whole path on one machine, three systems, key check review

Capability: `code:test`. Criteria 1, 2, 4, 6 (review), 10, and the end-to-end half of 3 and 8. Runs on the plan branch.

## Inputs

- Phases 1 to 6 merged; `.github/workflows/holder-lock-cross-platform.yml` for the runner set-up; the fixtures for an activated
  release that the `apps/fgos` tests already use.

## Files it may write

The phase row's footprint in `plan.md`; a fix in a source file of this plan goes through the widen door.

## Steps

1. `apps/fgos/tests/message_bus.rs`: two machines as two state roots and two clones of one local origin, real `fgos` and bus processes,
   loopback addresses from a stand-in `tailscale`. 100 mails one after another: print median and p99, require p99 under 2 s.
2. Stop one bus while mails are being sent, then let git carry the rest: every mail is there once. The same with the receiving side
   killed after recording and before answering.
3. `apps/fgos/tests/message_bus_notice.rs`: a land on one side starts the other's tick within 2 s; ten notices during a tick cause one
   more; status and link lost reach the register.
4. `.github/workflows/message-bus.yml`: Linux, macOS, Windows, no `continue-on-error`; both crates and `fgos-identity`. The two files
   above run where the mailbox itself is supported.
5. Key check review by a fresh agent that wrote none of it: `keys.rs`, `bridge.rs`, the checks in `mail.rs`, and how the usable set is
   replaced. It tries to get in with each kind of wrong key. Findings and dispositions go in `reports/key-check-review.md`; each
   accepted one is fixed and read again.
6. Closing gate, then the first land point.

## Verify

`cargo test --locked -p fgos --test message_bus --test message_bus_notice`, the workflow green on three systems for the pushed plan
branch (`gh run view <id>`; record the id), the review with no open finding, and `fgos release check --worktree <plan worktree>`
with `noNewRed`.

## Rollback

Revert the land commit.
