# Phase 6 report: topics per retrospective

Written 2026-12-30. Sections 2, 3 and 5 are filled when the five retrospectives finish.

## Sample (fixed before any retrospective)

The five plans that became `done` most recently, leaving out `lane: fast` plans and this plan. "Most recently done" is read from the plan directory's date, newest first, because the done instant is not in the plan file; this is the proxy and it is named here so nobody swaps a plan for one with more to say.

1. plans/261229-1515-verify-in-minutes-and-two-verify-seats
2. plans/261229-1405-verify-ignores-echoed-tap-lines
3. plans/261229-1159-each-worktree-builds-in-its-own-cargo-directory
4. plans/261229-1157-resume-keeps-seat-across-drivers
5. plans/261229-0955-store-leftover-chores

Deviation: the plan branch `h2-step2-core-write-door/plan` was deleted after its land, so each retrospective worktree is based on `origin/main`, not on the plan branch.

## 2. After count

Measured on 2026-12-30 over the five plans above. The baseline (0.53 new topics per item) counts work items; this counts plans, and 0 new topics is true by rule, so the topic total is the only comparison.

| Plan | Claims | Decision | Unit grown |
|---|---|---|---|
| 261229-1515-verify-in-minutes-and-two-verify-seats | 3 | grow | docs/how-to/use-fast-test-feedback-commands.md |
| 261229-1405-verify-ignores-echoed-tap-lines | 2 | grow | docs/how-to/use-fast-test-feedback-commands.md |
| 261229-1159-each-worktree-builds-in-its-own-cargo-directory | 2 | grow | docs/how-to/use-fast-test-feedback-commands.md |
| 261229-1157-resume-keeps-seat-across-drivers | 2 | grow | docs/platform/seat-binding/spec.md, docs/platform/workflow/spec.md |
| 261229-0955-store-leftover-chores | 1 | grow | docs/platform/supervision/spec.md |

- Claims stated: 10. All 10 were decided `grow`; handoffs 0; carrier outside the registry decisions 0 recorded as such by the writers.
- Topics or slots opened: 0. `fgos knowledge status --json` topic total: 479 before and after.
- Attest: 0 of 10 accepted. Every unit the writers grew is a documentation page that is not in the knowledge registry (`docRegistry.enforce` is true), so `fgos knowledge attest` refused each with "not registered in knowledge registry". Following the skill, these claims are carried outside the registry and were not registered. The evidence lines are on main in the five pages; the registry holds no record of them.
- Locate `partial` flag: false in all 10 answers kept as `locate-answer.json`. Mentions listed: 33 over 10 answers (3.3 per answer). `missedBySearch` mentions: 0.
- Whether reading a mention changed a decision: not measured. The slips record `handling` per mention but not a change of decision.
- Decisions the lead had to change: 0. Slips corrected: 0; sent back: 0. One runner commit failed (r2), see section 6.

## 3. Where search lost to the scan

- Share of calls with a `missedBySearch` mention: 0 of 10. Average mentions per call: 3.3.
- Terms over the 20-section cap: not recorded in the answers kept; not counted.
- G1 residue: no draft with no backticked name and no `--exact` term was found wrong; the count is 0, from five plans, and says nothing about a rate.

## 5. G1 residue

0 of 10 (see section 3). Five plans are too few for a rate.

## 6. Lessons

`fgos friction rank` shows `knowledge-record-incomplete`; one record was written by the lead for this phase. The causes seen, by how often:

1. A writer cannot tell from `fgos doc locate` which candidate is a registered unit. 10 of 10 slips named a page `attest` refuses (field `docPath`). Practice proposed: the locate answer, or the brief, names whether a candidate is a registered unit; or the skill says to grow an unregistered page and report the section, with no slip.
2. The pre-commit hook refused a commit for a check set to record (`search-again`), so the runner's commit of the r2 worker failed (`commit-failed:git-error`) although the worker passed. Fixed by `p-ugay7ocubn` (hook change landed `9a17100e7f`).
3. The default executor account (gemini) failed with `infra-exec-failed` on the first seat; the run was repeated with `--provider claude`.
4. One writer (r3) opened a new `## Evidence` section in an existing page; it passed because a merge skips the commit check.

Recording by the runner (deferred in D11): the slips needed no correction, but none could be attested, so recording by hand would have recorded nothing. Not enough evidence either way; no row for it. A row for lesson 1 is opened with this report.

## 7. Documents changed together with code

`fgos metrics query --kind fgos.doc.write-check` on this machine: 46 records. The reading by kind, the ticket share, the places that differ and the would-be returns of `search-again` and `near-copy` are not read by hand here; criterion 23 (the secretary's follow-up) carries them. Criterion 25 is not met yet and is named as debt.

One finding came from this reading: `search-again` and `near-copy` are set to record, and the hook refused for them anyway (lesson 2).
