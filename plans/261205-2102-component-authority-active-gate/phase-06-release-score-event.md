# Phase 6: Release scan records the score

Capability: `code:implement`. Decision: D6. The `release.checks` entry (step 4) waits on the owner question listed in
`plan.md` § Owner questions; steps 1-3 do not.

## Inputs

- Phase 4's `--all` result (counts by layering and rule, `exceptions`, `unchecked`).
- Event writes from Rust: `apps/fgos/src/wiring/supervision.rs` (`fgos supervisor raise`) writes through the
  event-store crate; copy that path (L1: the measure is a log event, not a file on main; rule writes-to-main).
- Backlog rows name their component in `area` (`plans/backlog/p-*.md`); read them through the portfolio door the area
  check uses (`apps/fgos/src/wiring/portfolio.rs`), never by parsing by hand.
- Release recipe: `.fgos/config.yaml` `release.checks` (protected key `release`); checks run with no shell in a clean
  checkout of the trunk tip, with no inherited `FGOS_*` variable.

## Files it may write

As in the phase table row 6.

## Steps

1. `check/score.rs`: from an `--all` result build the measure (counts by layering and rule, `exceptions` lines,
   `unchecked` files, per-component violation counts).
2. `--record` on `--all`: append one measure event to the project's event store (find the stream and type naming
   rule from the nearest earlier Rust-written event with `git log -S`), read the previous measure event, print every
   count that rose, and print the top five components by violations, each with the open backlog rows whose `area` is
   that component. A missing previous measure prints "first measure". The command fails only if the scan or the write
   cannot run, never on counts.
3. Tests: `packages/component-authority/rust/tests/check_score.rs` owns the measure and the rise comparison; one
   wiring proof in `apps/fgos/tests/authority_check.rs` that `--record` twice writes two events and the second reports
   a count that rose after a violating edge is added.
4. After the owner answers A: add one `release.checks` entry running the working-tree host (the activated release may
   not yet have `check`), e.g. `npm run fgos:dev -- authority check --all --record`, and prove in a clean checkout
   that the event lands in the project's store, not the checkout's. With answer B, skip this step and record the
   choice in the phase report.

## Verify

`cargo test -p fgos-component-authority --test check_score` and `cargo test -p fgos --test authority_check` pass;
with step 4, one `fgos release check --worktree <path>` run by the lead shows the measure event.

## Rollback

Revert the phase commit; recorded measure events stay as log history and are harmless.
