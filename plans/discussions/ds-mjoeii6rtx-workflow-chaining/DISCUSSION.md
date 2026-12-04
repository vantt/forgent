---
id: ds-mjoeii6rtx
title: "Chaining an item's workflows: declared artifacts in and out, and the workflowFor seam"
status: open
source:
  - p-xz3rns7o52
created: 2026-12-04
---

discussion: open

## Seed

Opened by the secretary (Miu) on the owner order of 2026-12-04, relayed by the shaper of `ds-3in4yb5thk`, which was split in three (D29, D30 of that discussion; D31: all three stay `open`). This discussion is set B of the split. Read `ds-3in4yb5thk` §3 rows 11, 12, 38, 40, 44 and 45 first, and its §7 "Hand-off of sets B and C". Park owner questions in the question store instead of waiting on them.

- **Outcome:** several short workflows of one item join by standardised artifacts, and the `workflowFor` seam names the next workflow from the item and the artifact just produced, on the one case engine.
- **Carries from `ds-3in4yb5thk`:**
  - D23: every workflow declares an input (an artifact type in a status) and an output (an artifact type); `workflowFor` stays and becomes a decision seam, with a smart decision part beside the table. The decision part is not designed yet.
  - D3's second half: a new item is opened only when the subject changes, with `discoveredFrom`.
  - D21: one engine for every workflow. The coding cutover already designed in workflow spec §10.2 is still to do.
  - D7's `ceiling` check at the seam: a stage past the item's ceiling is never entered (criterion 4).
  - Criterion 3: the supervisor's two hard-coded hand-offs (settled discussion to planner, ready plan to lead) go through the seam.
  - B's share of the retirements: Work's step machine, `runner/loop.mjs`, `operation-choice.mjs`, the four pools and `work-driver`.
- **Reads** the set A record (`ds-3in4yb5thk`, the work item record) and declares its stage mapping against that record's root stage list.
- **Not here:** the item record itself (set A) and pulling work in order within capacity (set C, `ds-ipvis4jkpc`).

## 1. Trạng thái hiện tại

2026-12-04: opened from the split of `ds-3in4yb5thk`. Nothing settled yet here; the decisions listed above were taken in that discussion and are carried, not reopened. No shaper is assigned yet; the secretary arranges one when the owner asks.

## 2. Mục tiêu & đề bài

Today an item's workflows are hand-wired: the supervisor passes a settled discussion to a planner and a ready plan to a lead through code, and `workflowFor` is a lookup table. The owner wants workflows of one item to chain by declared artifacts, with one engine, so the next workflow is named by a seam and not by hard-coded hand-offs. The design of the seam's smart decision part is the open part.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Notes |
|---|---|---|---|
| B1 | Design of the seam's decision part beside the declared table | open | D23 says the table alone is not enough; the part is not designed. |
| B2 | Finish the coding cutover to the one case engine | open | Workflow spec §10.2 holds the design; D21 says finish it, do not build a new engine. |
| B3 | Which retirements ship with this set and in what order | open | Step machine, `runner/loop.mjs`, `operation-choice.mjs`, the four pools, `work-driver`; each retired test names its new owner or the removed behaviour. |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Source |
|---|---|---|---|
| D23 (carried) | Workflows of one item join by standardised artifacts; `workflowFor` stays and becomes a decision seam. | 2026-12-01 | `ds-3in4yb5thk` D23 |
| D21 (carried) | One engine for every workflow. | 2026-11-29 | `ds-3in4yb5thk` D21 |
| D29-D31 (split) | This discussion is set B of the split of `ds-3in4yb5thk`; it stays `open`. | 2026-12-04 | owner order, via the shaper of `ds-3in4yb5thk` |

## 5. Q&A log

- 2026-12-04: opened by the secretary from the split. No round yet.

## 6. Thiết kế đã chốt {#design}

Nothing yet. The carried decisions above are the frame.

## 7. Danh mục hạng mục / task {#tasks}

Not drafted. Tasks follow once points B1 to B3 hold.
