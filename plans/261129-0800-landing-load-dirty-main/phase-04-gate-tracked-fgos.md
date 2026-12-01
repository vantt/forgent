# Phase 4: Catch-up gate checks tracked `.fgos/` files

Honors D4 (§6.4): the catch-up dirty check skips only untracked store bytes under `.fgos/`; a tracked `.fgos/` file
the move changes refuses `main-checkout-dirty-overlap` before the compare-and-swap, never
`checkout-recovery-required` after. Reproduce F11 first. Criterion 4. Capability: `code:implement`.

## Inputs

- DISCUSSION §3 F9-F11; §6.4.
- `packages/git/rust/src/land.rs`: dirty gate `:340-375` (`is_store_path` skips at `:350`, `:375`),
  `main-checkout-dirty-overlap` `:38`, `read-tree` failure after the ref moved `:1400-1431`.
- `packages/git/rust/src/scoped_commit.rs:371` (`is_store_path`).
- `packages/git/rust/tests/land_push_catch_up.rs` (catch-up fixtures).
- Prior fix of the stat-dirty case: `09953b9496` (`update-index --refresh`).

## Files it may write

- `packages/git/rust/src/land.rs`
- `packages/git/rust/src/scoped_commit.rs` (only if `is_store_path` needs a tracked/untracked split; other callers
  keep their meaning)
- `packages/git/rust/tests/land_push_catch_up.rs`
- `docs/platform/git/spec.md`
- `changelog.d/261129-0800-catch-up-refuses-tracked-fgos-edit.md`

## Steps

1. Reproduce F11 in `land_push_catch_up.rs` on the base tree: a fixture main checkout with a tracked
   `.fgos/config.yaml`, edited locally, and an incoming commit that changes it. Record that today the catch-up ends
   in `checkout-recovery-required` with the local ref already moved. Keep the test (it becomes the owning proof).
2. Impact: `impact` upstream on the gate function and on `is_store_path`; list every `is_store_path` caller
   (`rg -n is_store_path packages/git`). Change only the catch-up gate's use; do not change what other callers skip.
3. In the gate: a dirty path under `.fgos/` that is tracked (in the index or in `HEAD`'s tree) and that the move
   changes is judged like any other path and refuses `main-checkout-dirty-overlap`, naming the path, before the
   compare-and-swap. Untracked paths under `.fgos/` stay skipped.
4. Tests in `land_push_catch_up.rs`: the F11 fixture now refuses `main-checkout-dirty-overlap` with the local ref
   unmoved and the checkout untouched; an untracked file under `.fgos/runtime/` plus an incoming commit still lands;
   a dirty tracked `.fgos/` file the move does not change still lands.
5. `docs/platform/git/spec.md`: in the catch-up section, say tracked `.fgos/` files are gated like any path and only
   untracked store bytes are skipped; decision-history row citing `ds-ikrebviq4h` D4.
6. `changelog.d/261129-0800-catch-up-refuses-tracked-fgos-edit.md`: `- Fixed: catch-up refuses a locally edited
   tracked .fgos/ file that incoming commits change before main moves, instead of leaving the main checkout behind
   its ref.`

## Verify

`cargo test -p fgos-git --test land_push_catch_up` green, then `cargo test -p fgos-git`. Pass: step 1's test failed
(recovery-required) on the base tree and passes (clean refusal, ref unmoved) after.

## Rollback

`git revert` the phase commit.
