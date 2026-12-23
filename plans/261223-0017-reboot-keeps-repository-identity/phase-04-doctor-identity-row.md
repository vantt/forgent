# Phase 4: Doctor reports and repairs an identity mismatch

Capability: code:implement

## Inputs

- `plan.md`, acceptance criterion 4 and section Risks.
- `repair` from phase 1 and the unjudged store reader from phase 3.
- `apps/fgos/src/wiring/doctor/git.rs` (as phase 2 left it) and `doctor/event_store.rs`.
- `git show 045231e47b --stat`: the files an earlier new doctor row touched.
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` section 3 (what a row may fail on) and its lists.

## Files

`apps/fgos/src/wiring/doctor/git.rs`, `apps/fgos/tests/cli_tests.rs`, `packages/distribution/contracts/doctor-registry.v1.json`,
`test/setup/doctor-registry.test.mjs`, `docs/platform/git/spec.md`,
`docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`,
`docs/how-to/install-fgos-in-a-project-and-use-doctor.md`.

## Steps

1. Add row `git-common-dir-identity` (owner `rust:git`, scope `machine`) before the other git rows. It reads the names
   directly and must not need the repository inspection, which fails in exactly this state. It passes when store and
   journal names are accepted, and otherwise names the recorded and the present identity and the fix.
2. Add the fix of the same id, listed after `git-driver-directories` and before `git-wal-dir`, so one `doctor --fix` can go
   on to the journal and the mappings. Its `repairs` names the new row, `git-operation-journal` and `git-repository-config`.
3. The fix requires the machine id in `store.json` to be the present one, then calls `repair` with the store's name and every
   chain's name. With another machine id, another inode, or no `store.json` to prove the machine, it changes nothing and
   says why. Its message names both identities.
4. The fixes of one run share a remembered event-store context. Do not fill it before the identity is repaired, or the
   mapping fix judges old facts.
5. Tests beside the existing doctor tests: a renumbered repository fails the row, one `doctor --fix` repairs it and a second
   changes nothing; a copy, another machine id and a missing `store.json` are each left alone with their reason.
6. When every name is accepted but no record counts (for example because `<common dir>/fgos` is group-writable, so `ensure`
   writes none), the row passes and its message says that the next renumbering would refuse the repository, and why. When
   `identity.json` is unsafe or cannot be read, the row fails and names the path and what to correct (owner, mode or link);
   the fix does not replace such a file. Test both.
7. Update the row and fix tables, counts and lists in the three documents; the git spec now says four registered fixes.

## Verify

`cargo test -p fgos --bin fgos doctor::git` (or the crate's own target) and
`node scripts/run-tests.mjs test/setup/doctor-registry.test.mjs` pass, then
`fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit.
