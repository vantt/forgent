# Phase 1: Profile the status, then read the journal once

Capability: code:implement

## Inputs

- `plan.md` of this directory: Acceptance criteria, Design (the fix table) and Risks.
- `packages/git/rust/src/incidents.rs`: `read_git_status`, `journal_facts_with`, `pending`, `worktree_recovery_facts`.
- `packages/git/rust/src/recovery.rs`: `list_pending`, `list_retained_land`.
- `packages/git/rust/src/wal.rs`: `scan_with`, `retained`, `active`, `inspect`, `compacted`, `ScanEntry`, `Backlog`.
- `packages/git/rust/src/worktree.rs`: `inspect_worktree_orphans`.
- `docs/platform/git/spec.md`: "Verified scan and counting scan", and the section 20 entries of 2026-12-11 and 2026-12-15.

## Files

- the four source files above
- `packages/git/rust/tests/incidents.rs`
- `packages/git/contracts/mutation-census.v1.json` (generated)
- `docs/platform/git/spec.md`
- `changelog.d/261224-0746-git-status-reads-the-journal-once.md` (new)
- `plans/261224-0746-git-status-one-journal-scan/reports/profile.md` (new)

## Steps

1. **Profile before.** In a head session the installed `fgos` only forwards to the host, which stops it at 60 seconds, so
   it cannot be traced there. Write a small example program in the worktree that calls `read_git_status` on the main
   checkout with a temporary state root, and add temporary timers around each part and around each Git command of the worktree check, printed as each one ends, so
   a stopped run still leaves figures. Record CPU time apart from wall time, because this is a debug build. Commit neither. Run it twice in a
   row, and once under `strace -f -y -e trace=openat` for the counts (successful opens only; `-y` shows the real path behind
   `/proc/self/fd`). Give each run a time limit of 10 minutes, run one at
   a time, and note `/proc/pressure/io`. If `some avg60` is over 20, still record the counts, and repeat the timing
   later. Write the figures to `reports/profile.md`.
2. **Read once.** Add an inner form of the scan for a status that keeps the chain it already inspected for each entry, and
   says whether an entry came from the ledger. `Wal::scan` and `Wal::scan_counts` stay as they are for other callers. Give `list_pending` and `list_retained_land` an inner form that takes a finished scan; the public forms
   scan and call it. `read_git_status` scans once and passes the result to all four parts.
3. **Keep the failure rules.** An error on an operation directory's entry fails the pending, retained Land and worktree
   parts, as today; that includes a damaged ledger entry whose operation directory still exists. An error on an entry
   found only in the ledger fails the pending and retained Land parts, not the worktree part. A
   repository without a journal still reads empty. Write the test of criterion 3 first and see it
   pass on the old code.
4. **Profile after**, the same way. Apply the fix table of the plan's Design until both runs are under 8 seconds or
   no row is left. Touch `worktree.rs` only if its row applies.
5. **Remove** the example program and the timers. `git status` in the worktree shows only the files above.
6. **Document.** In the spec, say in "Verified scan and counting scan" that a status verifies the ledger once and shares
   that reading; add the section 20 entry with the figures. Write the changelog fragment (`- Fixed: ...`).
7. Run the project's `verify.regenerate.run` (`.fgos/config.yaml`). Never edit the census by hand.

Write no plan id, phase number or finding label in code comments or test names.

## Verify

- `cargo check -p fgos-git --all-targets` after each edit, `cargo clippy -p fgos-git --all-targets` once at the end.
- `cargo test -p fgos-git` passes.
- `fgos coding test run --base <branch point>` shows no new red. It covers the callers in land, the Node addon and the host.
- `fgos coding authority check --diff <branch point>` passes.

Two cargo builds that share a target directory cannot run side by side; the authority check can run beside a build.
Tests already red at the branch point are compared by name, never by count.

## If the target is not met

When no row is left and the second run is over 8 seconds, stop. Report the profile and the remaining largest part, and
ask the owner by the run-time ask rule: criterion 5 is `core`.

## At close

The closing report carries the live proof of criterion 5: owner supervisor, on fg-server2, due 24 hours after the release
that carries this plan is activated, with the retries of the plan's Beyond the rule. The lead asks the secretary to open
its row.

## Rollback

`git revert` of the phase commit.
