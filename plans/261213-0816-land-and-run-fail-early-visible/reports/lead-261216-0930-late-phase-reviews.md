# Reviews of phases 7 and 8 after they landed (lead, 2026-12-16)

Phases 2, 4, 7 and 8 were already on main when this lead session started: 2 in 01b11ee0af, 4 in c7a28be556, 7 in 60ff368e46
and 8 in 3d6c9b4f4f. Phases 7 and 8 came in with the combined `land/speed-all` merge (6d77af7b85), and the plan held no
review of them. Each was reviewed by an independent read-only reviewer against its phase file, on the current main.

## Phase 7

- 1, `FGOS_HEAD_TICKET_PROGRESS` reaches a unit run's verify command, so a nested verb can overwrite the parent ticket's
  progress: **accepted**, fixed on `.../p07`.
- 2, the slot wait is lost when the prepare fails: **accepted**, same unit.
- 3, a `--paths` land shows no progress and no `slot-wait` step: **accepted**, same unit (criterion 2 says every land ticket).
- 4, the attempt record has no measure per step, and gate passes of earlier attempts are not recorded: **accepted**, same unit.
- 5, a refused land carries the steps only as text: **accepted**, same unit.
- 6, gate `when` lists miss paths their tests read: **accepted** for `test/**`, `package.json`, `herdr-dashboard/**` and
  `plugins/**`. **Rejected** for `docs/**` and `plans/backlog/**` on the run-tests gate: a land of only those paths does not run
  that gate at all, so reusing it across such a move lands nothing that the same two lands in the other order would
  not. Adding them would also make every docs land run the gate.
- 7, `plans/**` on the `cargo test` gate contradicts criterion 9: **accepted**, removed. The one reader is
  `every_contract_plan_of_this_repo_reads`, and a plans-only land already skips that gate because no crate changed.
- N1, a gate is reused although the land's own files changed between attempts: **accepted**, same unit.
- N2, a `.fgos/` glob in a gate's `when` never matches: **deferred**; no gate uses one.
- N3, three extra progress phase names: **rejected**; the view prints any name.
- N4, the status line keeps its `fgos: ` prefix: **rejected**; the Node client prints the same prefix, so the lines are equal.
- The two weak tests (no gate under the slot; full step order): **accepted**, same unit.

## Phase 8

- B1, the trim never reaches the warm pool (54 GB of a 60 GB budget on 2026-12-16): **accepted, blocking**, fixed in f21faf619f
  on `.../p08`. The footprint was widened for it under criterion 14.
- N1, the Git prepare judges a wider path set than the early check: **deferred**; older than this plan. Backlog row.
- N2, a dirty regenerated file in the main checkout is refused only after the push: **deferred**; older than this plan. Backlog row.
- N3, door files changed under the slot are not regenerated: **deferred**; no path of `land.regenerate.when` can reach it here.
- N4, the lock registry note had the order backwards: **accepted**, same unit as B1.
- N5, a gate orphaned by SIGKILL may write into a freed slot: **deferred**; it needs a hard kill in the middle of a gate.
- N6, N7, N8, a misleading refusal text, a stale comment and three untested refusal paths: **deferred**.

## Test runs on main at e1da73d680

Passed: `fgos-supervision --test land` 187, `fgos-git --test land` 43, `fgos-execution-engine --test unit_run` 75,
`ticket_progress` 5, `wiring::supervision::tests` 37, `supervise_crash` 2.

- `supervise_crash` needs `cargo build -p fgos-run-supervisor --example internal_harness` first; the command in criterion 8
  alone fails with "No such file or directory" on a clean target.
- `test/session-host/head-request.test.mjs` cannot run in the lead's sandbox (the worktree's `.fgos/runtime` is read-only), so
  the land runs it through `--test`.
