# Phase 1: One identity that survives a renumbering, used by the git journal

Capability: code:implement

## Inputs

- `plan.md`, sections Design and Acceptance criteria 1, 2 and 3.
- `packages/git/rust/src/wal.rs`: `repository_identity` (the function and the method), `with_filesystem`, `open_existing`,
  `begin`, `inspect`, `retained`.
- `packages/git/rust/src/worktree.rs`: `admin_identity` and its comparisons in `prune_owned_registration`,
  `unchanged_registration` and `repair_worktree_locked`.
- `packages/durable-file/rust/src/lib.rs`: `install_once`, `replace_durably`.
- `docs/platform/git/spec.md` sections 3 (worktree kinds), 10 and 20.

## Files

`packages/git/rust/**` (new: `src/common_dir_identity.rs`, `tests/common_dir_identity.rs`), `docs/platform/git/spec.md`.

## Steps

1. Add `src/common_dir_identity.rs` with the form as a pure function of filesystem type, filesystem id, device and inode,
   and a reader for an open directory (`fstatfs`) and for a path (`statfs`). macOS and Windows keep the forms they have.
2. In the same module add the record `<common dir>/fgos/identity.json` (fields in `plan.md`), Linux only:
   - `load`: the record if its `identity` is the present one, else nothing. A malformed file is an error, not nothing.
   - `ensure(common)`: creates the record with `install_once`, or replaces one that no longer counts, with the present
     `<device>:<inode>` in `aliases`. `journalIdentity` is that same text when `fgos/git/operations` exists, else the
     present form. It writes nothing when an existing chain carries another name, and nothing when `compacted` holds
     entries but no chain is left: a receipt keeps the name only inside a digest, so the present name cannot be confirmed.
   - `accepts(common, recorded)`: the rule "What is accepted" of the plan.
   - `repair(common, recorded_names)`: writes the record with those names as aliases when each has the inode of the common
     directory; otherwise it refuses and names the value that does not match. `journalIdentity` is the name the chains
     carry, or, with no chain left, the one recorded name given; if unfinished chains carry two names it refuses. It runs under the existing `repo-config` lock.
3. In `Wal`, take the identity from the record. The writing open calls `ensure`; the reading open only loads and, without
   a record, uses the present `<device>:<inode>`. `inspect` accepts a chain whose name `accepts` allows. `begin` stays strict.
   Load the record once per open, not once per chain.
4. `Wal::inspect` keeps the cause `repository-identity-changed`; where the inode matches, its detail names
   `fgos doctor --fix --only git-common-dir-identity`.
5. `admin_identity` writes the new form. Its comparisons with a recorded value accept `<device>:<inode>` when the inode is
   the same and the device is the present one or that of an alias. `creation_identity` is only shown, so it just follows.
6. Tests in `tests/common_dir_identity.rs`, plus the changed expectations in `tests/worktree.rs`:
   - the form for ext4, btrfs, another filesystem and a zero id;
   - a journal written under another device number opens, takes a new operation and recovers a pending one once the record
     holds that number; the bytes of the old records do not change;
   - without the record the same journal is refused, and `ensure` writes nothing;
   - a fresh repository gets the `fsid:` form as `journalIdentity`; a journal with only compacted receipts gets no record;
   - a copied repository with its record is refused;
   - a worktree removal recorded under an alias device finishes; one with another inode is refused.
   Build the "other device" state by seeding the record and the names before the first operation. Add no environment
   switch or test-only branch to the code.
7. Update sections 3 and 10 of the git spec and add one decision entry to section 20.

## Constraints found by validation

- `packages/git/rust/Cargo.toml` sets `autotests = false`: declare the new test file as a module in `tests/all.rs`, or the
  Verify filter selects nothing and passes. The module does not exist before this phase.
- `Wal::with_filesystem` reads the identity before it creates `<common dir>/fgos/`. The order becomes: create `fgos`, call
  `ensure`, create `git/operations`. After `operations` exists a fresh journal would wrongly get the device form.
- Phase 3 and the doctor use the module from other crates: declare it `pub mod common_dir_identity;` in `src/lib.rs`, with
  `ensure`, `accepts`, `repair`, `load` and the form of an open directory or a path as its public functions.
- `WalError::Untrusted` carries no text today and is also built in `Wal::begin` and `publication.rs`. Carry the detail of
  step 4 without changing the cause `repository-identity-changed` and without editing `publication.rs`.

## Verify

`cargo test -p fgos-git --test all common_dir_identity` and `cargo test -p fgos-git --test worktree` pass, then
`fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
