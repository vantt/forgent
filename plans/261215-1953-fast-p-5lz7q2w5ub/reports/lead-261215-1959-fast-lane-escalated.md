# p-5lz7q2w5ub leaves the fast lane: the fix needs a guarded contract

Status: withdrawn. No code was written, no worktree was created, and no row was changed. The cause is established below.

## Why it cannot stay in the fast lane

A source row sits at `backlog` when its plan closes, and the transition table in
`packages/work-item/contracts/work-item-vocabulary.v2.json` has no edge from `backlog` or `todo` to `done`. Only
`delivered` reaches `done`. `done_is_reached_only_from_delivered` in `packages/work-item/rust/tests/model/transitions.rs`
holds that on purpose. The file matches the fast-lane guarded glob `**/contracts/**`
(`packages/supervision/contracts/plan-vocabulary.v1.json`). Writing the status event around the table would change the
same contract without saying so. I did not call `widen` on the guarded path.

## Why the two lands passed

`checkpoint_close_items` does refuse such a row, but by this reading it was never asked about these two.

1. A land looks for plans turning `done` in `close_cited_items_in` (`packages/supervision/rust/src/land.rs`). It reads
   `status` from the `plan.md` file, and only for plans inside the land's own paths.
2. The checkpoint runs after that. It renders the plan's status from the store into `plan.md` in the same commit.
3. The lead procedure sets the plan `done` in the store with `fgos backlog set`. The file still says `running` at step 1,
   so nothing is closed, and step 2 then writes `done`. Every later land sees a plan that was already `done`.

| Plan | Evidence |
|---|---|
| 261215-1907-fast-p-35tyozig4z | Its last store event is 12:15:21Z; its file still said `running` in 660b87777d; the closing land c6866b6982 is 12:24:05Z and carries `done`. |
| 261215-1738-fast-p-ul4fzg7m7f | Its file still said `running` in 7ef090b1cc (10:59:05Z). Its last store event is 10:59:12Z. The `done` was rendered by 660b87777d, the land of another plan. |

This comes from the code, the commits and the last event time of each plan. The full event log was not read and the
fault was not reproduced in a test.

The second case matters for the design: the land that renders `done` may belong to a different plan, so looking only at
the caller's paths is not enough.

## What the full path has to change

- The table: a way from `backlog` and `todo` to `done` for a plan close, carrying the plan as the reason. Whether it is a
  plain edge or one with a condition limited to a plan close is a contract decision.
- The land: judge "this plan turns done" from the status the land will commit, including plans the checkpoint renders,
  not from the file before the render.
- `Deferred::Close` and the dry run in `apps/fgos/src/wiring/session_write_publish.rs`: pass the plan as the reason;
  today the close carries none.
- Both parts must ship together. The land fix alone would make every close of a plan with a `backlog` row refuse.
- The existing wiring test seeds its row as `delivered` and edits `plan.md` by hand, so it misses both faults. It should
  start from a `backlog` row and a plan set `done` in the store.

Rows read `done` only after a release with the fix is activated. The rows already open also need a repair, because their
plans are already `done` on main and no later land will close them.

## Rows still open under a done plan

Scanned 2026-12-15, `keepOpen` excluded: 22 plan-row pairs, 20 rows, all at `backlog`. None was judged here as finished or
open on purpose.

| Plan | Rows |
|---|---|
| 261124-1853-confinement-to-rust | p-oqs75qwyco |
| 261125-2137-domain-agnostic-item-component | p-xz3rns7o52 |
| 261202-0538-tier-0-process-and-shared-leaves-one-door | p-pjc36yau3r |
| 261202-1059-tier-1-identity-config-holder-lock-one-door | p-fzuhplcgan, p-4vrkzdsrop, p-2bs36vzzlc, p-fimvrao5qk, p-5tpnkvzorq |
| 261203-0800-tier-2-git-terminal-rotation-one-door | p-w26qcthj37, p-jjusaqtge3 |
| 261203-1159-tier-4-run-supervisor-launch-gate-mailbox | p-gu5u2zrj35 |
| 261203-1922-tiers-0-3-late-rows | p-ychq22hffn |
| 261205-1653-stabilize-speed-resources-and-flaky-tests | p-lkankv25yz, p-gjurdvd6a7 |
| 261208-1033-full-gate-green-under-load | p-lkankv25yz, p-gjurdvd6a7 |
| 261208-1813-no-waiting-on-people | p-jeiiqpugwc |
| 261213-0816-stop-self-congestion | p-pe3zvyr3sk, p-7svdtjfsij |
| 261215-1038-land-ignored-collision-bounded | p-w5meuxhkgy |
| 261215-1738-fast-p-ul4fzg7m7f | p-ul4fzg7m7f |
| 261215-1907-fast-p-35tyozig4z | p-35tyozig4z |
