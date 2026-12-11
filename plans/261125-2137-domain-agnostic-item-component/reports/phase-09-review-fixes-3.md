# Phase 9: third review (fourth unit brief)

The third review of branch `domain-agnostic-item-component/p09` (tip 263c91ed14, net diff against main) confirmed
items 1-4, 6, 7 and 8-13 of `phase-09-review-fixes-2.md` fixed with real tests (`land` 162 passed;
`session_write_publish` + `backlog_door` + `backlog_add` 61 passed). The lead checked the findings below in the code
and accepts all of them. Keep what is fixed. In a "Fourth unit" section of
`reports/phase-09-land-render-and-reverse-load.md`, say what you did for each item and name its proof.

## Should-fix

1. **Settle a branch land under the merge slot (brief 2, item 5, not done for branch lands).** `fgos_git::publish_land`
   drops the slot (`packages/git/rust/src/land.rs` ~1508, `session.slot = LockScope::seeded(vec![])`) before `drive`
   runs `settle_checkpoint` (`packages/supervision/rust/src/land.rs` ~2900). Settle while the slot is still held: a
   settle hook run by `publish_land` before it releases the slot, or keep the slot until settle ends. The footprint
   now includes `packages/git/rust/src/land.rs` and its tests for this (criterion 2). Correct the comments at ~2900
   and ~768. Extend `a_concurrent_land_between_publish_and_settle_cannot_revert_the_import` (or the owning test of
   the land door) so a land that tries to run between publish and settle waits for the slot, and so a plan-turned-done
   close and a deferred owner question are both settled before another land can read them.
2. **No tip read of every backlog file under the slot.** `checkpoint_load` (`apps/fgos/src/wiring/session_write_publish.rs`
   ~1002-1035, ~1063) calls `request.base` (`blob_at`, about 5 `git cat-file` runs) for each of ~886 item files, twice
   per branch land. Compare the ledger sha with the worktree file first; read the tip only when the ledger has no entry
   or the sha differs; read the tip tree once (one `ls-tree -r` or one batched object read) instead of per file.
   Prove the bound: a test that counts `base` calls over many unchanged item files with a full ledger (zero tip reads
   per unchanged file), in the owning test file.
3. **Writer identity, not a fixed agent.** `checkpoint_caller` (~654) sets `is_agent: true`, no roles, empty machine,
   so `TransitionCtx.caller_is_person` is always false and the owner's hand edit `paused -> todo` (person-only in
   `work-item-vocabulary.v2.json`) is refused at reverse load. Resolve the commit writer to its full caller info
   through the identity door the rest of the host uses (handle, roles, machine, `is_agent`), never the landing
   process's own identity. Test: an owner-written hand edit of a person-only transition is imported; the same edit by
   an agent writer is refused.

## Nits

4. `store_discussion_ordinals` (~834-866): a store that cannot be opened or an `envelopes()` error refuses the land
   (or is reported), never read as "no questions".
5. `RenderLedger::read` (`backlog_host.rs` ~243): a corrupt ledger is reported, never read as empty and then saved
   back over `asked` / `discussion_asked`.
6. `checkpoint_load` (~997, ~1260, `read_dir`): only NotFound skips a file; any other I/O error refuses.
7. The empty-ledger rule (~1093-1110) that lets the store win when a file value equals an earlier stored value: write
   it down in the code comment and the phase report as an intended limit.
8. Remove the dead lines in the race test (`caller_a`, `let _ = &caller_a`, `driver`, `repo`, ~2797-2807, ~2908).

Note for running tests: a shared `CARGO_TARGET_DIR` may hold stale artifacts (E0425 `copy_beside`, E0609
`Declared.warnings`); `cargo clean -p <crate>` in that target directory clears it. Run
`cargo test -p fgos-supervision --test land`, `cargo test -p fgos-git --test land` if you touch it,
`ORT_LIB_LOCATION=$HOME/.cache/fgos/ort-static/1.31.1 cargo test -p fgos --test session_write_publish --test
backlog_door --test backlog_add`, and `cargo fmt --all -- --check`, and report counts.
