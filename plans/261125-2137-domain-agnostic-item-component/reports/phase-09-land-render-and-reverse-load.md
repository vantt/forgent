# Phase 9 report: checkpoint render, pending rows and reverse load at land

Status: DONE_WITH_CONCERNS. Precondition read: `261207-1357-branch-land-gates-outside-merge-slot` and
`261205-1653-stabilize-speed-resources-and-flaky-tests` both read `status: done` in their `plan.md`.

## Per step

1. **Impact analysis.** GitNexus MCP is not reachable from this session, so the blast radius was taken by `rg`:
   `BacklogPort` is built in `apps/fgos/src/wiring/supervision.rs`, `session_write_publish.rs` and three test sites;
   `LandOutcome` is built in `land.rs` and two test sites. Neither type's literal shape changed for any caller
   outside the write scope (see "Not done").
2. **Reverse load.** `land.rs` gains `CheckpointPort` (pending files, `load`, `close_items`) and
   `land_with_checkpoint`; `land` is `land_with_checkpoint(.., None)`. `session_write_publish.rs`
   `checkpoint_load` does the work over the real record: for each committed portfolio file whose blob differs from the
   last render (`RenderLedger`, `.fgos/cache/work-render.json`) it runs `diff` and `classify` with the events since
   that render. A refusal stops the land (`land-reverse-load-refused`, nothing imported); valid fields are imported
   attributed to the caller (`Door::import` for items, `Door::set_artifact` for a plan or discussion `status` and a
   `phase:<id>` cell); a both-sides field keeps the store's value and files one owner question through
   `fgos questions ask` (once per distinct field and values, remembered in the ledger). Prose is never imported.
3. **Checkpoint render.** The same function re-renders every item, plan and discussion whose version differs from the
   ledger (`render_item_over`, `render_artifact`), the archive moves (`archive_moves`: remove from, put to), and
   `plans/backlog.md` through `render_index` only when the store holds every item file in the checkout (until the
   initial load the land's own generator stays the index's author). It answers the blobs rendered; `publish_within`
   records them in the ledger after the publish.
4. **Plan turned done.** With the port, `close_cited_items_in` hands the cited ids to `close_items`, which writes
   `status set done` through the door for items the store knows; the checkpoint renders the status. An id the store
   does not know still closes through its file.
5. **Artifact facts.** `render_artifact` is called for every plan and discussion changed in the store; a hand edit of
   a rendered artifact field goes through the same reverse load.
5a. **Pending rows.** `WidenLedger` now also holds `files` and `rendered`; a land that touches the portfolio (any
   path matching the index feeders, now including the archive) carries every pending row file in its door files (paths
   land: `DoorWrites`; branch land: forced merge-result files, both outside and under the slot). `LandOutcome.files_settled`
   names exactly what it carried; `publish_within` clears them after publish. A refused or lost-race land has no outcome.
6. **Archive path.** `convention.rules.v1.json` `backlog-item` roots and scope accept `plans/backlog-archive/`; the
   land's index feeders include `plans/backlog-archive/*.md`.
7. **`fgos backlog show` and an unrendered sha.** Not done (see below).
8. **Tests.**
   - `cargo test -p fgos-supervision --test land`: 157 passed (6 new in `checkpoint::`: `reverse_load_imports_valid_edit`,
     `reverse_load_refuses_invalid_edit`, `reverse_load_asks_on_both_sides`, `checkpoint_renders_changed_items`,
     `checkpoint_renders_artifact_facts`, `pending_row_rides_next_portfolio_land`). These prove the land's side with a
     stand-in port: what it hands the checkpoint, what it commits from the answer, what it settles, that a refusal
     leaves tips and files unchanged.
   - `cargo test -p fgos --test session_write_publish`: 15 passed (8 new in `checkpoint::`, over the real fold,
     `classify` and render functions with an in-memory `ItemLog`): the real owning proof of import with writer,
     refusal of a dropped `title`, both-sides asked once and store value kept, changed items rendered, artifact
     status and phase column rendered and a hand-edited status imported, close of a cited item, archive move.
   - `cargo test -p fgos-convention`: pass. `cargo build -p fgos`: pass. `cargo fmt --all` run.

## Decisions and concerns

- **Entry point instead of a field.** The plan said "grow `BacklogPort`". A new field would break the struct literal in
  `apps/fgos/src/wiring/supervision.rs`, outside the write scope, so the checkpoint rides `land_with_checkpoint` and
  `BacklogPort` is unchanged.
- **Close needs `delivered`.** The status table reaches `done` only from `delivered` (after the last stage), and the
  door's `set` cannot reach `delivered` for a caller with no item claim. A plan turning done whose cited item is in
  the store in another status is refused with the table's `transition-not-allowed`. Nothing is in the store today,
  so no land changes until the initial load (phase 13); phase 11's head instructions need to deliver items first.
- **Close events precede the publish.** `close_items` writes events before the land is published; a refused land
  leaves the item `done` in the store (append-only) and the file unrendered until the next checkpoint.
- **Last-render store.** The ledger keeps rendered text per target, not only the sha, so no git read is needed.
- **Registry.** The checkpoint reads `domains/<domain>/compiled.json` from the main checkout only (no shipped-release
  fallback, as `backlog_host` has).

## Not done, and why

- `apps/fgos/src/wiring/supervision.rs` (`supervisor land`) still calls `land`, so the supervisor's lands run no
  checkpoint and do not carry pending rows; it must build the same `CheckpointPort` (move the hook-up in
  `publish_within` into a shared function) and call `land_with_checkpoint`, then clear `files_settled` and record
  `checkpoint_rendered`. Outside the write scope; belongs to phase 17's file or a follow-up.
- Step 7: `fgos backlog show` reporting an unrendered sha lives in `backlog_door.rs`/`backlog_host.rs`, outside scope.
- Node-side copies of the convention rules (if any) were not searched beyond `packages/convention`.
- GitNexus `impact` / `detect_changes` could not run (no MCP here).
