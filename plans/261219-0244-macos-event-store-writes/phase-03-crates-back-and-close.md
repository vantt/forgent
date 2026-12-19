# Phase 3: bring the crates back into the macOS leg and close

## Inputs

- Phase 2's tip and its `event-store-macos` run.
- `.github/workflows/ci.yml`, job `cross-os-macos`: the `exclude` loop and the comment above it.
- `docs/platform/packaging-distribution/spec.md`: the sentence "macOS leaves out the crates ...".
- `plans/261219-0124-macos-holder-lock-driver/plan.md`: what it already removed from or kept in the same list.

## Files this phase may write

`.github/workflows/event-store-macos.yml`, `.github/workflows/ci.yml`, `packages/questions/rust/**`,
`docs/platform/event-store/spec.md`, `docs/platform/packaging-distribution/spec.md`,
`changelog.d/261219-0244-macos-event-store-writes.md`, and `reports/` of this plan.

## Steps

1. Candidates: `fgos`, `fgos-questions`, `fgos-work-state`, `fgos-checkout`, `fgos-mailbox`, `fgos-execution-engine`,
   `fgos-run-supervisor`, `fgos-distribution`, `fgos-observe`, `fgos-coding`. Never `fgos-git`, `fgos-holder-lock` or
   `fgos-workflow` (its advance lock takes the native lock; holder-lock plan). Read the list in `ci.yml` as it is on main
   when the phase starts: other plans edit it.
2. Add one step to `event-store-macos.yml` that runs `cargo test --locked --no-fail-fast -p <crate>` for each candidate
   (one `-p` per crate, `TMPDIR` as in the job), plus the matching `paths` entries. Push and read the run per crate.
3. For each red crate, give each failure one cause: fixture, code (fix), or another row (name it: holder borrow
   `borrow-unsupported`, spawn p-6vo5qjaaks, Git holder listing). Fix what this plan owns; a crate that stays red keeps its name.
4. For each crate whose run is green, delete its name from the exclude loop in `ci.yml`, correct the comment above the
   step (what is left out and why, one line per group), and make the same change in the packaging spec. Merge by hand
   with the holder-lock plan's edits of the same list and keep every removal.
5. Write `changelog.d/261219-0244-macos-event-store-writes.md` (fgOS records events on macOS; APFS power loss unmeasured),
   following `changelog.d/README.md`.
6. Run the pre-land verification of `domains/coding/AGENTS.md`, then `fgos release check --worktree <path>`, then land.
7. Write the closing report with `fgos convention path` in `reports/`: the run link per removal, the crates still
   excluded and each cause, the gates still held and each facility, criterion 9 as named debt. Ask the secretary to open or
   update rows for causes no row owns; name p-zsy3fmbcpd as closed by this plan.

## Verify

- `event-store-macos` run on the tip is green for every crate whose name was removed from `ci.yml`.
- `node --test test/repo/ci-workflow-advisory-legs.test.mjs`: green.
- `fgos coding test run --base <branch point>` and `fgos release check --worktree <path>`: no new red.

Pass: all of the above.

## Rollback

Revert the land commit; the exclusion list and the switch return to their earlier state together.
