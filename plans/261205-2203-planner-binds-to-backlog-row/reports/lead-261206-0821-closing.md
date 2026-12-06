# Closing report: a planner binds to a settled backlog row

Status: done, 2026-12-06.

## What landed

| phase | land commit | proof |
|---|---|---|
| 1, planner head binds to a row (Node) | 780ca7587b | node --test test/session-host/head-plan.test.mjs test/session-host/head-start.test.mjs |
| 2, planner claim writes a row (Rust) | b1a533a0d9 | cargo test -p fgos-supervision; cargo test -p fgos --test supervision_verbs |
| 3, doctrine, docs, changelog | 5259e786fd | full gate on the closing branch (fgos release check) |

## Corrections made during the run

- The plan and phase 2 said a row needs a `## Done when` section. Every real row (694 of 694) and the row writer use `# Done when`. The reviewer caught it; the claim now matches a `Done when` heading at any level, outside code fences. Plan text corrected in 3ef66b86ed.
- A worker's wording fix in phase 1 introduced a syntax error (an apostrophe in a single-quoted string) and its unit still reported pass; the lead's own recheck caught it and a fix unit repaired it before land.
- A backlog row cannot be `done` while its citing plan is `running` (land door: drift-done-item-plan-running), so the row closes in this closing land, not in phase 3.

## Named debt

- Live proof not run: `fgos session start planner --name p-7voq66pfrn`. The activated release predates phase 2 (`fgos internal claim-planner --row` answers claim-usage there), and the head permission table answers `ask` for a lead starting a planner, so the plan's Host steps table named an executor that cannot run the step. Acceptance criteria 1 to 6 are proven by tests and the full gate; the proof is handed to the supervisor for after the next release activation, on any proposed row with a Done when heading.

## Reviewer findings deferred

- Phase 2: move the per-artifact path template into PLANNER_INPUTS. Deferred to plan 261205-1429, which moves the table into workflowFor route rows.
