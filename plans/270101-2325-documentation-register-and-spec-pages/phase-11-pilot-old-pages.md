# Phase 11: Pilot: old installation pages sorted

Capability: `docs:write`. Decisions: KD-D17, D18, D28. Criterion 8.

## Inputs

- The candidates in `docs/knowledge/` and `docs/explanation/` about installing, packaging, doctor, uninstall and the plugin: about 25. List them with
  `rg -l -i "fgos[ -]?(setup|doctor|install|uninstall)|fgctl|plugin"` (142 pages), then keep those whose title is about installing (26 by the reader's count); leave out terminals, dashboards and worktrees.
- `docs/platform/packaging-distribution/spec.md` and its `decisions/`; the code for anything a page claims is true now.

## Files

The footprint of row 11.

## Steps

1. Write the list of pages to `reports/where-old-pages-went.jsonl` first, one row each.
2. Read each page whole. Each idea goes to one of four places: true now and missing from the Spec, checked against the code, into the Spec; a reason still worth keeping, into `decisions/`; a page a real
   reader needs, kept as a View with its keys; repeated, wrong or worthless, dropped. Complete the row with the fate of each idea.
3. Correct what links to a page (also how-to pages and the recall gold sets, where a case moves to the place the idea went, or leaves with a note), then delete it with its row in the ticket. No page is deleted before its row is complete.
4. Do not split `packaging-distribution/spec.md`; that is the second plan's.
5. Regenerate `docs/enduser-docs-index.json` with `fgos docs-index` and name in the report the `doc-current-path-missing` failures that `fgos knowledge status` now gives: expected, and owned by the second plan.
6. Write down the time per page and the count per place, for the pilot report.

## Verification

`fgos doc check` is clean on the changed files; each deleted path has a complete row; `fgos coding test run --base <branch point>`.

## Rollback

Revert the phase commit: the pages return.
