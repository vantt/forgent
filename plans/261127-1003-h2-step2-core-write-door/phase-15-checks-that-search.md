---
phase: 15
title: "The checks that search, project checks and the records"
status: draft
dependencies: [16]
---

# Phase 15: the checks that search, project checks and the records

WD-D4, WD-D6; decision D17.

## Inputs

- Phase 16's change detection, phase 13's ticket; the ladder and section of phase 12.
- `reports/planner-261227-1650-door-trials.md` section 3: the query, the times and the 18 misses in 60.

## Footprint

The row of phase 15 in `plan.md`.

## Steps

1. **`search-again` and `near-copy`**, the second group of the moment `commit`, both at `record` by default:
   - `search-again` asks with the 12 most distinctive words of the added text, never the whole text: 0.15 s against 26 s.
   - `near-copy` is the share of 8-word runs found in one other document, 0.5 or more, generated files left out.
   - Both share what is left of the 12 s of phase 11 step 6. Running out, a partial index or a failed search is recorded and never refuses.
   - What was returned is settled by saving a ticket for the place, or by moving the text.
2. **Open the index as phase 9 does**, once per call, and only when a change needs a search. Outside a cage this also asks the active release to
   refresh main's index (phase 9 step 3).
3. **Project checks** get the ticket and the changed places as files named in the environment and answer one finding per line as JSON (file, line,
   reason). They run in the main checkout, so the script is main's copy and never the one on the branch; the changed text is data in those files
   (D21). They run before the searches. A crash, an
   unreadable answer or using up its own `timeoutSeconds` follows the check's `onFail`; a check cut off by the shared 12 s is only recorded, so a
   loaded machine never refuses honest work. A check must not write in its working directory; the example of phase 14 says so. Test: a branch that changes the script changes nothing.
4. **Records.** One `fgos.doc.write-check` record per judged change: change kind, ticket or not, each check's outcome and time, whether the ticket's
   target differs from the place meant before the search, the moment (`commit` from the hook, `manual` otherwise) and never the text. Only `commit`
   records are counted, since agents also run the check by hand. The record carries a `changeId` (path, heading and a digest of the added text),
   and a change counts once, by its last record: git runs a refused hook twice, and the repaired commit comes after.

## Verify

```bash
cargo test -p fgos-documentation
cargo test -p fgos --test all doc_check
fgos coding authority check --diff h2-step2-core-write-door/plan
fgos coding test run --base h2-step2-core-write-door/plan
```

Every check has one case that passes and one that does not; a search that runs out of time records and does not refuse; a project check that
crashes follows its `onFail`; a slow search goes through the real hook without a refusal. Measure the whole command on this repository for a commit that changes ten documents and put the time in the report.

## Rollback

Revert the commit; the first group stays.
