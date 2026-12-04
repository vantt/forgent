# Tier 9: phases 10-12 landed; phase 13 parked on two tier-8 watcher tests (2026-12-04)

## Status

Fourteen of the fifteen phases are on main. Phase 13 is parked because its full gate is red on two tests in
`apps/fgos/tests/supervision_verbs.rs`. Those tests check the watcher tick (tier 8's code), and they were already red
before this plan touched that file. Cargo stops at the first failing test binary, so the rest of the workspace, including
`fgos-distribution`, never ran in that gate. The closing work is ready on branch `tier-9-surface/p13i` and has not
landed.

| Phase | Land | Note |
|---|---|---|
| 10 one confined arm, `land --catch-up` | 272db3fbae | The skill says `--catch-up` is host-side only, and a confined supervisor sends it to `lead:SUPERVISOR`. The three catch-up tests passed unconfined in the gate. |
| 11 specs | f01a48ad09 | The retired `fgos setup` text is gone and two overclaims are narrowed. |
| 12 model rows | fdf11b751a | The claude-plugin portal now points at `host-surface`. The views were not re-rendered at land (see below). |
| 13 (fixes landed early for tier 8) | 2b631935a7, ba91257339 | `registrations.test.mjs` now counts 108 rows, the #7 list and the how-to were regenerated, and the `cli_tests.rs` doctor assertion now expects `fgctl init`. |

## Phase 13 branch `tier-9-surface/p13i` (ready, not landed)

- `changelog.d/261204-2045-tier-9-surface.md`.
- 18 source rows set `done` with their commits. p-k4tf5aerpc stays open: q-hpop5mji6y makes its gc clause debt.
  p-d3vxsgz6to stays open for item 1, the null reason on direct probe rows.
- The model views were re-rendered for phase 12's model edits. The worker sandbox could not run `fgos authority render`,
  so the views were rendered from a `git archive` copy by the activated host and applied as a patch. They are
  byte-identical to the supervisor's 0adcce7148 on main.

## Full gate on p13i (ticket c-68769-1796393584193, tip a9e2c01e23 plus 105af7e2f0)

- **npm test:** 6642 pass and 1 fail. The failure was a bare `RUL104` citation in the closing note of p-k4tf5aerpc,
  fixed in 105af7e2f0.
- **cargo test --workspace:** two failures in `supervision_verbs` that are not from this plan:
  - `a_row_routed_to_notify_runs_the_mailbox_verb_and_is_counted_as_a_notify_or_an_error` (:367, `errors 1`);
  - `wake_with_no_live_supervisor_and_an_unhandled_event_starts_one_through_session_start` (:432, `wakes 0`).

  Both also failed in the `p03b` gate at 18:13 (c-10105-1796381341328), before phase 10 existed. The wake test's
  premise, that no supervisor is live, may read this machine's live sessions. This was raised as coordination-help
  c7f3bfbca099c056.
- **Earlier gate (c-60461-1796391685423):** two canary-wrapper tests in `test/scripts/run-test-canary.test.mjs`
  failed. `ensureHostBin` proves a named host again whenever the binary's size or mtime changes. They passed in the
  next run, so they are flaky and not from this plan.

## Rows that close only on a recorded run

- **p-cgf7ssy6ua:** no evidence yet. The `fgos-distribution` git-probe tests did not run, because cargo stopped at
  `fgos`. It is named, not closed.
- **p-5d2e1c9a:** the gate ran the `umask 002` cases it carries (`test/rust-host` driver directories and the private
  home under a 002 umask). It did not run the whole rust-host fixture suite under `umask 002` as the row's Done-when
  asks. It is named, not closed.

## To finish

When `supervision_verbs` is green on main (fixed or owned by tier 8), merge main into `p13i`, run
`fgos release check --worktree` on it, land `p13i`, and set phase 13 and the plan to `done`.

## Process notes

- The sandbox refuses three steps: running `fgos`/`rustfmt` (authority render, cargo fmt), reading outside the
  worktree, and committing a path that was already dirty when the unit started. Each cost a second unit.
- After a phase changes `packages/component-authority/model/`, the land gate does not catch view drift. Only
  `cargo test -p fgos --test authority` does, and only in the full gate.
- A land that names `--test` files does not rebuild the release binaries (backlog p-5l2evsjdew).
