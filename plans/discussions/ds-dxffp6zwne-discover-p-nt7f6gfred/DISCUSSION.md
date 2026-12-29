---
id: ds-dxffp6zwne
title: "Discovery: macOS: the descriptor-anchored durable replace syncs its directory with plain fsync, not F_FULLFSYNC"
status: settled
source:
  - p-nt7f6gfred
created: 2026-12-25
case: wf-run-1798166473100-8da7ba45
---

# Discovery: macOS: the descriptor-anchored durable replace syncs its directory with plain fsync, not F_FULLFSYNC

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The gap is real and the fix is small and local. Dir::replace (lib.rs:603, not beneath.rs as the item says) ends with rustix fsync on the held directory descriptor, while sync_directory and the file sync use File::sync_all. The item's note that the mailbox store uses this door is wrong: the caller found is run-supervisor install_granted. Neither correction changes the Done-when.

## 4. Quyết định đã chốt

**D1**

> Sync the already held directory descriptor (for example through a clone turned into a File, then sync_all); do not reopen the directory by path, which would lose the descriptor anchoring.

**D2**

> A failure of that sync, including a failed clone, keeps step parent-fsync with installed = Created.

**D3**

> No new test: the flush is not observable, so tests/dir_replace.rs stays the owning behaviour proof.

## Hand-off

**Outcome (the item as written)**

> macOS: the descriptor-anchored durable replace syncs its directory with plain fsync, not F_FULLFSYNC
> 
> 
> # Why
> 
> packages/durable-file/rust/src/beneath.rs replace() syncs the file with File::sync_all (F_FULLFSYNC on Apple systems) but the directory with rustix fsync, which on macOS does not flush the drive cache. The rename can therefore be lost at power loss although the caller was told it is durable. The mailbox store uses this door. Read in source, not measured.
> 
> # Done when
> 
> On macOS the directory sync of TrustedDir replace uses F_FULLFSYNC like sync_directory in the same crate; Linux is unchanged; the durable-file tests pass on a macOS runner.
> 
> # Notes
> 
> Found while planning p-l3hszu75mw; the Git WAL does not use this door.

**Verify command**

> cargo test --locked -p fgos-durable-file

**Evidence**

> packages/durable-file/rust/src/lib.rs:644 - Dir::replace syncs the directory with rustix fsync(&self.0)
> packages/durable-file/rust/src/lib.rs:636 - the same function syncs the file with File::sync_all
> packages/durable-file/rust/src/lib.rs:460 - sync_directory opens the directory and calls File::sync_all (line 473)
> packages/run-supervisor/rust/src/head_request.rs:965 - install_granted calls Dir::replace
> packages/mailbox/rust/store/src/record/snapshot.rs:4 - the mailbox store imports replace_durably_observed, not Dir::replace
> .github/workflows/holder-lock-cross-platform.yml:140 - runs cargo test -p fgos-durable-file, and line 12 triggers it on packages/durable-file/**

Source: p-nt7f6gfred

discussion: settled
