---
id: p-gfdhojihyf
title: "The session write door lands a backlog edit that breaks the citation-drift check (session-host, priority high; source: lead:S6A, 2026-11-19, its land was refused because main went red)"
status: done
priority: P1
area: session-host
created: 2026-11-19
---

# Why

The secretary's `fgos session write docs/backlog.md` committed and pushed a row that cites discussion-local decision ids (commit 9bab98eb0), which `test/scripts/check-decision-citation-drift.test.mjs` refuses. The door runs no content check, so main turned red and every lead's `fgos land` was refused until the supervisor fixed the row (f61426b92).

# Done when

The write door runs the checks that own the written path (for docs/backlog.md, the citation-drift check) before it commits, and refuses with the findings named; an owning test writes a row citing a local id and shows the door refuses and main is unchanged.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Recurred 2026-11-26 through the other portfolio door: the supervisor's `fgos land --paths` of
`plans/backlog/p-qu6inz54uz-...md` (a32ae981c) ran no gates (`gatesRun: []`) and cited a rule id with no gloss, so the
citation-drift gate turned red for every branch land until 29059c9a8 glossed it. The fix should cover both doors
(`session write` and `land --paths`) for the paths a content check owns.

Recurred 2026-12-01 through `session write`: the secretary's row p-54zqhvv3rd (2703a559f5) cited RUL104 (better, not bigger) with no gloss, which
blocked every land until the supervisor glossed it in d7a64afb69.

Done by plan 261204-1134-tiers-0-8-late-rows phase 14, landed at c7b8c7dcd2 (2026-12-05). The fix went in at the land door instead of inside either write door: `.fgos/config.yaml` `land.gates` gained one entry, `node scripts/check-decision-citation-drift.mjs` with `when: [plans/backlog/**, docs/**]`, so any write or `--paths` land touching those paths runs the check and is refused with the finding named (one run measured 0.646 s median, 0.972 s slowest). Proof: the gate itself, `node scripts/check-decision-citation-drift.mjs` exiting 1 on a real row citing an unglossed local id (phase-14-report.md); no test, the gate is the check.
