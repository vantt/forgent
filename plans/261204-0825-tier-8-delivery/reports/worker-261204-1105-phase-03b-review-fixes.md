# Phase 03b review fixes

- keepOpen is now read per plan in `packages/supervision/rust/src/land.rs`. Each entry must classify as a backlog id (not Invalid/NotBacklog) and be in that plan's own source list. Otherwise the land refuses with `land-plan-keep-open-invalid`, naming the file and entry. Kept entries skip only that plan's close, so another plan in the same land still closes the row.
- The kept-branch message now says the branch is not an ancestor of the target (a squash land keeps its branch). The branch is still kept.
- One owning test in `packages/supervision/rust/tests/land.rs` covers the typo refusal, the not-in-source refusal and the per-plan scope.
- `cargo test -p fgos-supervision --test land`: 112 passed.
