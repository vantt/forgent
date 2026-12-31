# Merge-slot hold of a print

Step 8 of phase 3, measured 2026-12-31 on fg-server. **The median is 15.95 s, over the 15 s line of step 8: the lead decides before phase 8 whether criterion 14 stands.**

## Five prints

| Print | `slotHeldMs` | Whole land | 1-minute load at its start |
|---|---|---|---|
| 0 | 15,952 | 27.6 s | 31.3 |
| 1 | 16,448 | 29.7 s | 26.9 |
| 2 | 17,804 | 27.7 s | 22.1 |
| 3 | 5,829 | 11.2 s | 20.9 |
| 4 | 13,715 | 19.5 s | 24.0 |
| **Median** | **15,952** | | |

## How

A temporary harness in `apps/fgos/tests/backlog_print.rs` (removed afterwards) made a scratch bare origin from this worktree's `HEAD` and a clone of it (773 open row files). The project's origin and store were not used. Each print branch was made by hand with a diff like a real print: the index, 20 row files and 3 archive moves (27 landed paths), new content and new rows each time. It was landed with `land_print`, so with the print's consent and `leave_local_behind`. The record was not seeded: the hold depends on the land, not on the rendering.

## Beside real lands

The planner's figures from `plan.md` (Facts), not re-read here: since 2026-12-24 branch lands held the slot p50 12.0 s (83 lands) and paths lands p50 7.7 s (79); since 2026-12-28, 9.8 s and 5.9 s.

## Reading it

- The load was 21 to 31 during the run, and the spread (5.8 s to 17.8 s) is wide. These five numbers do not say what the hold is on an idle machine.
- The harness is a debug build of the host code. A release build was not measured.
- Limit of criterion 14 per day: at most 6 prints of this median would hold the slot about 96 s, under 120 s.
