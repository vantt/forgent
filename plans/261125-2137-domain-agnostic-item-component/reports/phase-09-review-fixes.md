# Phase 9: review fixes (second unit brief)

These findings come from reviewing branch `domain-agnostic-item-component/p09` (commit a01a86e236) against
`phase-09-land-render-and-reverse-load.md`. The lead checked findings 1 and 2 against the code and accepts every item
below. For each item, say what you did and name its test in a "Second unit" section of
`reports/phase-09-land-render-and-reverse-load.md`.

## Blocking

1. **One door.** Delete `land_with_checkpoint` and `CheckpointPort` as a second entry point. Grow `land` and
   `BacklogPort` instead, so that every caller gets the checkpoint: `run_land` in `apps/fgos/src/wiring/supervision.rs`
   (both `fgos land --paths` and branch lands), `publish_within` (`session_write_publish.rs`) and the other caller at
   `session_write_publish.rs` ~1618. Move the port's wiring into one shared function in `apps/fgos/src/wiring/` that
   both composition roots call. The candidate checkpoint files, on the outside-slot and the under-slot paths, must
   have a production caller and a test. Step 4 ("plan turned done closes cited items") must then go through the door
   on `fgos land`.
2. **Never commit stale pending bytes.** Every pending file a land carries must be the render of the store at that
   land, or be dropped. Never write the raw pending bytes when the version is unchanged (`checkpoint_load` ~1137
   `continue`). Take the pending snapshot under the merge slot, not before it. Do not drop errors from `clear` or
   `record` (`let _ =` ~674): report them in the land's answer as a warning.
   Test: two publishes that list the same pending row, run one after the other. The second must commit the rendered
   text, or nothing, for that row, and must never revert a store fact.
3. **The index sees pending rows.** The generator must count the pending paths the land carries, on the paths and the
   branch routes: order `write_index` after the checkpoint overlay, or pass the carried paths in.
   Test: `backlog add` followed by a paths land of a plan file gives a commit whose `plans/backlog.md` lists the new
   row.
4. **Archive path everywhere.** `close_cited_items` and `backlog_item_name` (`apps/fgos/src/wiring/portfolio.rs` ~833),
   `check_backlog_item` and `tracked_item_paths` must find an item under `plans/backlog-archive/` too.
   Test: a plan citing an archived item turns `done` and its land is not refused.

## Should-fix

5. **No store writes before publish.** Imports, artifact sets, item closes and owner questions in the checkpoint must
   not outlive a refused land. Either collect them during the attempt and write them after the push succeeds, or
   prove that a later checkpoint cannot render a refused land's edit onto main.
   Test: a land refused by its gate after an import leaves no import event.
6. **Owner-question ref.** Never use `plan:unknown`, and never a hardcoded `#Q1`. Use the land's own plan or
   discussion ref when it has one. An item-only land must use a ref form that `packages/questions/rust/src/refcheck.rs`
   accepts (check what it accepts for a backlog item), or refuse the land with a clear code that names the field.
   Do not wedge on `land-question-unfiled`.
7. **The last-render baseline must not be per-machine only.** Use a baseline that every clone shares: for example, the
   rendered blob sha read from git at the last checkpoint commit, or a store fact written through the door. With no
   baseline, a hand edit must be classified (imported or asked about), never silently overwritten.
   Test: a second clone with an empty cache imports a valid hand edit.
8. **Step 7.** `fgos backlog show` reports an unrendered sha (a foreign push), in `backlog_door.rs` and
   `backlog_host.rs`, and imports nothing outside a land.
9. **Proofs.** The `reverse_load_*` tests in `packages/supervision/rust/tests/land.rs` must observe import, refusal and
   question behaviour. If the supervision crate cannot reach the real classify without breaking layering, rename the
   land-side tests to what they prove (for example `land_commits_checkpoint_answer`). Then give the behaviour-owning
   tests in `apps/fgos/tests/session_write_publish.rs` the `reverse_load_*` names, and drive `publish_within` itself,
   not a copy of its clear and record steps. Add a lost-race (`Ok(None)`) case and a branch-land case. If you rename,
   record in the report that criterion 2's proof pointer moved.

## Nits

10. Attribute imports to the commit's writer (`CheckpointRequest.writer`), not to the landing process. Remove the
    `let _ = env;`.
11. In `land.rs` ~1330, give `overlay` its own doc comment and restore `already_in`'s.

Run GitNexus `impact` upstream on `land`, `run_land` and `publish_within` if it is available; otherwise use an `rg`
cross-check, and record the result. Then run `cargo test -p fgos-supervision --test land`,
`cargo test -p fgos --test session_write_publish --test backlog_door --test backlog_add` and
`cargo fmt --all -- --check`.
