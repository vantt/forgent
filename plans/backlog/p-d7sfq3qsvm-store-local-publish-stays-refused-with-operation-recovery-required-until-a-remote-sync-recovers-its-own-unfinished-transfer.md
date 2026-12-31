---
id: p-d7sfq3qsvm
title: Store local publish stays refused with operation-recovery-required until a remote sync recovers its own unfinished transfer
status: proposed
area: store
workType: bug
created: 2026-12-29
createdBy: agent:claude-nq7s@fg-server2
---

# Why

On fg-server2 on 2026-12-29 mailbox sync logged `store-io: Git: blocking operation remote-3919173-1798532091239352748-3: operation-recovery-required` repeatedly until a later remote sync settled it. The id was an unfinished fetch under the current lock and by the same writer. Two other ids repeat 444 and 967 times in .fgos/runtime/mailbox/sync.log, so it recurs. From reading the code, not reproduced: the store's local publish path recovers only local swaps, never its own transfers (packages/store/rust/git/src/local.rs:233; remote recovery is in lib.rs:222).

Seen again on fg-server, 2026-12-30 17:28 to 2026-12-31 08:59 (+07), and worse: a later remote sync did not settle it. The remote sync itself was refused with `blocking operation remote-1601433-1798626503019771004-3: operation-recovery-required` (last tried 2026-12-31 08:58), so nothing was published for about 15 hours, with 198 events unsealed. The process that started the transfer was gone; the operation's writer is the store id, not a process. `fgos git recover` by the supervisor settled it in 2 seconds and the next sync published everything. The fetch before the stall failed with `store-io: Git: No such file or directory (os error 2)`; the cause of that is not known.

# Done when

An unfinished transfer of the same writer no longer keeps local store writes refused until some later remote sync, proven by a test that leaves one behind.

# Notes

Separate from the old mail-body record refusal fixed by plans/261229-1945-mail-body-blocked-publication.
