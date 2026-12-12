# Phase 9: Checkpoint render, pending rows and reverse load at land

Parked: reviewed and tested on branch domain-agnostic-item-component/p09 (tip dd13bfab93); every branch land fails 'prepare: git-output-limit' in the git door; lifts: supervisor (events c44e58cf4378f83b, d3a3fef371a29bc6)

Status: ready. Capability: code:implement. Decisions: D27 (3), D28, D32, criterion 2, 11; writes-to-main; D2 of ds-aj3jnoasai, criteria 14, 15.

**Precondition (D2, same-file order).** Phase 2 of `261207-1357-branch-land-gates-outside-merge-slot` and phase 9 of
`261205-1653-stabilize-speed-resources-and-flaky-tests` are `done` on main (their rows read `done`, or
`git log origin/main -- packages/supervision/rust/src/land.rs` shows them). If not, the lead parks this phase:
`Parked: same-file order on land.rs; lifts: 261207-1357-branch-land-gates-outside-merge-slot`.

## Inputs
- `packages/supervision/rust/src/land.rs` (`BacklogPort`, the index regenerate, "a plan turning done marks cited items done").
- `apps/fgos/src/wiring/session_write_publish.rs` (the composition root that hands `BacklogPort` to the land door).
- `packages/supervision/rust/src/pending.rs` (pending widens) and `land.rs` `write_pending_widens`, `candidate_widen_files`, `WidenLedger` (how a widen rides the next land and is cleared after publish).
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
5. (D2) Artifact facts are rendered, not imported: step 3's checkpoint render also writes, through phase 7's `render_artifact`, the frontmatter and phase-table status column of every plan and discussion whose facts changed since the last checkpoint; a hand edit of those fields in a landed file goes through step 2's reverse load like any frontmatter edit.
5a. (D2) Pending rows: phase 8 added the pending portfolio file kind to `pending.rs`; a land that touches the portfolio adds every pending row file to its door files the way `candidate_widen_files` adds widens, and clears exactly the entries it carried after it is published (a refused or lost-race land clears none). One ledger type settles both kinds; no copy of the widen code.
6. The convention rules' `backlog-item` kind and the land door's item-path check accept `plans/backlog-archive/<id>-<slug>.md` for a closed item.
7. A read that meets an unrendered sha (a foreign push) reports it through `fgos backlog show`; it imports nothing outside a land.
8. Tests named `reverse_load_imports_valid_edit`, `reverse_load_refuses_invalid_edit`, `reverse_load_asks_on_both_sides`, `checkpoint_renders_changed_items`, and (D2) `pending_row_rides_next_portfolio_land` (a pending row file lands with the next paths land of a plan file and is cleared; a refused land keeps it), `checkpoint_renders_artifact_facts` (a plan's `status: ready` fact appears in its frontmatter in the next portfolio land, its phase-table status column too).

## Verify
`cargo test -p fgos-supervision --test land` and `cargo test -p fgos --test session_write_publish` pass.

## Rollback
`git revert` the phase commit.
