# Phase 1: Carry the reviewed drain rule onto main

Parked: waits for the owner to approve the run frame (8 dispatches, 3 of them writing); lifts: q-sqxoaegp7d

Capability: code:implement

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design.
- Commit `292f77d547` (branch `261224-0020-fast-p-fkbm6ao62y/plan`), with fork point `2e101807c3`. Read it with
  `git show` and `git diff`; never write in its worktree.
- `packages/git/rust/src/wal.rs`: `drains_by_housekeeping`. `packages/git/rust/src/publication.rs`:
  `TRANSFER_ID_PREFIX`, `transfer_finish`, `admit_pending`.
- `docs/platform/git/spec.md`: the item that starts `- **Compaction.**`, and section 20.

## Files

- `packages/git/rust/src/wal.rs`
- `packages/git/rust/src/publication.rs` (the comment of `TRANSFER_ID_PREFIX` only)
- `packages/git/rust/tests/incidents.rs`
- `packages/git/contracts/mutation-census.v1.json` (generated)
- `docs/platform/git/spec.md`
- `changelog.d/261224-0020-claim-transfer-chains-leave-the-git-journal.md` (new)

## Steps

Work on a new branch from the current main, not on the old branch, whose history holds merges of main.

1. Run `git diff --quiet 2e101807c3 HEAD -- packages/git/rust/src/wal.rs packages/git/rust/src/publication.rs packages/git/rust/tests/incidents.rs`.
   Exit 0 means main has not touched them: write the version of `292f77d547` over each. Otherwise apply
   `git diff 2e101807c3 292f77d547 -- <file>` for each changed file and resolve by hand, keeping main's changes.
   Then correct one comment: the one on `drains_by_housekeeping` says recovery still needs a chain with an unknown
   outcome. It does not (`list_pending` skips a chain that has an outcome). Say that the chain is kept as evidence.
2. Take the changelog fragment from `292f77d547` as it is.
3. In the git spec, apply only the old branch's own two edits: the Compaction sentences on when a transfer is finished,
   and the new section 20 entry. In the Compaction item, split the sentence on unfinished transfers: a chain with no
   outcome stays for `fgos git recover`; a chain with an unknown outcome stays as evidence and no verb settles it. Keep every section 20 entry main has. In the new entry, name the plan
   `261224-0717-git-journal-drains-finished-transfers`.
4. Show that the proof bites: with the old `drains_by_housekeeping` in place, the owning test of criterion 1 fails.
   Put the new rule back and see it pass. Quote both results.
5. Run the project's `verify.regenerate.run` (`.fgos/config.yaml`). Never edit the census by hand.

Write no plan id, phase number or finding label in code comments or test names.

## Verify

- `cargo test -p fgos-git` passes.
- `fgos coding test run --base <branch point>` shows no new red.
- `git diff 292f77d547 HEAD -- packages/git/rust/src/wal.rs packages/git/rust/src/publication.rs packages/git/rust/tests/incidents.rs`
  shows only the corrected comment when step 1 answered 0.

The first and third commands do not depend on each other and can run side by side. Two cargo builds that share a target
directory cannot.

`node scripts/run-tests.mjs` needs a Git addon that a confined worker cannot write (`git-addon-unavailable`). Node tests
that hit this are proven on the host by the closing gate, `fgos release check --worktree <path>`; the result says which.
Known red before this change: 12 tests of `cargo test -p fgos --bin fgos` in a confined session, 8 of them row
`p-o6jwhzcwkp`. Compare by test name against the branch point, never by count.

`fgos coding verify` may have no grant for a lead (plan `261223-2330-lead-verify-ticket`). The lead then runs each entry
of `verify.checks` by itself and names in its report what it could not run.

## At close

The closing report carries the live proof of criterion 4: owner supervisor, due 24 hours after the activation of the
release that carries this plan. The lead asks the secretary to open its row.

## Rollback

`git revert` of the phase commit.
