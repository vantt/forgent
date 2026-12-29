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

Supervisor, 2026-12-25: already fixed on main by c6619a355a (2026-12-17) for plans and discussions the store holds no claim on, with the test a_base_landed_on_trunk_after_the_last_render_is_not_reverse_loaded_but_a_hand_edit_of_it_is_still_refused in apps/fgos/tests/backlog_checkpoint.rs. The commit is an ancestor of main; the test was not re-run here. Discovery run unit-run-1798148700358-0e399ec3 judged the same: no code change, only the close remains. A held claim is still checked against the tip, by design per the code comment.
