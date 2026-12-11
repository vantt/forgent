# Phase 9: second review (third unit brief)

The second review of branch `domain-agnostic-item-component/p09` (commit 5a5627a847) was checked against the first
brief `phase-09-review-fixes.md`. The lead confirmed findings 10 and B in the code (`checkpoint_caller` in
`apps/fgos/src/wiring/session_write_publish.rs` ~654; the tip-text baseline at ~1037 and the render skip at ~1252) and
accepts every item below. Findings 1, 4, 5 (refusal side), 6 and 11 of the first brief are fixed and stay as they
are. In a "Third unit" section of `reports/phase-09-land-render-and-reverse-load.md`, say what you did for each item
and name its test.

`session_write_publish` tests need `ORT_LIB_LOCATION=~/.cache/fgos/ort-static/1.31.1` to link on this machine.

## Blocking

1. **Writer attribution (first brief, finding 10).** `checkpoint_caller` must attribute imports to
   `CheckpointRequest.writer`, never to `portfolio::resolve_caller()` of the landing process.
   `checkpoint::reverse_load_imports_valid_edit_with_the_commit_writer` fails today inside an agent session (left is
   the session's handle, right `fixture`); make it pass by fixing the code, not the test's environment.
2. **A stale render committed on a branch land.** In a branch land, a row the under-slot checkpoint skips
   (`if unchanged && !pending_row { continue; }`, ~1252) still lets the merge result carry the outside-slot render
   (`already_in` in `drive`, `land.rs` ~2582). Race: land A renders X at v1 outside the slot; land B publishes X at v2
   and settles; under the slot A skips X because the ledger says v2, and A's merge brings v1 back onto main. The
   same route carries raw pending bytes from an outside-slot snapshot. Fix it so that what the under-slot checkpoint
   does not emit falls back to the target tip's bytes, or compare the candidate's file with the render instead of
   trusting the ledger. Test: the race above, as a branch land.
3. **The tip baseline overwrites a hand edit (first brief, finding 7).** With no ledger entry the baseline is the tip
   text, so a hand edit already on the tip has `sha == base`, is skipped by reverse load, and is then overwritten by
   the render. With no ledger entry, a tip file that differs from the store's render must be classified (imported if
   valid, refused if invalid, asked if both sides changed), never overwritten. The same holds after a failed settle
   on a target the ledger never recorded: the deferred import must not be lost (comment at ~1325).
   Tests: a second clone with an empty `.fgos/cache` and a valid hand edit already on the tip imports it; a failed
   settle with no ledger entry does not lose the import on the next land.
4. **Errors swallowed.** `StoreItemLog::open(..).ok()` (~1397) may turn the checkpoint off only when the store is
   absent; any other open error refuses the land with its message. `pending_store.list().unwrap_or_default()`
   (~1418) and `blob_at(..).ok().flatten()` (`land.rs` ~4424) must report the error, not read it as "nothing".

## Should-fix

5. **Settle under the slot.** Settle now runs after the merge slot is released, so a concurrent land can render from
   a store without the import. Settle before releasing the slot, or show in a test that a land rendering between
   publish and settle cannot commit a value that reverts the import.
6. **`backlog show` (first brief, finding 8).** `note_unrendered` (`backlog_host.rs` ~211) must report a foreign push
   with an empty ledger too, and read the ledger through `RenderLedger`, not a hardcoded path. Restore `with_door`'s
   doc comment. Test in `apps/fgos/tests/backlog_door.rs`: `unrenderedSha` for a foreign-push edit, with an empty
   ledger, imports nothing.
7. **Question ordinal.** `discussion:<dir>#Q<n>` must use the discussion's own next ordinal, not a count of every
   question on this machine.

## Missing proofs (first brief, findings 2, 3, 4, 5, 9)

8. Two publishes through `publish_within` listing the same pending row, one after the other: the second commits the
   rendered text or nothing for that row and never reverts a store fact.
9. `backlog add`, then a paths land of a plan file with the real `portfolio::backlog_index`: the commit's
   `plans/backlog.md` lists the new row.
10. A plan citing an item under `plans/backlog-archive/` turns `done` and its land is not refused, for a store-known
    and a store-unknown item.
11. A land refused by its gate after an import, through the real `with_backlog_port` and the real record, leaves no
    import event.
12. The `reverse_load_*` behaviours (import, refusal, question) driven through `publish_within` itself, plus a
    lost-race (`Ok(None)`) case and a branch-land (`run_land` branch) case.
13. The plan-turned-done close (step 4) on `fgos land` through the real `checkpoint_close_items` and settle.

Before adding a test, find the owning proof and extend it (design principle 8). Run GitNexus `impact` upstream on
`checkpoint_caller`, `checkpoint_load`, `checkpoint_settle` and `drive` if available; otherwise an `rg` cross-check.
Run `cargo test -p fgos-supervision --test land`, `cargo test -p fgos --test session_write_publish --test
backlog_door --test backlog_add` and `cargo fmt --all -- --check`, and report the counts.
