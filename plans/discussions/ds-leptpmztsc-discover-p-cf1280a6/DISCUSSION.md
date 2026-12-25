---
id: ds-leptpmztsc
title: "Discovery: A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (c"
status: open
source:
  - p-cf1280a6
created: 2026-12-24
case: wf-run-1798124120107-a97491cc
---

# Discovery: A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (c

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A later plan records codex blocking on `WARNING: TERM is set to "dumb". Continue anyway? [y/N]:` in confined panes, and current code gives a terminal agent the pane's own TERM. That is a likely explanation of the 2026-10-09 stop, not a proven one, and no missing-hooks cause was found. The item's Done-when still asks for the dialog text from a real recurrence.

**Open: the missing point**

> Whether the 2026-10-09 stop was the TERM=dumb warning. Either capture the dialog text from a real recurrence, or have the owner decide to close the row as covered by the pane TERM handling, which does not meet the current Done-when. Also, the row tells the reader to open the failure record's `screen` field, and no such field or 40-line tail was found in the current code.

**Evidence**

> plans/backlog/p-cf1280a6-a-codex-council-seat-in-a-worktree-without.md:14 - seen once on 2026-10-09, not reproduced, cause unknown; open on recurrence and read the `screen` field
> plans/261014-1710-herdr-inline-prompt-delivery/plan.md:18 - launcher exported TERM=dumb into confined panes, causing codex to block on `TERM is set to "dumb". Continue anyway? [y/N]:`
> plans/261014-1710-herdr-inline-prompt-delivery/plan.md:57 - plan status done; criterion 'confined launches preserve the pane's own TERM' is checked
> packages/run-supervisor/rust/src/gate/unix.rs:667-676 - a terminal launch appends the pane's own TERM, COLORTERM and HERDR_* after the configured env
> packages/execution/engine/src/transport_round/round.rs:45-64 - the controller's TERM and HERDR_* are removed from the agent env
> packages/agent-protocol/contracts/fixtures/terminal/codex/hooks-review.txt:1-7 - the recorded codex hooks dialog is a numbered menu and has no `Continue anyway? [y/N]`
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:271-273 - the 40-line capture was `screenTail` in src/runner/dispatch/herdr-round.mjs, commit 0eb9dfe64; that path no longer exists and a search of packages found no `screenTail`
> packages/execution/engine/src/steps/settle_attempt.rs:241-246 - the stop message keeps the last 6 non-empty screen lines
> packages/execution/engine/src/steps/settle_attempt.rs:727-740 - the visible screen stands in for stdout when the stdout capture is empty
> packages/execution/engine/src/transport_round/round.rs:9 - a failed attempt keeps its pane

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (c
> 
> 
> # Why
> 
> A codex council seat in a worktree without project hooks stopped at `Continue anyway? [y/N]` once (council-lite, 2026-10-09); not reproduced, cause unknown. A failed round that closes its pane now keeps the last 40 screen lines in its failure record, so the next occurrence has evidence. Open it when it recurs: read the `screen` field of the failure record, find what asked, then decide the fix.
> 
> # Done when
> 
> The dialog's full text is captured from a real recurrence and the seat no longer stops on it, proven by one named run
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Whether the 2026-10-09 stop was the TERM=dumb warning. Either capture the dialog text from a real recurrence, or have the owner decide to close the row as covered by the pane TERM handling, which does not meet the current Done-when. Also, the row tells the reader to open the failure record's `screen` field, and no such field or 40-line tail was found in the current code.

Source: p-cf1280a6
