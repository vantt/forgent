# Closing report: the documentation writer door (H2 build step 2)

The door is on main and in the active release, and every merge-provable core criterion has evidence. Two things stay open
by design: whether the door is worth keeping (criterion 23, a live proof due 2027-01-17) and the thresholds of two checks
(criterion 25, debt).

## What the close found

The code of phases 8 to 17 was on main since 2026-12-30. Checking the criteria before closing found two faults:

1. **The commit hook never marked its records.** `fgos doc check` records a change as `commit` only when the hook sets
   `FGOS_DOC_CHECK_MOMENT=commit`, as the door's spec says it does. It did not, so every real commit was recorded as `manual`
   and the two-week measurement, which counts only `commit`, would have read almost nothing. Fixed in `.githooks/pre-commit`,
   with the mark asserted in the hook's own e2e test, seen red first on the old hook. Records made before the fix cannot be
   told apart, so the two weeks start at this land and not at the release.
2. **The phase 6 report said the search missed 0 sections.** It had counted terms as mentions. The kept answers hold 297
   mention sections, 218 of them `missedBySearch`, in 10 of 10 calls; 7 of 33 terms were over the cap. The writers updated none
   of the missed ones. Both reports and the dated line of document identity section 12.1 are corrected.

## Evidence per criterion

| Criteria | Evidence |
|---|---|
| 1, 8, 9, 16, 18, 20, 24 | On `dbf5d74006`: `fgos-documentation` 91 tests passed; `apps/fgos` `knowledge`, `doc_locate`, `doc_check` and `doc_ticket` 21 passed |
| 2, 12 | `domains/coding/skills/fgos-coding-knowledge/SKILL.md` has no `rg` search, points to the shared fragment and states the slip. The regenerate check runs in the pre-land verify |
| 3, 22 | The compiled rule set holds `doc-writer-door`; the old name stays as an alias and as a replaced rule |
| 4 | `rg` finds neither phrase in the documentation specs; `fgos doc check` took over from the deleted `doc-health.mjs` |
| 5 | The reading map, the proposal (twice) and ledger row PF-I006 link to the build order |
| 6, 10, 13 | [The topics report](lead-261128-1008-h2-step2-topics-per-retrospective-item.md) and [the phase 6 report](phase-06-report.md), corrected: 10 claims, 10 grown, 0 handed off, 0 already carried, 0 decisions changed; 10 slips in, 0 corrected, sent back or missing |
| 7 | The full host run of 2027-01-02 18:14 on `e963a7997a`: 7,086 passed, 1 skipped, 0 failed |
| 11 | `fgos-session-host` 184 tests passed; `fgos-run-supervisor` passed but for 7 tests that need a path the lead's sandbox holds read-only, and those 7 passed in the full host run above |
| 14 | `workflow_verbs`: the case opened with a request accepts `compound-learn` |
| 15 | Live on the active release, in a linked worktree: the confined lead, a read-only worker and five writing workers each got `state: ready` with candidates; the lead's worktree stayed unchanged. Main's index keeping its bytes is proved by the `fgos-semantic-search` tests (42 passed), not measured live |
| 17 | Live, main's hook and the active release: a commit that adds a section with no ticket was refused and made no commit. With a ticket `fgos doc check` lets the same section through; that half was not committed, and the e2e test commits it |
| 19, 21 | `fgos-config` 166 tests passed |
| 23 | Live proof, not due: `p-mqy2dnw5br`, owner secretary, due 2027-01-17 |
| 25 | Debt: `p-7jcyp2jk4c` |

In the lead's sandbox 38 tests failed (25 `workflow_verbs`, 6 of the execution engine, 7 of the run supervisor). The failures
I read come from the sandbox: an agent may not answer as the owner, a path is read-only, and a dead process looks alive. All 38 passed
in the full host run above.

## Named debt

- `p-7jcyp2jk4c`: `search-again` and `near-copy` stay at `record` (criterion 25). It needs `p-qe625r5p53` first.

## Follow-ups and what is doubtful

- `p-mqy2dnw5br` decides whether the door stays. It reads `commit` records per machine.
- The 10 claims grew 4 distinct pages, all outside the knowledge registry, so none could be attested. Since 2026-12-30 locate
  marks which pages are registered and the skill asks for no slip where there is none.
- The scan cost the writers 216 judgements on missed sections and changed no decision in this sample. Ten calls are too few to
  drop it; common words cause most of it.
- On a loaded disk one `fgos doc locate` took about four minutes instead of 6 seconds.
- `p-5rgvznemwf`: a lead cannot answer a worker that says the brief is wrong. It cost this close one worktree and one case.

## Review

The hook fix was written by one model and reviewed by another with no finding. The corrected reports, the two documentation
lines and this report were checked against the kept files by a reader that did not write them: no wrong claim, two wording
notes, both taken.

## Cleanup left to others

Worktrees `p14b`, `p14c` and `p14d` and their cases. `p14b` holds an uncommitted copy of the hook fix and nothing else.
