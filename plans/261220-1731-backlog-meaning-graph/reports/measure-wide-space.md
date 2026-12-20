# The wide space `rows-closed`: measured and built

Date: 2026-12-20. Phase 07 of plan `261220-1731-backlog-meaning-graph`. Reads the corpus, the scores and the 60-row
labelled sample of [measure-candidates.md](measure-candidates.md); the table below is printed by
[measure/wide.py](measure/wide.py) (`python3 wide.py <scratch> [closed,plan]`).

## Result

- **Built.** Phase 03's rule (at least 3 labelled cases the open-row space misses, at no more noise than the measured
  advice floor) holds with room: 19 of 60 sampled rows have a closed row or a plan of the same cause among the top three
  of the wide space, 6 of them "already done" outright.
- **Floor 0.93, top 3, advice only.** At 0.93 the space advises 28% of the 486 open rows with 0.46 rows named per row
  (the open-row advice floor: 53% and 1.06), reaches 10 of the 19 cases (4 of the 6 "already done"), and 43% of the
  pairs it shows are a real case (precision 0.43; at the open floor of 0.91 it would be 0.19).
- It is declared as space `rows-closed` (`packages/semantic-search/spaces.v1.json`), read by `nearest_done` of
  `packages/agent-context-engine/rust/src/store.rs`. It refuses nothing.
- **Not done here:** showing the advice in the `backlog add` answer (file `apps/fgos/src/wiring/backlog_host.rs`, owned
  by phase 06 of this plan), and the source of the closed rows' text at run time (below). Both are a named follow-up row.

## The floor, by source

Ranking inside the closed rows and plan files only, at most 3 shown. "Cases" are the labelled rows of
measure-candidates.md (Xd: already done, Xc: same cause) whose labelled pair is among the 3 shown. Rows advised and
rows named are over all 486 open rows.

| Floor | Source | open rows advised | rows named per row | pairs shown (sample) | pairs a real case | precision | sample rows with a case (Xd, Xc, any) |
|---|---|---|---|---|---|---|---|
| 0.920 | closed and plans | 51% | 1.09 | 65 | 18 | 0.28 | 5, 13, 16 |
| 0.925 | closed and plans | 39% | 0.74 | 47 | 15 | 0.32 | 4, 11, 13 |
| **0.930** | **closed and plans** | **28%** | **0.46** | **28** | **12** | **0.43** | **4, 8, 10** |
| 0.935 | closed and plans | 19% | 0.26 | 23 | 11 | 0.48 | 4, 7, 9 |
| 0.940 | closed and plans | 13% | 0.16 | 17 | 9 | 0.53 | 4, 5, 7 |
| 0.930 | closed rows only | 18% | 0.26 | 16 | 7 | 0.44 | 2, 5, 6 |
| 0.930 | plans only | 17% | 0.23 | 14 | 5 | 0.36 | 2, 3, 5 |
| 0.920 | closed rows only | 37% | 0.69 | 45 | 12 | 0.27 | 3, 9, 11 |
| 0.920 | plans only | 39% | 0.75 | 41 | 7 | 0.17 | 2, 5, 7 |

(the full grid, 0.90 to 0.95, is in [measure/tables.txt](measure/tables.txt); that run printed 0.925 and 0.935 as 0.93
and 0.94 because of its two-decimal format, fixed in `wide.py`).

Why 0.93:

- The rule sets the ceiling on noise at the open advice floor (53%, 1.06); 0.92 is level with it (51%, 1.09) and slightly
  worse on rows named, 0.93 is half of it.
- Below 0.93 each step lowers precision for little: 0.92 adds 6 sampled rows with a case (1 "already done") and 37 more
  pairs to read; going up to 0.94 loses 3 of the 10 cases.
- It is the same number as `rules` and `authority`, which has no bearing on the score of this space but makes the three
  advice floors easy to hold in mind.
- Either source alone is enough to meet the rule (closed rows alone: 6 sample rows with a case at 0.93, 11 at 0.92; plans
  alone: 5 at 0.93), but they find different cases, so one space holds both.

## Limits

- The floor is chosen on the same labelled sample it is judged on; there is no second labelled set (the same limit
  as the open advice floor).
- One labeller. The "already done" label (Xd) is strict (6 rows); the "same cause" label (Xc) is lenient.
- **Where the text of a closed row comes from at run time is not settled.** The measure took closed rows from the commit
  before they left `plans/backlog/`, and plan files from the tree. The event record keeps a closed row's title, not its
  prose, and `plans/backlog/` no longer holds it, so the door that shows the advice must get closed text from the git
  history (`git log --diff-filter=D` and `git show`, 776 files took a few seconds in the measure) or from a mirror the
  space keeps and grows at each row close. Plan files alone are in the tree and already reach 5 sample rows with a case at 0.93 (of 10);
  a first wiring may start with them. This is the first step of the follow-up row.
- Paths: the store takes the closed row and plan files under `done/<id>.md`; the asked row keeps its
  `plans/backlog/` path.

## What was built

| File | Change |
|---|---|
| `packages/semantic-search/spaces.v1.json`, `rust/src/space.rs`, `rust/src/lib.rs` | space `rows-closed` (owner agent-context-engine, mirror, fixed profile, thread worker, threshold 0.93 measured here), constant `ROWS_CLOSED` |
| `packages/agent-context-engine/rust/src/store.rs` | `nearest_done` and `DoneMatches::advice` (top 3 from the floor); `nearest_rows` and `nearest_done` share one private search `nearest_in`, so the second reader is not a copy of the first |
| `packages/semantic-search/rust/tests/declarations.rs`, `packages/agent-context-engine/rust/tests/store.rs` | the declaration is proven in the declaration test (shape, threshold source, index options, the refusal text listing the ids); the behaviour (own floor, a corpus apart from the open rows, top 3 from the floor, no open row returned) in one store test |
| `docs/platform/semantic-search/spec.md` | table row, a paragraph, the measured fact, the decision line |

The owner of the space is agent-context-engine, not work-item as the phase draft said: the reader is in that crate's
store beside `nearest_rows`, and the declared owner is the component that holds the reading code.
