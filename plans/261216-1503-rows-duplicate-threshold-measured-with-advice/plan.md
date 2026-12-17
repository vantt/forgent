---
contract: plan-v1
title: "Opening a backlog row refuses only a near copy and names the rows it resembles"
status: done
priority: P2
blockedBy: []
footprint:
  - plans/261216-1503-rows-duplicate-threshold-measured-with-advice/**
  - packages/semantic-search/spaces.v1.json
  - packages/semantic-search/rust/tests/declarations.rs
  - packages/semantic-search/rust/tests/thread_spaces.rs
  - packages/agent-context-engine/rust/src/store.rs
  - packages/agent-context-engine/rust/tests/store.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/tests/backlog_add.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - docs/platform/semantic-search/spec.md
  - docs/platform/agent-context-engine/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261216-1503-rows-duplicate-threshold.md
  - packages/git/contracts/mutation-census.v1.json
source:
  - p-ruv3qjcgpj
created: 2026-12-16
lead: head:lead-forgent-261216-1503-rows-d-12cfa
host: fg-server2-jdp2bv
base: a90041c11349226ea4eb492cde4061162a7ad895
---

# Opening a backlog row refuses only a near copy and names the rows it resembles

## Outcome

`fgos backlog add` refuses a new row only when an open row scores 0.956 or more against it, a value measured on the 72
labelled pairs. When no row is refused, the answer's `warnings` names up to three open rows that score from 0.91 up to
0.956, so the caller can look before leaving two rows for one job. The space `rows` no longer declares a
`provisional` threshold.

## Decisions this plan rests on

Locked on the row (2026-12-16, owner approved, secretary chose): refuse at about 0.956, advise below it, do not score a
narrower text. This plan does not reopen them. It settles what the row left to the planner:

| Choice | Chosen | Rejected, and why |
|---|---|---|
| Advice floor | 0.91, at most 3 rows | 0.84, the rules floor: 99% of new rows would get advice. 0.90: 76% get it, with no more tier 1 duplicates found. 0.92: 28% get it, but three more duplicates go unnamed. At 0.91, 53% get it and it names 9 or 10 of the 12 duplicates that 0.956 lets through. |
| Where the floor lives | a constant beside `RowMatches` in `packages/agent-context-engine/rust/src/store.rs`, next to the existing use of `ADVISORY_TOP` | A new field in `spaces.v1.json`: it would change the contract of every space for one consumer. Reusing `ADVISORY_MIN` (0.84): it was chosen for rules, and scores of two spaces are not comparable. |
| How advice is shown | one string per row in the existing `warnings` list, prefixed `near-row: ` | A new answer field: every reader of `warnings` already shows the list, and the prefix matches the style of `dup-check-skipped: `. |

Measure: [reports/measure-advice-floor.md](reports/measure-advice-floor.md). Prior art reused: `nearest_rows` already
returns every hit, and `check_nearest` already gives advice for rules (top `ADVISORY_TOP`, never a refusal). Missing
today: `near_duplicate` in `apps/fgos/src/wiring/portfolio.rs` drops every hit below the threshold. Nothing was removed
earlier; the row door never gave advice.

## Acceptance criteria

1. [core] In `packages/semantic-search/spaces.v1.json` the space `rows` declares `0.956` with the source
   `plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md`; `rules` and
   `authority` are unchanged (`cargo test -p fgos-semantic-search --features index,test-embedder`).
2. [core] That report records, on the same 72 labelled pairs, how many duplicates and distinct pairs 0.956 refuses, and
   what each advice floor would show (read the file).
3. [core] The row search offers as advice the best three hits from 0.91 up to, not including, the refusal threshold,
   and never offers one that refuses (`cargo test -p fgos-agent-context-engine --test all store::`).
4. [core] `fgos backlog add` with a hit in that band creates the row and answers one `near-row: ` warning per hit, best
   first, each naming the id, path and score; with a hit at or above the threshold it still refuses `near-duplicate` and
   records nothing; with no hit in the band `warnings` is empty (`cargo test -p fgos --test backlog_add`).
5. [core] `packages/work-item/contracts/backlog-door.v1.json` says what `warnings` may hold
   (`cargo test -p fgos --test backlog_door_schema`), and the three specs state the new value, the advice band and the
   source, with no text left that calls the `rows` threshold `provisional` or 0.93 as a current fact (read the sections
   phase 1 names).

## Non-goals

- Scoring a narrower text (title and Done when): rejected on the row.
- The `rules` and `authority` thresholds and the rules check's own advice floor.
- The verb's help text: its sentence about `dup-check-skipped` stays true, and the warning explains itself. Changing it
  would also touch the command registry and its generated manifest.
- Catching duplicates written in different words for one cause; search by meaning cannot separate them (the measure).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| measured `rows` threshold value and source | semantic-search-spaces | changes one existing entry |
| advice band of the row search (`RowMatches::advice` and its floor constant) | agent-context-engine | grows the existing row search; the spec of this component owns the row check |
| `near-row: ` entries in the `warnings` of `backlog add` | work-item/backlog-door.v1 | grows an existing answer field |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measured threshold and advice through the row door](phase-01-threshold-and-advice.md) | - | packages/semantic-search/spaces.v1.json, packages/semantic-search/rust/tests/declarations.rs, packages/semantic-search/rust/tests/thread_spaces.rs, packages/agent-context-engine/rust/src/store.rs, packages/agent-context-engine/rust/tests/store.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_add.rs, packages/work-item/contracts/backlog-door.v1.json, docs/platform/semantic-search/spec.md, docs/platform/agent-context-engine/spec.md, docs/platform/supervision/spec.md, changelog.d/261216-1503-rows-duplicate-threshold.md, `packages/git/contracts/mutation-census.v1.json` | 1 | done |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> --test test/architecture.test.mjs | lead |
| land the closing report | fgos land --paths "plans/261216-1503-rows-duplicate-threshold-measured-with-advice/**" --message "<message>" | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One phase and one land: raising the threshold without the advice would silently stop reporting duplicates that are
refused today, so the two must reach main together, and one revert undoes both.

## Owner questions

None.

## Risks and rollback

- **Two hard distinct pairs scored 0.963 and 0.964 on the rows' later text** (the earlier measure's second run). A wrong
  refusal is still possible; the refusal names the row, and the caller can reword. Accepted with the owner's choice.
- **Advice is noise for some rows.** About half of new rows get it, about one row on average. It never blocks, and at most three lines appear.
- **`docs/platform/supervision/spec.md` is also in the footprint of the running plan
  `261216-1419-land-never-drops-conflicting-rust-edits`.** This plan edits only section 4.3. Merge main before closing.
- **Plain `fgos` changes only after a release is activated.** Until then the door keeps refusing at 0.93.
- Rollback: revert the land commit. No stored data changes; the index picks up the declared number on the next call.
