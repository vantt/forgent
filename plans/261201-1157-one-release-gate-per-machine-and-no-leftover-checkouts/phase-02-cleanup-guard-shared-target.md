# Phase 2: Checkout removed on every exit, shared target, keep flag

Capability: `code:implement`. Wave 2, after phase 1 (same file `head_request.rs`). Decisions: G3 and G5 of
`ds-sk6z2kthec`. Rows: `p-4bz6upn27k`, `p-ibbgkehpsx`.

## Inputs

- `plan.md` Outcomes 2-3 and criteria 3, 4, 6.
- `packages/session-host/rust/src/release.rs`: `CheckoutPorts` (157-163), `run_checks` (350-387; removal at 378),
  `run_checks_in` (557-604; removal at 592). Neither has a guard: a panic in `ports.run` skips removal. Owning test:
  `packages/session-host/rust/tests/release.rs` (checkout lifecycle about 281, checks-only runs 596-698).
- `packages/run-supervisor/rust/src/head_request.rs`: `recipe_command` (about 2058-2104; clears the env, copies
  `cfg.env` minus `FGOS_*`, sets `TMPDIR=<checkout>/.fgos/runtime/tmp`, no `CARGO_TARGET_DIR`), `remove_check_checkout`
  (2186-2199).
- `packages/supervision/rust/src/land.rs`: `LAND_CARGO_TARGET` (30) and its use (1230-1236). Owning test:
  `packages/supervision/rust/tests/land.rs` (695-715). Read both crates' `Cargo.toml` to find the lowest crate they
  share, so the constant moves there and neither crate imports upward (design principle 2).
- Frame flags: `apps/fgos/src/routing.rs` (release check flag list about 702-737 and 1005-1012),
  `packages/run-supervisor/contracts/head-request.v1.json` (release entries about 175-186), `src/session-host/head-request.mjs`.

## Files it may write

`packages/session-host/rust/src/release.rs`, `packages/session-host/rust/tests/release.rs`,
`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`,
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`packages/run-supervisor/contracts/head-request.v1.json`, `apps/fgos/src/routing.rs`,
`src/session-host/head-request.mjs`, `test/session-host/head-request.test.mjs`. If the shared crate that will hold
the target path is outside this list, ask for it through the widen door (`fgos supervisor widen`) before you edit it.

## Steps

1. Wrap the checkout made by `run_checks` and `run_checks_in` in a guard that calls `remove_check_checkout` when it
   is dropped (normal return, early return, error or panic), unless the gate was started with `--keep-checkout`. A
   removal failure keeps its current report line.
2. Move the shared target path to one definition in the lowest shared crate. Land keeps its shell export; release
   sets `CARGO_TARGET_DIR=<main checkout>/<that path>` in `recipe_command`. Check that `npm` reaches the user's
   default cache through the copied env; if it does not, say so in the phase report and do not add a second cache.
3. Add `--keep-checkout` to both verbs: the frame key, the Node `exactKeys` list and the Rust flag list. A kept
   checkout's path is written in the ticket result so the reaper and a person can find it.
4. Tests: `release.rs` covers a check that errors, and one that panics through a test port, each leaving no
   checkout, and `--keep-checkout` keeping one. `head_request.rs` covers the check environment carrying
   `CARGO_TARGET_DIR`. `land.rs` keeps its own target test, reading the moved definition. The routing and Node tests
   cover the frame carrying `keepCheckout`.

## Verify

`cargo test -p fgos-session-host --test release`, `cargo test -p fgos-supervision --test land`,
`cargo test -p fgos-run-supervisor --test head_request`, `cargo test -p fgos routing` and
`node --test test/session-host/head-request.test.mjs` pass. Pass condition: criteria 3, 4 and 6.

## Rollback

Revert the phase's merge commit; the checkout is removed only on the normal path again and each checkout builds cold.
