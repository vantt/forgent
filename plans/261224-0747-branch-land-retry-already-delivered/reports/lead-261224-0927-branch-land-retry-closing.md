# Closing report: a branch land already starts over when main moves (p-vy7ovg75de)

The behaviour the row asks for was already on main, and the proof is now on main too:
[confirm-branch-land-retry.md](confirm-branch-land-retry.md), landed as `dabbbd13ac` on 2026-12-24 10:29 +07.
No code changed. A move of main during the land's first step still refuses; row `p-fll4en3jwm` holds that.

## Criteria

| # | Evidence |
|---|---|
| 1, 2, 3 | The five named tests are `ok` in the worker's raw output, read by the lead (unit `unit-run-1798078659757-b5470eb6`) |
| 4 | `cargo test -p fgos-land --test land` on `0d983d2129`: 74 passed, 0 failed. `packages/land` and `Cargo.lock` were the same on main just before the land. The report is on main |

## Checks on `ae2aeac04e`, the landed branch tip

| Check | Result |
|---|---|
| Closing gate, ticket `c-7131-1798079039649` | green, no new red: node and rust suites, authority, format |
| Plan contract, authority, format, citations | pass; run one by one, because a lead has no grant for `fgos coding verify`. Citations ran with the main checkout's script on the branch tree |
| Affected tests (`fgos coding test run --base`) | not run: the sandbox cannot stage the Git addon in the worktree. The closing gate ran both whole suites on the host |

## Findings

- Plan check: the plan is still needed and still true. It could not confirm `p-fll4en3jwm`; the lead read it, and it is open.
- Review, one minor finding: the report said a land starts over on every later move. Accepted, corrected in
  `ae2aeac04e`, rechecked by an independent reviewer: true against the source, and nothing else changed.

## Deviations

- The case `wf-run-1798078569360-11a6afd2` never reached `child-verified`: the lead's door does not forward `--verify`.
  Its `workflow gate` refused `entry-milestone-unmet`. The closing gate is the proof instead.
- Frame used: 5 of 8 dispatches, both writing ones.

## Left for others

- The supervisor: close the case above (a lead has no grant), and run the checkpoint that closes the row.
- No debt and no live-proof follow-up. The land removed the plan's branch and worktree.
