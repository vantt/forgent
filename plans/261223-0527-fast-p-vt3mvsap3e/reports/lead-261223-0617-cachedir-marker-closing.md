# Closing report: an incomplete CACHEDIR.TAG is now completed

The fix is on main as `655298be99`. When `CACHEDIR.TAG` in a cargo cache is empty or holds only the start of the
signature, the next call of `write_cachedir_tag` completes it, so `cargo clean` accepts the cache again. A complete
marker, any other content, a symlink and a directory are left as they are.

The row suggested deleting the file when the write fails. Completing it also covers a killed process and markers already
broken on disk, and criterion 1 allows either.

## Criteria

1. Met. A new test covers an empty and a partial marker, plus the five cases that must stay untouched. The reviewer ran it
   against the old code, where it fails, as do two distribution tests. A real full disk was not reproduced.
2. Met as "no new red against the branch point `92b600f885`", with the deviations below.

## Verification of `663f9e7527`

| Check | Result |
|---|---|
| `cargo test --workspace`, run by the unit's harness | pass |
| Focused tests on the committed tip | `fgos-git` 1 passed, `fgos-distribution` 22 passed |
| Plan contract, authority, format, citations, mutation census | pass |
| Node, 103 affected files | 824 pass, 11 fail, 1 skipped; 24 heavy files are left to the release run |
| Compile check for Windows (gnu, msvc) and macOS | pass; nothing was executed there |
| Independent review | no blocking finding |

The seven files holding the 11 Node failures were run again in two clones, branch point and tip, each with its own complete
build. Both fail the same nine tests with the same errors, which come from the lead's sandbox: nested `bwrap` and the head
request socket. The other two (`instruction-projections`) need a writable checkout and pass in the clones.

## Deviations

- The branch was not rebased: the lead cannot write the worktree. Main had gained only files under `plans/`.
- `fgos coding verify` was not run, because a head cannot write its evidence. Its checks were run one by one.
- The case gate did not run. It refused `entry-milestone-stale` although nothing changed after the unit settled; the cause
  is unknown and recorded as friction. On a one-phase branch it would repeat the workspace run above.
- Validation took three runs: one lacked the required report lines, one found gaps in the brief. See `dispositions.md`.

## Left over

| Item | Where |
|---|---|
| Three inexact comments | row `p-lfac2clw5z` |
| Case `wf-run-1797978654959-775b48aa` is still open; a lead has no grant to close it | raised to the supervisor |
| The land kept `land-1271300-1797981459096976283-2` (`land-cleanup-deferred: operation-id-conflict`) | raised to the supervisor |
| Two scratch clones, 1.7 GB, in the lead's session folder; the delete guard refused their removal | raised to the supervisor |
