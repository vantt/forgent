---
id: p-tvwb4f62p3
title: fgos docs-index (src/report/enduser-index-generate.mjs's enumerateDocEntries) still enumerates…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos docs-index (src/report/enduser-index-generate.mjs's enumerateDocEntries) still enumerates end-user docs by scanning fixed Diataxis quadrant directories (docs/tutorials/, docs/how-to/, docs/reference/, docs/explanation/, plus the docs/decisions/ alias) instead of reading the knowledge registry's own live docs (view.docs). tsk-28x-7 ("doc-sources va docs-index doc qua resolver") is marked delivered, but only wired buildEnduserIndex's alias-matching half (resolveDocPath) -- the enumeration half that decides WHICH docs exist was never changed, and never actually depended on the registry at all. Confirmed live during tsk-5mh's real migration apply: after all 332 docs moved to docs/knowledge/<purposeSlug>/<role>.md (none of the old quadrant dirs have any files left), running fgos docs-index returns count:0 and overwrote docs/enduser-docs-index.json down to an empty array (caught before commit, reverted, no data lost). Fix must preserve the existing unreachable-store fallback design (tsk-f31: an absent .fgos/events.jsonl, e.g. a linked worktree per ADR0020, must still fall back to a working enumeration and preserve prior sourceCaptureId values rather than nulling them) -- several existing tests in test/report/enduser-index.test.mjs deliberately create docs/how-to/*.md fixtures with NO registry at all to exercise this fallback, so a naive always-enumerate-from-view.docs rewrite would break that design, not just add a feature. tsk-5mh depends on this item.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-43q
old status: blocked
kind: bug
deps: none
refs: none
