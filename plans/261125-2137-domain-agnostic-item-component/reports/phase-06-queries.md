# Phase 6 report: queries over the view

Status: done. Branch `domain-agnostic-item-component/p06` (commits `e054227a2b`, `e9dfcbf360`).

## What landed

`packages/work-item/rust/src/query/`: `ready`, `order`, `what_if`, `stale_blocked`, `top_unblock`, `goal_scope`,
`goals`. Each returns only the rows asked for. Tests in `packages/work-item/rust/tests/query/` (19, green);
`cargo test -p fgos-work-item` green (57 model, 19 query).

## Bench

`cargo bench -p fgos-work-item` (release, in-process). The synthetic view has 1000 items and 3 `dependsOn` links
each, pointing at distinct items among the 20 numbered just below (so dependency chains run deep). About 15% of
items are `done`, plus one goal: 1001 items and 2994 links in total.

| query | mean | worst | rows |
|---|---|---|---|
| ready | 30.8 µs | 92.3 µs | 5 |
| order | 2.40 ms | 3.70 ms | 849 |
| what-if | 51.6 µs | 84.1 µs | 0 |
| stale-blocked | 19.6 µs | 37.0 µs | 143 |
| top-unblock | 2.10 ms | 2.63 ms | 6 |
| top-unblock (goal) | 2.40 ms | 4.48 ms | 5 |
| goal | 230 µs | 265 µs | 950 |
| goals | 2.4 µs | 8.3 µs | 1 |

Every query is under the 10 ms in-process target. The 100 ms end-to-end target is phase 16's.

## Review dispositions

- **Accepted, rechecked:** the first bench graph had no depth. Its link formula `(n*(k*7+3)+k) % n` reduces to `k`,
  so every item depended on the same three. On a deep graph `top_unblock` took 64-104 ms. Fixed by the deep
  synthetic graph above and a dense-index `top_unblock`/`goal_scope`, then re-measured.
- **Accepted, rechecked:** `order` now returns the cycle members instead of an empty order.
- **Accepted, rechecked:** added tests for what-if on a done item, the top-unblock tie-break and a cycle, the
  stale-blocked boundary, ceiling with a stage outside the root list, and a full-timestamp `notBefore`.
- **Accepted (documented):** `now` and cutoffs are full UTC timestamps.
- **Deferred to phase 8, named here:** `stale_blocked` measures age from `created`, because the view keeps no
  status-since time. `ready` lists `todo` items that a claim is already working on. Phase 8's door should filter
  claimed items. A status-since fact needs a model change outside this phase's footprint.
- **Deferred to phase 15 (spec):** `order` counts a `wontfix` dependency as resolved, while `ready` requires
  `done`/`delivered` as the phase file states. An item whose dependency is `wontfix` is never ready, and no query
  reports it. The spec should settle the rule.
- **Accepted as is:** `top_unblock` and `goal_scope` walk reachability by hand, because `fgos-graph` has no
  closure call. `order` uses `fgos-graph` layers.
