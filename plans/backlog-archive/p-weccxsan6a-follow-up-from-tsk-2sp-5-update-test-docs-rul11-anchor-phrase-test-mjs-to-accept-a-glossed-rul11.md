---
id: p-weccxsan6a
title: "Follow-up from tsk-2sp-5: update test/docs/rul11-anchor-phrase.test.mjs to accept a glossed RUL11…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Follow-up from tsk-2sp-5: update test/docs/rul11-anchor-phrase.test.mjs to accept a glossed RUL11 line in docs/specs/platform-foundations.md (bare "- **RUL11.** ... (per D-ADR0036)." currently asserted word-for-word by the anchor-phrase test, which blocks citation-format.md's gloss rule from applying to it). Scope: update the test's expected assertion to tolerate a same-line gloss after the bare ADR-ADR0036 citation, then apply the actual citation-format gloss fix to the RUL11 line in platform-foundations.md so check-decision-citation-drift.mjs reports 0 findings there (currently 2, both on this line). Decided by user 2026-08-19: option (b) from tsk-2sp-5's parked ask (docs/history/tsk-2sp-citation-drift-remaining-backlog/), over accepting a permanent baseline exception.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3uw4
old status: blocked
kind: bug
deps: none
refs: none
