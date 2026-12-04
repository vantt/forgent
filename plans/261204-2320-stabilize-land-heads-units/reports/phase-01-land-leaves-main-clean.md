# Phase 1 report: a land leaves the main checkout equal to the landed commit

## Cause (step 1)
The land records of the two incidents (tier-0 p06-r3, tier-9 p08 `ee9b296be5`) were not read: they sit in the main
checkout's event store, outside this worktree's write scope. The cause is confirmed by reproduction instead: a land
over a main checkout whose landed path has the same bytes but a new mtime fails `read-tree -m -u` ("Entry not
uptodate"), `publish_land` then returned `Ok(receipt)` with checkout `recoveryRequired`, and the supervision door
ignored the receipt. The new stat-only test fails with the refresh removed and passes with it.

## Changes
- `packages/git/rust/src/land.rs`: new `refresh_index` helper (`update-index --refresh`); `publish_land` calls it before
  its `read-tree`, and the catch-up path now calls the same helper instead of its inline copy.
- `packages/supervision/rust/src/land.rs`: `LandOutcome.checkout_warning`, set when the publish receipt's checkout is
  `recoveryRequired`; it states the land is delivered and names `fgos git recover`. The land is not failed.
- Tests: git `a_land_over_stat_only_changes_...` and `a_land_whose_read_tree_fails_is_reported_recovery_required_...`;
  supervision `a_second_land_on_the_same_paths_is_not_refused_dirty_overlap_...`.

## Verify
`cargo test -p fgos-git --test land` 31 passed; `cargo test -p fgos-supervision --test land` 123 passed.

## Review fixes
- `checkout_warning` now also names the landed paths the main checkout may still hold (the candidate's changed
  paths), still one sentence ending in `fgos git recover`.
- The warning is now shown: `apps/fgos/src/wiring/supervision.rs` sets JSON `checkoutWarning` next to
  `pushRecordWarning`, and the text line of a land appends `warning: <text>`. No existing wiring proof covers
  `pushRecordWarning` (none found in apps/ or packages/), so none was added; the supervision test owns the field.
- Step 1 retry: the incident land records live in the git common dir `/home/vantt/projects/forgent/.git` (and the
  main checkout's event store). Listing it was refused by the sandbox ("may only list files in the allowed working
  directories"), so tier-0 p06-r3 and tier-9 p08 `ee9b296be5` checkout state remain unread; the cause stays
  established by reproduction.
- Verify: `cargo test -p fgos-git --test land` 31 passed; `cargo test -p fgos-supervision --test land` 123 passed;
  `cargo build -p fgos` ok.

## Notes
- The pendingStoreCollision and observe-only crash-recovery branches still skip `read-tree`; out of this phase's steps.
- The warning is carried on `LandOutcome`; the renderer in other crates/Node was not touched (outside write scope), so
  a CLI surface that prints `push_record_warning` needs the same one-line addition for `checkout_warning`.
- The warning's repair verb `fgos git recover` is the existing recovery door; I did not verify it repairs a
  `recoveryRequired` checkout end to end.

## Follow-up: pending checkout
- Incident states: the tier-0 p06b land ended `checkout=pending` on 6 paths and nothing settled it (per the
  assignment brief quoting the supervisor report). The earlier incidents in this report (tier-0 p06-r3, tier-9 p08
  `ee9b296be5`) are the other recorded state. The supervisor report
  `reports/supervisor-261205-0406-land-incident-checkout-state.md` is absent from this worktree and its main-checkout
  path was refused by the sandbox, so its text was not read and nothing here quotes it.
- Gap: `checkout_warning` fired only on `Checkout::RecoveryRequired`. A `Pending` receipt (dirty main, or
  `pendingStoreCollision`, which skips `read-tree`) answered success silently even when a landed path was left stale.
- Fix (`packages/supervision/rust/src/land.rs`): on a `Pending` receipt the door reads the real main-checkout state
  with the existing `GitDriver::status` (HEAD is the landed commit, so a landed path with a staged or working-tree
  difference is stale). `checkout_warning` names exactly those landed paths and `fgos git recover`; no warning when
  all landed paths match, so a dirty-but-updated pending land stays silent. No git-crate change, no new helper.
  `RecoveryRequired` keeps its existing warning.
- Review fix: the status read runs after publish delivered the land, so a failed read now sets `checkout_warning`
  (land delivered, checkout state unreadable, cause, `fgos git recover`) instead of erroring and skipping
  `release_delivered`; the read uses `Untracked::None`, which still reports a landed path that is modified or missing.
- Tests (`packages/supervision/rust/tests/land.rs`): a land whose landed `.fgos/kept.json` collides with an ignored
  local file (receipt pending, path left stale) is warned with that path; a land over unrelated dirt whose landed
  paths are current is not warned.
- Verify: `cargo test -p fgos-git --test land` 31 passed; `cargo test -p fgos-supervision --test land` 125 passed;
  `cargo fmt --all --check` clean.
