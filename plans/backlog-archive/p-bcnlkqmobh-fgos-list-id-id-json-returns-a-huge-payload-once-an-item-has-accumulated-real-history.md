---
id: p-bcnlkqmobh
title: fgos list --id <id> --json returns a huge payload once an item has accumulated real history…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos list --id <id> --json returns a huge payload once an item has accumulated real history (decisions/discovery/gates/settlements), not just for the bare unscoped fgos list. Live evidence: driving tsk-4gc through discovery/planning/validating/implement, fgos list --id tsk-4gc --json grew to 119.5KB after roughly 10 rounds of decision/gate-approve/discover calls on that single item -- every single-item state read this session (at least 6 separate times, once per driving-loop iteration plus ad-hoc orient reads) had to be piped through a throwaway node script just to extract 3-6 fields (stage/status/holder/title/docsRef/verify). This is distinct from two already-tracked items: tsk-483 (done) fixed the BARE fgos list (no --id) being 3.1MB from including every open item's cross-cutting logs; tsk-5dnt (its own fix for callThreads leaking OTHER items' data into a single-item view was merged then reverted on main as of 2026-08-20, confirm current status before treating it as done) addresses a different root cause (a real leak of other items' data) than this one (this item's own legitimate accumulated history, no leak involved). Neither addresses this: even correctly scoped to ONE item via --id, the payload still embeds the full text of every decision rationale/research round/gate record ever logged on that item, unbounded, with no lightweight projection. This directly costs every fgos-coding-driving loop iteration, which per its own Step 1 rule must re-read the item's stage/status fresh, never reuse a snapshot -- on a long-running or heavily-discussed item this compounds every single iteration. Suggested direction (not locked): a --fields flag or a --summary/--brief mode on fgos list --id that returns just the live pointer fields (stage, status, holder, title, docsRef, verify, parent) without the historical arrays, verified against bin/fgos.mjs's real --help output (no such flag exists today, confirmed by grep). NOTE: this item was originally submitted as tsk-4zr on 2026-08-20 but that submission (along with tsk-2zo, submitted the same session) disappeared from .fgos/events.jsonl -- confirmed by direct grep, zero trace, likely a concurrent-session overwrite (another active session held a main-checkout lock for a different item at the time, and the event log's tail showed a seq/timestamp inversion consistent with the file being reset to an earlier snapshot mid-session). Re-submitted verbatim (plus this note) at the user's request.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4zr
old status: blocked
kind: bug
deps: none
refs: none
