# Phase 5: Every plan is readable by the supervisor

Row: p-u4gmg3dqfx. Criteria 9 and 10. Wave 1, no dependency. Capability: `code:implement` (data repair, no source).

## Decision: repair the data, keep the reader strict

Two ways to make the list empty: teach `fgos supervisor plans` the old values, or repair the old plans. One path only
(L10). The reader already holds one vocabulary: commit `186371db02` ("hold every plan status to the plan-v1
vocabulary") migrated the odd statuses in the plan files and left the reader strict, and that took the unreadable
list from 89 to 10 (`fgos supervisor plans`, 2026-12-09). A tolerant reader would be a second vocabulary beside the
contract (`core/skills/_shared/plan-contract.md` section 2 names the one mapping). This phase continues that
decision: repair the files. The reader (`packages/supervision/rust/src/portfolio.rs`) is not edited.

## Inputs

- `fgos supervisor plans` (the list of unreadable plans with the reader's refusal code) and
  `node scripts/plan-contract-check.mjs --all` (the contract errors). Re-run both first: other plans may have landed
  since this was written.
- `core/skills/_shared/plan-contract.md` section 2 (front matter keys, the legacy status mapping).
- Each plan's own text and `git log -- plans/<dir>/plan.md` for the real status and priority.

## Footprint

Only the front matter (or, for one plan, a phase status cell) of:
`plans/260925-documentation-authority-unification/plan.md`, `plans/261008-1017-approve-on-every-answer-door/plan.md`,
`plans/261008-1353-decision-question-template-and-cleanup/plan.md`,
`plans/261014-1033-dispatch-operator-improvements/plan.md`, `plans/261014-1045-dispatch-write-boundary/plan.md`,
`plans/261014-1051-dispatch-usage-limit/plan.md`, `plans/261015-2102-identity-resolver-rust-crate/plan.md`,
`plans/261018-0914-git-component-fgos-git/plan.md`, `plans/261018-2240-cook-path-cleanup-and-run-fixes/plan.md`,
`plans/261123-0815-head-status-line-ak-land/plan.md`, `plans/261028-2324-pattern-catalog-config-fixes/plan.md`, `plans/261029-0150-pattern-catalog-config-fixes-2/plan.md`, `plans/261029-1025-pattern-catalog-config-fixes-3/plan.md`, `plans/261029-1250-pattern-catalog-config-fixes-4/plan.md`, `plans/261029-1650-pattern-catalog-config-fixes-5/plan.md`, `plans/261030-0323-mailbox-v9-wake-on-mail/plan.md`, `plans/261101-2138-cook-front-door-propose/plan.md`, `plans/261104-1325-retire-documentation-cutover-lease/plan.md`, `plans/261106-1216-doctor-readiness-only/plan.md`, `plans/261113-0124-docos-retrospective-claim-units/plan.md`, `plans/261114-2051-rust-verb-migration-program/plan.md`, `plans/261122-1238-docos-decision-role-fields/plan.md`, `changelog.d/261209-0854-heads-records-doctor-plans.md`.
The program board `plans/261017-1313-fgos-platform-program-board/plan.md` is not edited (see Steps 4): other lanes
write it often and AGENTS.md routes lane updates through it. If the fresh list names a plan not above, widen the plan
with `fgos supervisor widen` for it; do not edit it first.

## Steps

1. Re-read both lists, from the activated release and from the source reader. Group the findings by refusal code. On 2026-12-09 they were:
   - `plan-priority-unknown` (empty priority): `261008-1017-approve-on-every-answer-door`,
     `261014-1033-dispatch-operator-improvements`, `261014-1045-dispatch-write-boundary`,
     `261014-1051-dispatch-usage-limit`, `261015-2102-identity-resolver-rust-crate`. Add `priority: P0..P3` taken from
     the plan's own text or the program board row; where neither says, use `P2` and list the plan in the report as
     "priority assumed". These plans are `done`, so the value only has to be a legal one.
   - `plan-frontmatter-missing` (the YAML does not parse): `260925-documentation-authority-unification` (line 6) and
     `261008-1353-decision-question-template-and-cleanup` (line 5, a long `budget:` value). Quote the offending
     scalar; keep every other key and value byte for byte.
   - `plan-frontmatter-entry-invalid`: `261018-2240-cook-path-cleanup-and-run-fixes`, `source:` is a string; make it
     a one-item list holding the same path.
   - `phase-table-missing` on a `running` plan: `261018-0914-git-component-fgos-git` and the program board. The
     reader reads a `ready` or `running` plan strictly and any other plan without a table. For the git component plan
     decide the real status from evidence (its own phases, `git log --oneline -- packages/git/rust` and its closing
     notes): `done` if delivered (then the reader accepts it), `withdrawn` if abandoned, and if neither can be
     proven, leave it and name it in the closing report. The status value is the only change.
   - Re-read at 14:40 on 2026-12-09, the activated release's `fgos resource-check --portfolio` (same `read_plan`)
     listed 12 other plans and read the ten above: `plan-priority-unknown` on `261028-2324`, `261029-0150`,
     `261029-1025`, `261029-1250`, `261029-1650` (the five pattern-catalog fix rounds), `261030-0323`, `261101-2138`,
     `261104-1325`, `261113-0124`, `261122-1238` (all `done` or `withdrawn`), and `phase-table-missing` on the
     `running` plans `261106-1216-doctor-readiness-only` and `261114-2051-rust-verb-migration-program`. The source
     vocabulary (`packages/supervision/contracts/plan-vocabulary.v1.json`) refuses an empty priority on every status,
     so the activated release and the source disagree. Judge with the source reader (`npm run fgos:dev --
     resource-check --portfolio`) and repair the union of both lists the same way: a priority from the plan's own
     text, else `P2` listed as "priority assumed"; for the two `running` plans, the same evidence rule as the git
     component plan (status value only, `done` or `withdrawn` when proven, else named in the closing report).
   - Contract error in `--all`: `261123-0815-head-status-line-ak-land` has a phase 1 status cell
     `done: review clean, 15/15 hook tests green, landed on main as c447154e1 (...)`; set the cell to `done` and keep
     the sentence as plain text after the table row if the file has no other place for it (cell text only moves,
     nothing is deleted).
2. Do not touch bodies. Do not add `contract: plan-v1` to an old plan (that would put it under the full contract and
   fail it). Only the keys above change.
3. Re-run `fgos supervisor plans` and `node scripts/plan-contract-check.mjs --all`; record before and after counts in
   the phase result. Pass: no plan is unreadable for priority, front matter or `source`; the head-status-line plan no
   longer errors.
4. Name what remains in the closing report (phase 6) with a proposed disposition, not an edit: the program board
   (`running`, no phase table; it is a standing board, not a plan: propose moving its status vocabulary question to the
   owner or adding a one-row phase table in its own lane), `261118-1117-external-ui-integration-multica` (an idea-only
   draft missing outcome, acceptance, non-goals, phases, owner-question and risk sections) and
   `261124-1026-harden-next-round` (a draft whose authority map names rows `work-driver` and
   `host-invocation-routing` that are not in the model). These are body gaps; finishing or withdrawing them is the
   owner's call (non-goal). The row p-u4gmg3dqfx stays open for them (`keepOpen`).
5. Changelog fragment `changelog.d/261209-0854-heads-records-doctor-plans.md`: one `- Fixed:` bullet: old plans whose
   front matter the reader refused are repaired, so `fgos supervisor plans` lists them.

## Owning proof (design principle 8)

The proof is the two commands in Verify: they read real files, and a unit test of "the repo's plans parse" would only
restate them. The reader's refusal codes already have their owning tests in `packages/supervision/rust/tests/portfolio.rs`
and `plan-contract-check.mjs` in `test/scripts/plan-contract-check.test.mjs`; neither changes. No new test.

## Verify

`fgos supervisor plans | rg ' unreadable: '` lists only plans named in the closing report;
`node scripts/plan-contract-check.mjs --all` reports no error for any plan edited here. Pass: before and after counts
recorded.

## Rollback

`git revert` the phase commit; each edit is front matter only.
