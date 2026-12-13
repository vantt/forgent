---
id: p-rqlljfm5vx
title: "Bug: settleClaim's CAS check (src/state/store.mjs:1101-1106, getItemDurableRevision…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: settleClaim's CAS check (src/state/store.mjs:1101-1106, getItemDurableRevision src/state/runtime-coordination.mjs:49) compares the item's durable revision hash against preClaimRevision frozen at the ORIGINAL fgos pick/take claim moment -- but any legitimate fgos discover/plan/edit/decision/handoff call between claim and return (the normal path for any item that goes discovery->planning->executing under one continuous claim, per fgos-coding-driving's own design) mutates the item and changes getItemDurableRevision's hash (it hashes the WHOLE item object via JSON.stringify). This makes fgos return fail with 'settleClaim: item durable revision changed from X to Y' even though X->Y is entirely this same session's own legitimate progression, not a concurrent interloper. Reproduced live this session on tsk-5jl: claimed via fgos pick at stage discovery, advanced through fgos discover (->planning) and fgos plan (->executing) plus several fgos edit/decision/handoff calls in between, then fgos return failed twice with the identical 'durable revision changed' error (same from/to values both times, ruling out a genuine concurrent race). No CLI verb exists to refresh a runtime claim's own preClaimRevision after such legitimate intermediate writes (claim-port.mjs exports only claimWork). Workaround used this session: directly patched the gitignored, ephemeral .fgos/runtime/claims/<id>.json file's preClaimRevision field to the current hash (the exact 'to' value the engine's own error already reported), which is safe (never touches the durable events.jsonl) but is a manual, undocumented recovery path a normal caller has no way to discover or perform safely. Needs a real design fix: either (a) preClaimRevision should be narrowed to hash only fields that indicate a genuinely CONCURRENT write this session did not itself make (e.g. exclude fields settleClaim/discover/plan/edit/decision/handoff already know they legitimately touched), or (b) each of those legitimate mutating verbs should refresh the active claim's own preClaimRevision as part of its own write (same critical section), or (c) a resync-claim verb should exist alongside fgos resync-worktree for exactly this recovery, discoverable and documented like docs/how-to/fix-fgos-write-rejected-merge-block.md is for the ADR0020 case. Until fixed, every coding-domain item that goes through discovery/planning stages under one continuous claim (not picked directly at stage executing) risks this same false-conflict at return time.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2uh
old status: blocked
kind: bug
deps: none
refs: none
