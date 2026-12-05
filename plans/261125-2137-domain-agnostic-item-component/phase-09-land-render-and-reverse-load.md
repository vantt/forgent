# Phase 9: Checkpoint render and reverse load at land

Status: ready. Capability: code:implement. Decisions: D27 (3), D28, D32, criterion 2, 11; writes-to-main.

## Inputs
- `packages/supervision/rust/src/land.rs` (`BacklogPort`, the index regenerate, "a plan turning done marks cited items done").
- `apps/fgos/src/wiring/session_write_publish.rs` (the composition root that hands `BacklogPort` to the land door).
- Phase 7's `render_item`, `render_index`, `classify`, `archive_moves`; phase 8's door.

## Footprint
- `packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`
- `apps/fgos/src/wiring/session_write_publish.rs`, `apps/fgos/tests/session_write_publish.rs`
- `packages/convention/contracts/**` (the `backlog-item` kind gains the archive path)

## Steps
1. Run GitNexus `impact` upstream on `BacklogPort` and the land regenerate path; record the blast radius.
2. Grow `BacklogPort` (no second port): before the land commits, for each backlog file in the land, run `classify` against the last render sha: import valid fields as events attributed to the commit's writer, refuse an invalid one with the check's message, and file one owner question (`fgos questions` store, ref `plan:` or `discussion:` of the land) for a both-sides change; prose is never imported.
3. Checkpoint render: a land that touches the portfolio (any `plans/backlog/`, `plans/discussions/` or plan file) also writes the re-rendered frontmatter of every item changed in the store since the last checkpoint, `plans/backlog.md`, and the archive moves; it records the rendered blob shas.
4. "Plan turned done marks cited items done" becomes a `status set` event through the door, rendered by step 3.
5. Discussion and plan status changes in a land are imported as artifact status facts of the linked items.
6. The convention rules' `backlog-item` kind and the land door's item-path check accept `plans/backlog-archive/<id>-<slug>.md` for a closed item.
7. A read that meets an unrendered sha (a foreign push) reports it through `fgos backlog show`; it imports nothing outside a land.
8. Tests named `reverse_load_imports_valid_edit`, `reverse_load_refuses_invalid_edit`, `reverse_load_asks_on_both_sides`, `checkpoint_renders_changed_items`.

## Verify
`cargo test -p fgos-supervision --test land` and `cargo test -p fgos --test session_write_publish` pass.

## Rollback
`git revert` the phase commit.
