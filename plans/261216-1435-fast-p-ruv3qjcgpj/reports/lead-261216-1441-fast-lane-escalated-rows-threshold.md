# Fast lane escalated: the rows threshold needs the full path

Row `p-ruv3qjcgpj`. The plan is withdrawn. No code was written, no worktree was created, nothing but this plan
directory changed.

## Why

The decision on the row is "refuse at about 0.956 and give advice below it". The number alone is a small change. The
advice is not:

- `fgos backlog add` gives no advice today. `near_duplicate` in `apps/fgos/src/wiring/portfolio.rs` keeps only a hit at
  or above the threshold and drops the rest, although `nearest_rows` already returns them.
- Giving advice means a new text in the `warnings` of the answer. The contract
  `packages/work-item/contracts/backlog-door.v1.json` says `warnings` holds `dup-check-skipped`, "otherwise empty".
  `**/contracts/**` is a guarded path of the fast lane.
- With its tests and specs the change is ten files; the limit is six.

`fgos supervisor widen` answered `fast-lane-not-small: packages/work-item/contracts/backlog-door.v1.json matches a
guarded path` (ticket `c-2218-1797406849514`).

Landing only the number was rejected: the door would stop refusing 4 of the 12 labelled duplicates it refuses at 0.93
and say nothing about them, which is not what was decided.

## Files the full plan needs

| File | Change |
|---|---|
| `packages/semantic-search/spaces.v1.json` | `rows` threshold 0.956, source the measure report |
| `packages/semantic-search/rust/tests/declarations.rs` | the asserted `rows` value and source |
| `packages/agent-context-engine/rust/tests/store.rs` | the asserted 0.93, and the comment "Both declarations carry 0.93 today" |
| `apps/fgos/src/wiring/portfolio.rs` | `NearRows` and `near_duplicate` hand back the candidates below the threshold; `add_backlog_row` puts them in `warnings` |
| `apps/fgos/tests/backlog_add.rs` | the door's proof: a hit below the threshold creates the row with a warning naming the near row |
| `packages/work-item/contracts/backlog-door.v1.json` | what `warnings` may hold (guarded) |
| `docs/platform/semantic-search/spec.md` | sections 3, 11 and 12, and the decision history |
| `docs/platform/agent-context-engine/spec.md` | section 6.1, the `rows` paragraph |
| `docs/platform/supervision/spec.md` | section 4.3, "Near duplicate"; it also still says the row check uses the rule writer's threshold |
| `changelog.d/` | one fragment |

## What is already known

- The measure exists on the same 72 pairs: `plans/261210-1810-semantic-search-space/reports/measure-rows-threshold.md`,
  main run. At 0.956: 8 of 20 tier 1 duplicates and 0 of 42 distinct pairs refused. The highest distinct pair is 0.955.
- In that report's second run (rows as they are now) two distinct pairs score 0.963 and 0.964, so 0.956 is not free of
  false refusals there.
- Reuse for the advice: `ADVISORY_MIN` (0.84) and `ADVISORY_TOP` (3) in
  `packages/agent-context-engine/rust/src/check.rs`. All 12 duplicates missed at 0.956 score 0.876 or more, so that floor
  includes them; whether each is in the top three was not measured. About 68% of unrelated pairs also score 0.84 or
  more, so with that floor almost every new row would carry advice. The plan should choose the floor knowingly.
