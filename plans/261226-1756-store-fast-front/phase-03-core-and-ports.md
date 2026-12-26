# Phase 3: Core, ports and ledger declarations

Capability: `code:implement`. Decisions: D4, §6.1, §6.7, X2, X4. This phase fixes the contract the next phases build on.

## Inputs
- Discussion §6.1, §6.2, §6.7, §6.10; `packages/store/rust/store/src/{envelope,order,registry,promote,layout}.rs` after phase 2.
- `reports/boundary-map.md`: the four questions for each line, and rows X2, X4, L1, L3.
- Precedent for a pure core with ports: `packages/mailbox/rust/core`, `packages/message-bus/rust/service/src/decide.rs`.

## Files
`packages/store/**`, `packages/component-authority/model/**`, `packages/config/**`, `core/config-standard/store.yaml`,
`core/config-schema/store.schema.yaml`, `Cargo.toml`, `Cargo.lock`, `test/architecture.test.mjs`.

## Steps
1. Declare the four subcomponents, the contract and the three doors of the Authority map, then create the crates `core`, `sqlite`, `git`,
   `open` and `model` with every dependency they will need, so that later phases do not
   touch `Cargo.toml` or `Cargo.lock`.
2. Move envelope, canonical hash and order into `core`. Values that came from `config` and `identity` become arguments.
   Callers are not in this phase: `fgos-store` re-exports the old paths with their signatures until phase 12 removes them.
3. Declare the ports in the store's own words: local storage (write a group of events and state in one transaction, read
   from a number, get by key, filter and sort by a declared field), lock within a machine, durable place (take a contiguous
   batch of one writer, say up to which number it is held, give events back from a number, report an error without blocking
   local writes), sync with other clones, clock and randomness.
4. Write the form of a declaration, `packages/store/contracts/ledger-declaration.schema.v1.json`. The declaration itself stays in
   its owner's contract file and is handed in by the program that opens the store; the store lists no user and embeds no
   user's file (L1). The store records each declaration it is
   given. A ledger with no declaration, given or recorded, is kept and passed to other machines but never pushed to git and
   never pruned, so a program that knows few ledgers cannot push one that left git. Per ledger: sync (`peers` or `machine`), durable (`git` or `none`), keep
   (`forever` or days), and state shape (`ordered` or `mergeable`). Kept state is keyed by
   ledger **and fold name**, each fold with its own fields and rule version, because `project` carries several owners until
   the split is complete. Refuse at
   load: a ledger that is pruned but not `mergeable`, and one that has a durable place and is pruned.
   Starting values, also for a declaration written before this form, are those of today: every ledger `peers`, `git`, `forever`.
5. Leave the `branch` and `local` scopes and `promote` out of `core` (X4: no component declares them); the old crate keeps them
   for the Node addon until phase 12. History that holds a promote event stays readable. Remove the names `work.` and `decision` from the registry rule (X2); the declaration decides.
6. Write one test suite per port as a library function, and an in-memory adapter that passes each.
7. Add every configuration key of the later phases to `store.yaml` and its schema: compare interval (60 s), git interval with
   a confirmed copy (ships at 300 s, today's pace), without one (120 s), while a link is down (300 s after 120 s down),
   retention default (30 days), per-ledger override of the durable place **and** the retention together.
   The git interval keeps the value a project configured; one switch turns on the pace by copies.
8. Keep secret masking inside the door: `append` masks the project's declared secrets today and no writer can skip it. The
   masker becomes a required argument of opening for writing; a test writes a declared secret and reads it back masked.
9. Add the architecture checks: `core` depends on none of `rusqlite`, `holder-lock`, `message-bus`, `fgos-git`, `config`,
   `identity`; no component name appears in `core`.

## Verify
`cargo test -p fgos-store-core` and `fgos coding test run --base store-fast-front/plan`. Pass: `tests/no_project.rs` opens two
stores in plain directories, writes, exchanges events over the in-memory adapter and compares state; the architecture checks
go red when a banned dependency is added by hand (try it, then undo).

## Rollback
Revert the phase's commits; the renamed crate still works alone.
