# Phase 7: Retire the Node order modules

Status: done (by harden-next-round, re-plan 2026-12-17). Capability: code:implement. Decisions: ds-3in4yb5thk D26
(b), (c); criterion 8.

## What happened

The modules this phase was to delete are gone from main, with their tests, retired by harden-next-round under
D-ADR0093 ("port none"):

- `ff458fddbb` deleted `src/state/priority-formula.mjs` and `test/state/priority-formula.test.mjs`.
- `c59e306753` (harden 5m) deleted `src/state/frontier.mjs`, `src/state/impact.mjs` (`rankImpact`) and
  `test/state/frontier.test.mjs`, `test/state/impact.test.mjs`.
- `84d165f7ae` (harden 5p) removed `bin/`; `src/` keeps no `state/` or `intake/` directory.

Each retired test was retired by those commits, which name the removed behaviour. The order behaviour itself now has
one owner, `packages/supervision/rust/tests/pull_order.rs` (phase 4).

## Verify
`ls src/state/frontier.mjs src/state/priority-formula.mjs` fails and `rg -n "rankImpact" src bin scripts` is empty
(re-run in phase 9).
