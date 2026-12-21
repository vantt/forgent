---
id: p-vu3bl6xbfu
title: Checkpoint treats a tip-landed plan base field as an unclaimed hand edit
status: proposed
priority: P2
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-aiwa@fg-server
---

# Why

On 2026-12-17 fgos backlog checkpoint skipped three plan.md files (land-reverse-load-refused, base: claim-not-held). Planners had rewritten the frontmatter base: field in ordinary landed commits. When the machine's render ledger holds an older render, backlog_checkpoint.rs takes the ledger path where tip_fields is None, so the filter that skips a claim field (base, lead, host, planner) shared with the tip never runs. Every re-plan that lands a new base blocks the plan's render on any machine with a ledger entry.

# Done when

A claim field whose landed tip value equals the file's value is not reverse-loaded on the ledger path either; one test in the checkpoint's owning proof covers a ledger entry older than a tip-landed base.

# Notes

Worked around by dropping the three stale entries from .fgos/cache/work-render.json (backup kept). Friction recorded under land-reverse-load-refused.
