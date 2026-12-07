# Phase 7: Render and reverse-load diff

Status: ready. Capability: code:implement. Decisions: D24, D27 (3), D32, criterion 2; D2 of ds-aj3jnoasai, criterion 15.

## Inputs
- Phase 5's view; phase 4's item schema v2.
- `apps/fgos/src/wiring/portfolio.rs`: `parse_backlog_item`, `format_backlog_item_by`, `generate_backlog_index` (the functions whose logic moves here; their wiring stays for phase 8 to repoint).

## Footprint
- `packages/work-item/rust/src/render/**`, `packages/work-item/rust/tests/render/**`

## Steps
1. Move frontmatter parse and format into `render` as pure functions (text in, text out), keeping today's byte layout so existing files do not churn.
2. `render_item(view, id, prose)`: the item file with rendered frontmatter and its prose untouched; returns the blob sha it would write.
3. `render_index(view)`: `plans/backlog.md` from the view, same columns as today plus none removed.
4. `diff(last_render, current_file)`: the changed rendered fields; prose differences ignored (prose is never imported).
5. `classify(diff, events_since_render)`: each field is `import` (valid, only the file changed), `refuse` (fails a model check, with the reason code) or `both-sides` (store and file both changed since the render).
6. `archive_moves(view)`: the closed items (`done`, `wontfix`) whose file still sits in `plans/backlog/`, with their target in `plans/backlog-archive/` (D32).
7. (D2) `render_artifact(view, ref, text)`: a plan's frontmatter (`status`, `lead`, `host`, `base`) and the status column of its phase table, and a discussion's frontmatter (`status`, `planner`, `host`), from the view, every other byte untouched; `diff` and `classify` cover these fields.
8. A round-trip test over every `plans/backlog/*.md`, every `plans/*/plan.md` and every `plans/discussions/*/DISCUSSION.md` on main at the phase's base: parse → render → diff is empty.

## Verify
`cargo test -p fgos-work-item render` passes, round-trip included.

## Rollback
`git revert` the phase commit.
