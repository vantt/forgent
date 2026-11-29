# Phase 3: Next land frees retained chains

Honors D3 (§6.3): after its own land, the door also frees finished chains that earlier lands left with a candidate
(own writer, or a writer proven dead), best-effort, never failing the land. Criterion 3. Capability: `code:implement`.
Runs after phase 2 (shares both land files and `incidents.rs`).

## Inputs

- DISCUSSION §3 F16-F18; §6.3.
- [reports/f18-retained-land-chains.md](reports/f18-retained-land-chains.md): all 15 retained worktrees are
  undelivered attempts with finished chains; numeric writers dead; one session writer holds 8.
- `packages/supervision/rust/src/land.rs`: `release_delivered` `:1237`, `abandon` `:1250-1275` (deferred release
  refuses `land-recovery-required`), abandon error swallowed `:1368`.
- `packages/git/rust/src/incidents.rs:565-620` (`free_retained_land`: own chains `acknowledge_land`, dead writers'
  `release_dead_writer_land`, worktree-present filter), `packages/git/rust/src/recovery.rs:103`
  (`list_retained_land`), `packages/git/rust/src/land.rs:2308` (`release_dead_writer_land`), `:2361`
  (`acknowledge_land`).
- Tests: `packages/supervision/rust/tests/land.rs`, `packages/git/rust/tests/incidents.rs`.

## Files it may write

- `packages/supervision/rust/src/land.rs`
- `packages/supervision/rust/tests/land.rs`
- `packages/git/rust/src/incidents.rs`
- `packages/git/rust/src/land.rs`
- `packages/git/rust/src/recovery.rs`
- `apps/fgos/src/wiring/supervision.rs`
- `docs/platform/git/spec.md`
- `docs/platform/supervision/spec.md`
- `changelog.d/261129-0800-land-frees-retained-candidates.md`
- `plans/261129-0800-landing-load-dirty-main/reports/f18-retained-land-chains.md` (append the per-chain cause)

## Steps

1. Finish F18: for each of the 15 chains named in the report, read its journal entries (through `fgos git status`
   or the journal reader the git crate uses, never raw file edits) and append which path left it (deferred abandon
   release, swallowed abandon error, writer killed). If one cause dominates and is a door bug (for example the
   swallowed error at `:1368` hiding a deferred release), fix it in this phase too: it is the same leftover on the
   same path.
2. Make `free_retained_land` callable from the land door (`pub(crate)` -> a `GitDriver` method or the port), with
   the same own/dead-writer rules; `recover` keeps calling it. One door, no copy.
3. In the supervision land door, after a land settles (delivered or abandoned), call it best-effort: errors and
   kept chains are logged in the land's result note, never returned as a refusal. The live writer's chains are
   never touched (the function already names and skips them).
4. Tests in `packages/supervision/rust/tests/land.rs`: a fixture with (a) a delivered chain whose free was deferred
   and (b) an abandoned attempt whose candidate was kept, both of a dead writer, and (c) one of a live other writer;
   after the next land, (a) and (b) are freed (retained count with worktree present back to zero for them), (c) is
   kept, and the land succeeds. A second case: the free is refused (lock held) and the land still succeeds.
5. Specs: `docs/platform/git/spec.md` (retained chains are freed by the next land as well as by `recover`) and
   `docs/platform/supervision/spec.md` (the land door's closing step); decision-history row citing
   `ds-ikrebviq4h` D3.
6. `changelog.d/261129-0800-land-frees-retained-candidates.md`: `- Fixed: each land now frees candidate checkouts that
   earlier lands left behind (its own, or a dead writer's), so .fgos/runtime/git-candidates stops growing.`

## Verify

`cargo test -p fgos-supervision --test land` and `cargo test -p fgos-git --test incidents` green, then
`cargo test -p fgos`. Pass: the fixture keeps (a) and (b) on the base tree and frees them after.

## Rollback

`git revert` the phase commit; freeing returns to `recover` only. Freed candidates are not restored (they were
finished chains; their pins named commits that are either on main or superseded).
