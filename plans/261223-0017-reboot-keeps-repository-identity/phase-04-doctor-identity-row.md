# Phase 4: Doctor reports and repairs an identity mismatch

Capability: code:implement

## Inputs

- `plan.md`, acceptance criterion 4 and section Risks.
- `repair` from phase 1 and the unjudged store reader from phase 3.
- `apps/fgos/src/wiring/doctor/git.rs` (as phase 2 left it) and `doctor/event_store.rs`.
- `git show 045231e47b --stat`: the files an earlier new doctor row touched.
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` section 3 (what a row may fail on) and its lists.

## Files

`apps/fgos/src/wiring/doctor/git.rs`, `apps/fgos/src/wiring/doctor/mod.rs` (only the row and fix totals its registry test
asserts), `apps/fgos/tests/cli_tests.rs`, `packages/distribution/contracts/doctor-registry.v1.json`,
`test/setup/doctor-registry.test.mjs`, `docs/platform/git/spec.md`,
`docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`,
`docs/how-to/install-fgos-in-a-project-and-use-doctor.md`.

## Steps

1. Add row `git-common-dir-identity` (owner `rust:git`, scope `machine`: a changed disk number is the machine's environment, and no release
   causes or repairs it) before the other git rows. It reads the names
   directly and must not need the repository inspection, which fails in exactly this state. It passes when store and
   journal names are accepted, and otherwise names the recorded and the present identity and the fix. Off Linux the row
   passes without judging names: `accepts` knows only `<device>:<inode>` there, while a macOS store records a volume UUID,
   and `repair` is Linux only.
2. Add the fix of the same id, listed after `git-driver-directories` and before `git-wal-dir`, so one `doctor --fix` can go
   on to the journal and the mappings. Its `repairs` names the new row, `git-operation-journal` and `git-repository-config`.
3. The fix requires the machine id in `store.json` to be the present one, then calls `repair` with the store's name and every
   chain's name. With another machine id, another inode, or no `store.json` to prove the machine, it changes nothing and
   says why. Its message names both identities. The present machine id comes from the event store's own `machine_id`, with
   the git config key `fgos.machineid` that overrides the minted file; reading the file alone refuses a clone that sets it.
   Where the fix can change nothing (a copy, another machine id, no `store.json`, an unsafe record), the row sets its own
   `fix_command` naming the manual step: a row without one gets `fgos doctor --fix`, and an agent would repeat it for ever.
4. The new fix does not call `run.event_store()`: inside one `Run` that context is remembered, and the mapping fix after it
   would judge old facts. `NativeOwner::run_fixes` in `doctor/mod.rs` already gives each fix of a `doctor --fix` a fresh
   `Run`, so nothing in that function changes.
5. Tests in the module `doctor::git::tests`, beside the existing ones: a renumbered repository fails the row, one `doctor --fix` repairs it and a second
   changes nothing; a copy, another machine id and a missing `store.json` are each left alone with their reason; the
   three cases of step 6; a malformed record (the row fails, the fix replaces it, a write then succeeds); and a machine id
   set through `fgos.machineid`. A test that renumbers is `cfg(target_os = "linux")`: CI runs these on macOS and Windows.
   `apps/fgos/tests/cli_tests.rs` gets at most one test, that `fgos doctor` reports the row.
6. The row says when the repository is not protected yet, and never claims more than it read. Linux only: elsewhere no
   record exists by design and nothing is said about one.
   - No record counts and the journal's names were read and accepted: the row passes. Its message says that a renumbering
     now would refuse the repository, that the next write records the identity, and that a journal which holds only
     compacted receipts gets no record.
   - The journal's names cannot be read (for example `<common dir>/fgos` is group-writable, which `journal_names` refuses):
     the row judges the store's name alone. When it is accepted the row passes, and its message says that the journal's
     names were not checked, gives the read error, says that no record is written until that is corrected, and points to the
     directory fix or to what to correct. When the store's name is not accepted, the row fails as in step 1.
   - `identity.json` is unsafe or cannot be read: the row fails and names the path and what to correct (owner, mode or
     link); the fix does not replace such a file.
   A malformed record is none of these three: `load`, `accepts` and `ensure` all return an error for it, so every write is
   refused. The row fails and names the fix, and `repair` replaces the record.
   No change in `packages/git` is needed: `load`, `accepts` and `journal_names` are enough.
7. Raise the row and fix totals asserted in `doctor/mod.rs` by one each. The totals written in
   `setup-doctor-registry.md` are stale, so write the same totals the test asserts instead of adding one to the old text. Update the row and fix tables, counts and lists in
   the three documents; the git spec now says four registered fixes.

## Verify

`cargo test -p fgos --bin fgos doctor::`, `cargo test -p fgos --test all cli_tests::doctor` and
`node scripts/run-tests.mjs test/setup/doctor-registry.test.mjs` pass, then
`fgos coding test run --base <branch point>` shows no new red. The first runs the new tests of step 5; the second runs a
test in `cli_tests.rs`, whose name starts with `doctor`.

## Rollback

`git revert` of the phase commit.
