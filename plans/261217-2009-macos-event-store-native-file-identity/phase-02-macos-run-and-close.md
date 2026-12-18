# Phase 2: read the macOS run, settle the gates, close

Parked: owner decision C (2026-12-18): only the macOS WAL lead runs while disk is low; it resumes when that plan is done and at least 40 GB is free on /home. State at park: steps 1 to 4 done on the plan branch (tip e0fc2959d6, pushed; event-store-macos run 50223804136 green); left: step 5 (pre-land verification, closing gate, land) and step 6 (closing report); lifts: 261217-2007-macos-git-wal-port

Parked: owner decision C (2026-12-18): only the macOS WAL lead runs while disk is low; resumes when that plan is done and /home has at least 40 GB free; lifts: 261217-2007-macos-git-wal-port

## Inputs

- Phase 1's commit on the plan branch, pushed, and the `event-store-macos` run the push started.
- `.github/workflows/ci.yml`, job `cross-os-macos`: the crate list and the comment above it.
- `docs/platform/packaging-distribution/spec.md`: the sentence that copies that list ("macOS leaves out the crates").
- `plans/261217-2007-macos-git-wal-port/plan.md`: whether the journal port is on the target yet.

## Files this phase may write

`packages/event-store/rust/**`, `.github/workflows/event-store-macos.yml`, `.github/workflows/ci.yml`,
`docs/platform/event-store/spec.md`, `docs/platform/packaging-distribution/spec.md`, and `reports/` of this plan.

## Steps

1. Read the run (`gh run list --workflow event-store-macos.yml --branch <plan branch>`, then `gh run view <id>
   --log-failed`). If this session cannot reach GitHub, ask the supervisor for the result with
   `fgos supervisor raise --kind coordination-help --ref plan:261217-2009-macos-event-store-native-file-identity
   --reason "read the event-store-macos run of <branch>"`, and carry on with what does not need it.
2. Give each failing test one cause:
   - `git-wal-unsupported` or a Git write: gate the test and name that need.
   - the supported-platform switch: gate the test and name that need.
   - the fixture assumes Linux: fix the fixture.
   - the macOS code is wrong: fix the code. Never gate a test to hide this.

   Push and read again until the run is green.
3. If the journal port is already on the target, rebase onto it and remove the gates that named only a Git write. Keep the
   ones the run still refuses. If it is not there, leave them: that is the debt of criterion 8.
4. Once the run is green, delete `fgos-event-store` from the crate list in `ci.yml`, correct the comment above it, and make
   the same change in the packaging spec. Merge by hand with other edits of that list and keep every removal.
5. Run the pre-land verification of `domains/coding/AGENTS.md`, then the closing gate, then land the plan branch.
6. Write the closing report with `fgos convention path` in this plan's `reports/`: the run link, the tests still gated and
   what each needs, and what stays red in the macOS `npm test` because the store is still switched off. Name p-zsy3fmbcpd
   for what is left.

## Verify

- The `event-store-macos` run on the plan branch tip is green, and its log shows the tests of criteria 1 to 3 as `ok`.
- `node --test test/repo/ci-workflow-advisory-legs.test.mjs`: green.
- `fgos coding test run --base <branch point>` and `fgos release check --worktree <path>`: no new red.

Pass: all of the above. A red macOS run whose cause is in this plan's code blocks the land.

## Rollback

Revert the land commit. The workflow and the crate list return to their earlier state with it.
