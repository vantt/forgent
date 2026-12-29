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

# Done when

An unfinished transfer of the same writer no longer keeps local store writes refused until some later remote sync, proven by a test that leaves one behind.

# Notes

Separate from the old mail-body record refusal fixed by plans/261229-1945-mail-body-blocked-publication.
