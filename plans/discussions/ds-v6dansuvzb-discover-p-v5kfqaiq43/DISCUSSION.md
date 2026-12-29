---
id: ds-v6dansuvzb
title: "Discovery: Some shipped text still says a land carries pending portfolio files, but only fgos backlog checkpoint does"
status: settled
source:
  - p-v5kfqaiq43
created: 2026-12-24
case: wf-run-1798147347028-cd2a1e4a
---

# Discovery: Some shipped text still says a land carries pending portfolio files, but only fgos backlog checkpoint does

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> All three named places still say a land carries pending portfolio files. The backlog door and the work-state spec say fgos backlog checkpoint does. Only the line numbers in the item have moved for two of them.

## 4. Quyết định đã chốt

**D1**

> Name fgos backlog checkpoint in the backlog add next hint, in core/skills/_shared/plan-contract.md and in the PendingFile doc comment.

**D2**

> Regenerate the skill copies with npm run build:skills and never hand-edit them.

**D3**

> Add one changelog.d entry, because the next hint is shown to every caller.

## Hand-off

**Outcome (the item as written)**

> Some shipped text still says a land carries pending portfolio files, but only fgos backlog checkpoint does
> 
> 
> # Why
> 
> Since plan 261215-1220-land-trunk-transaction-only, fgos land renders nothing and fgos backlog checkpoint renders and lands pending rows. Three places on main abc3676cae still tell the old story: the next hint of backlog add in packages/host-runtime/contracts/command-manifest.json:3263 (shown to every caller), core/skills/_shared/plan-contract.md:70 and the comment at packages/supervision/rust/src/pending.rs:218. A caller who follows the hint waits for a land that never writes the row.
> 
> # Done when
> 
> The three places name fgos backlog checkpoint, the rendered copies of the skill are regenerated, and a search for 'next portfolio land' and 'next land that touches' in apps, packages, core, domains and docs/platform finds no current-fact use.
> 
> # Notes
> 
> Found by the review of plan 261216-1503-rows-duplicate-threshold-measured-with-advice; outside that plan's footprint.

**Verify command**

> ! git grep -nE 'next portfolio land|next land that touches' -- apps packages core domains docs/platform plugins .agents && node --test test/skills/fgos-mirror.test.mjs

**Evidence**

> packages/host-runtime/contracts/command-manifest.json:3511 - next hint says a row's pending file is carried by the next portfolio land (item cites line 3263)
> core/skills/_shared/plan-contract.md:64 - frontmatter is written into the commit of the next land that touches the portfolio
> packages/supervision/rust/src/pending.rs:259 - PendingFile comment says it waits for the next land that touches the portfolio (item cites line 218)
> apps/fgos/src/wiring/backlog_door.rs:4 - a write renders nothing; files reach the trunk with the next fgos backlog checkpoint
> docs/platform/work-state/spec.md:60 - pending row files and pending footprint widens reach the trunk with fgos backlog checkpoint
> .agents/skills/_shared/plan-contract.md:65 - generated copy carries the old sentence
> plugins/fgOS/skills/_shared/plan-contract.md:65 - generated copy carries the old sentence
> docs/platform/packaging-distribution/spec.md:687 - npm run build:skills regenerates the copies; test/skills/fgos-mirror.test.mjs fails on a stale plugin mirror
> packages/supervision/rust/src/pending.rs:6 - module comment says the land that carries a widened footprint into plan.md clears the entries, which the two search strings do not match

Source: p-v5kfqaiq43

discussion: settled
