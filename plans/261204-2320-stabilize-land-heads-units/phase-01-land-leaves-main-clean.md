# Phase 1: A land leaves the main checkout equal to the landed commit

Capability: `code:implement`. Row: `p-afcct2wcum`.

**Hold:** writes `packages/git/rust/src/land.rs` and `packages/supervision/rust/src/land.rs`, which plan
`261204-1134` phases 2 and 6 write. Lift (`draft` → `ready`) once both have landed.

## Facts (scout, main at cdb4229138)

- `publish_land` (`packages/git/rust/src/land.rs:869`) moves the ref (:1005-1016), then runs `read-tree -m -u <target>
  <candidate>` (:1060-1065). A failed `read-tree` only sets the checkout state `recoveryRequired` (:1069-1070) and still
  returns `Ok(receipt)`; the caller (`packages/supervision/rust/src/land.rs:1879-1884`) checks only `Err` and never reads
  `receipt.checkout`. A two-tree `read-tree` fails all or nothing, which matches whole land sets left staged (8 paths,
  then 3).
- The catch-up path runs `update-index --refresh` before its `read-tree` (land.rs:1723-1730, `09953b9496`);
  `publish_land` does not. A stat-only change ("Entry not uptodate") is a likely trigger. Two more branches skip the
  `read-tree`: a store collision (`pendingStoreCollision`, :1049-1050) and observe-only crash recovery (:2383-2399).

## Steps

1. Confirm the cause first: read the land records of the two incidents (tier-0 p06-r3 on 2026-12-03, tier-9 p08
   `ee9b296be5` on 2026-12-04 15:5x) for their `checkout` state. Record it.
2. Fix at the cause: refresh the index before `publish_land`'s `read-tree`, as catch-up does (one shared helper, not a
   copy), and make a land whose checkout ends anything but clean visible: the supervision door reads `receipt.checkout`
   and reports the paths left and the one verb that repairs them, instead of answering success silently.
3. Tests: in `packages/git/rust/tests/land.rs`, a land over a main checkout whose landed paths carry only stat changes
   ends with the index and files equal to the landed commit; a land whose `read-tree` fails is reported, not silent. In
   `packages/supervision/rust/tests/land.rs`, a second land on the same paths is not refused
   `main-checkout-dirty-overlap`.

## Verify

`cargo test -p fgos-git --test land` and `cargo test -p fgos-supervision --test land` pass.
