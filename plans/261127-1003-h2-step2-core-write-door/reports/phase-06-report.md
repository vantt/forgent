# Phase 6 report: topics per retrospective

Written 2026-12-30. Corrected 2027-01-02 by the lead, from the same kept files: the mention and `missedBySearch` counts of sections 2, 3 and 5 (the first version counted terms as mentions and said 0 missed), the slip counts of section 2, and the meaning of `manual` in section 7.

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
- Locate `partial` flag: false in all 10 answers kept as `locate-answer.json`. They hold 33 terms and 297 mention sections (29.7 per answer), 218 of them `missedBySearch`, in 10 of 10 answers.
- What the writers did with them: the slips handle every distinct section (282). Of the 216 missed ones, 115 were marked `too-common`, 101 `unaffected` and 0 `updated`; the 7 sections marked `updated` were all in documents the search had already returned. So reading a missed mention changed no decision in this sample.
- Decisions the lead had to change: 0. Slips handed in: 10 of 10 claims; missing: 0; corrected: 0; sent back: 0; no field was lacking. One runner commit failed (r2), see section 6.

## 3. Where search lost to the scan

- Share of calls with a `missedBySearch` mention: 10 of 10. Mention sections per call: 29.7 on average (14 to 42), 21.8 of them missed by the search.
- Terms over the 20-section cap: 7 of 33, in 6 calls: `prefer` (247 sections), `--resume` (24), `admit` (170), `cargo` (135), `incomplete` (108) and `---` (1847, twice). They cause most of the volume.
- `missedBySearch` sections the writer then grew or marked `updated`: 0.
- The page that was grown was among the ten candidates for 9 of 10 claims (first for 4). For the second claim of 261229-1405 neither the search nor the scan returned it.
- Reading: the scan is complete but noisy. In these ten calls it cost the writers 216 judgements and changed nothing. Ten calls are too few to drop it; the G2 calls of 2026-11-28 had one real rescue in six misses.

## 5. G1 residue

0 of 10: every draft carried at least two backticked names, so no claim of this sample was a G1 case. The sample says nothing about G1.

## 6. Lessons

`fgos friction rank` shows `knowledge-record-incomplete`; one record was written by the lead for this phase. The causes seen, by how often:

1. A writer cannot tell from `fgos doc locate` which candidate is a registered unit. 10 of 10 slips named a page `attest` refuses (field `docPath`). Practice proposed: the locate answer, or the brief, names whether a candidate is a registered unit; or the skill says to grow an unregistered page and report the section, with no slip.
2. The pre-commit hook refused a commit for a check set to record (`search-again`), so the runner's commit of the r2 worker failed (`commit-failed:git-error`) although the worker passed. Fixed by `p-ugay7ocubn` (hook change landed `9a17100e7f`).
3. The default executor account (gemini) failed with `infra-exec-failed` on the first seat; the run was repeated with `--provider claude`.
4. One writer (r3) opened a new `## Evidence` section in an existing page; it passed because a merge skips the commit check.

Recording by the runner (deferred in D11): the slips needed no correction, but none could be attested, so recording by hand would have recorded nothing. Not enough evidence either way; no row for it. A row for lesson 1 is opened with this report.

## 7. Documents changed together with code

Read by hand on 2026-12-30 from the raw Observe records of this machine (`fgos metrics query --kind fgos.doc.write-check` counts 55; the 46 quoted earlier today was an earlier count). They cover about 21 hours, from 2026-12-29 11:17Z to 2026-12-30 08:13Z; the hook that makes `commit` records was wired at 2026-12-29 11:37Z (aeeb30a044).

| Count | Result |
|---|---|
| Moment | 52 `manual`, 3 `commit` (2 let through, 1 refused on `links`) |
| Kind of change | 48 grown, 5 new section, 2 new file |
| Ticket | 5 with, 50 without |
| Committer | 55 agent, 0 person |
| Outcome | 34 let through, 21 refused; every refusal came from `links` or `target-matches`, none from a search check |
| Ticket place differs from the place meant | 1 of 5 ticketed records (a manual run); 0 of 3 `commit` records, none of which had a ticket |
| `search-again` | 2 settled by a ticket, 7 would-be returns, 13 passed, 12 not judged (out of time or index not ready) |
| `near-copy` | 0 would-be returns, 16 passed, 18 not judged |

The records repeat: 17 are one change set of 12-29 checked twice, and one 67-word change appears 7 times. The 7 would-be returns of `search-again` are 3 distinct changes, plus 2 more changes settled by a ticket. The records hold no text, so each was tied to a commit by time and exact added-word count.

Would-be returns read by hand (judgments from the added text, not from the places the check returned, which the record does not keep):

- WRONG: commit c51056d53d (this phase's own retrospective evidence lines, 67 words, into `docs/how-to/use-fast-test-feedback-commands.md`). The page already explains failing names and `fgos doc locate` ranked it first; a ticket settled it with no change of place.
- WRONG, with doubt: a 67-word and a 124-word change of commit c688c49800 in `docs/platform/documentation/operations/how-a-document-is-written.md`; both are door steps in the document that describes those steps. Which hunk each record is could not be told apart.
- Settled by a ticket, read as WRONG: the 164-word new section 5.5 of the install guide, which sits in the guide for projects other than fgOS.

So 0 RIGHT and 3 WRONG of 3 distinct would-be returns. This is not a measurement of the checks: every record comes from one session, most are manual re-runs, 12 `search-again` and 18 `near-copy` outcomes were not judged, and no `commit` record carries a ticket. `near-copy` has never fired. The data supports keeping both checks at `record`.

Criterion 23 (two weeks, at least 1 use in 5 changes the place) is not measurable yet; its follow-up row is requested from the secretary, due 2027-01-13. Criterion 25 (thresholds for `return`) has no data and is named as debt.

Correction of 2027-01-02: `manual` above does not mean run by hand. The pre-commit hook never set `FGOS_DOC_CHECK_MOMENT=commit`, so the check of a real commit was recorded as `manual`, and the 3 `commit` records came from calls that set the variable themselves. The two kinds cannot be told apart in records made before the fix, so the reading of criterion 23 starts at the land of the fix.

Two findings from this reading, not yet rows: the record keeps no returned paths, so a would-be return cannot be marked without rebuilding the search; and the measurement should drop manual and duplicate records.

Another finding was fixed on the way: the pre-commit hook refused for a check set to `record` (`p-ugay7ocubn`, landed 9a17100e7f).

## 8. Worker trials of `locate`

Run 2026-12-30 with the provider pinned to claude, because the gemini account failed with `infra-exec-failed` on the first seat and doctor shows a quarantine on it.

- Writing worker (the five retrospectives): `fgos doc locate` ran from its sandbox in all five, 10 answers kept, `partial` false.
- Read-only worker (`--capability scoped-subtask`, unit run unit-run-1798619213734-5f3ae5d4): `fgos doc locate --json --intend none --draft <text>` exited 0 with state `ready`, `partial` false and 10 candidates; its first candidate was docs/platform/convention/spec.md, which is not the page a person would expect for that draft. The trial shows the verb is reachable from a read-only sandbox; it does not judge the ranking.
- Not tried: the default executor (gemini) for either worker.
