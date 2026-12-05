# Phase 1: portfolio verdict through the referee (lead report)

Branch `work-pull-one-order-for-preparation-and-admission/p01`, tip `042e63f7c4`. Three units in one worktree:
`df7b48d9a5` (move the facts builder, add `portfolio_verdict` and `--portfolio`), `9cc42df4dc` (referee check
`exclusions-reported`, advisory in the portfolio ruleset) and `042e63f7c4` (review fixes).

## What ran

- **Unit 1 OOM-killed.** The kernel OOM-killed the first run when its run scope hit the 8 GB memory cap during the cargo
  build (journal: `fgos-run-cmd_1796484463275_1c3fcc39.scope`, memory peak 8G). It was rerun with `cargo -j 2` and
  continued from the partial edits. In the third unit, linking the `fgos` test binary still ran out of memory inside
  the sandbox, so the lead runs that suite outside the sandbox.
- **Footprint widened three times** with `fgos supervisor widen`:
  - The referee catalog, ruleset, tests, contract and spec, for criterion 3. Overlap must come out as advice, and
    the referee had no check that reports exclusions as advisory when no unit declares a layer (D3: close the gap
    inside the referee).
  - `src/cli/command-registry.mjs` and `command-routes.json`, for criterion 4. The manifest and the routes file are
    generated from the registry, and without the registry change the host refused `--portfolio` as an unknown flag.
  - The referee's `verdict.rs` and `lib.rs`, for criterion 3, so that `derive_kind` is exported and supervision
    calls it instead of copying it.

## Proof (run by the lead, outside the sandbox)

| Check | Result |
|---|---|
| `cargo test -p fgos-resource-referee` | 23 passed |
| `cargo test -p fgos-supervision --test portfolio_verdict` | 9 passed |
| `cargo test -p fgos resource_check` | 21 passed. The existing `--plan`/`--units` cases are unchanged. |
| `node --test test/rust-host/command-routes.test.mjs` | 20 passed |
| `node scripts/export-command-selectors.mjs --check` | clean |
| `fgos resource-check --portfolio --json` (the branch's built binary, on the live tree) | 210 plans read; unreadable plans listed under `source.refused`; 21 `exclusion-reported` findings (advisory); 5 `dangling-edge` findings (blocking) in old plans; exit 3 (reject) |

The 5 dangling edges are real `blockedBy` values in old plans that name no plan directory, for example
`project:plan/260930-tier-rigor-consolidation`. Phase 3 records them in `verdict-vs-today.md`, as the plan's risk
table says.

Release checks `c-35549` and `c-40846` (the rerun after the supervisor's disk notice; 82 GB free) both gave
`cargo test --workspace` green and `npm test` 6668 pass / 1 fail. The one red test is `closing-block.test.mjs:155`
("a clean doctor ends the tail..."): doctor named a fix on a clean project. It is a failure that already exists on
main, independent of this branch. It fails the same way in the supervisor's release checks of main at 21:48, 22:28 and
23:01 and on plan 261205-0611's branch at 23:57, and backlog row `p-5dp7ira76a` records it. Disk was not the cause.

## Review

The reviewer reported 10 findings. Dispositions:

- **Accepted and fixed in `042e63f7c4`; recheck reviewer confirmed:** items 1-6 and 8-10. These are: host refused
  `--portfolio`; one unreadable `plan.md` aborted the portfolio; the focus filter dropped node-less findings, so
  truncated input read as accept; an unknown focus was accepted; the verdict derivation was copied out of the referee;
  `exclusion-reported` was missing from the contract findings list; the invoke line was wrong; the wiring test proved
  verdict semantics a second time; no changelog fragment.
- **Accepted in part (7):** the CLI now applies `effective_footprint` with pending widens, as the admission reader
  does. The remaining input difference is intended: the CLI reads the working tree (a planner checks its own draft)
  and admission reads the trunk tip. Phase 3 owns admission's side of this.
- **Deferred** (minor recheck notes, no behaviour in this phase depends on them):
  - `resource_check.rs:578` matches the `input-missing` code as a substring of the message.
  - No wiring test covers pending widens on the portfolio path.
  - A refused `ready` plan is only a read-only node, so `--portfolio` can still accept while listing the refusal.
    That is the agreed behaviour ("the run goes on"); admission marks the same case `needsJudgement`.
  - `pending_store` is built from the same four lines as in `supervision.rs`, which was outside this unit's write
    scope.

## Gate and land

The first `fgos land` was refused by the `cargo fmt --all --check` gate (formatting only). Unit `d3ba7c4bdd` ran
rustfmt on the three files, and its diff is empty when whitespace is ignored. The second land passed every land gate
and landed as `2f11a8d377`; the phase worktree was removed. The supervisor was asked to remove the two check checkouts
that the release checks left behind (`release-check-chk-c-35549-...` and `release-check-chk-c-40846-...`).
