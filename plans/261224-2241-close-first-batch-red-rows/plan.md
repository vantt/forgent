---
contract: plan-v1
title: "Close four red-test rows that no longer fail"
lane: fast
status: done
blockedBy: []
source:
  - p-6adhm5lsgo
  - p-jad2fnogoq
  - p-6nza57zzsi
  - p-jjusaqtge3
footprint:
  - plans/261224-2241-close-first-batch-red-rows/**
  - plans/261203-0800-tier-2-git-terminal-rotation-one-door/plan.md
created: 2026-12-24
---

# Close four red-test rows that no longer fail

## Evidence

| Row | Evidence |
|---|---|
| p-6adhm5lsgo | The overlap test assumed enough status reads fit in 300 ms. It now runs until they have. Under load: 50 of 50 runs failed before, 0 of 50 after. |
| p-jad2fnogoq | The stub lead was cancelled, so a third call rightly started a new one. The scene now keeps the lead running. Under load: 16 of 40 failed before, none of the finished runs after. |
| p-6nza57zzsi | `d4f6a66f74` removed the stored census and its digests; the census now scans the checkout it runs in, so nothing can go stale. |
| p-jjusaqtge3 | `7e95af0bb0` fixed the cause; the macOS CI job for `fa5d53eff7` passed both named mint tests. The init journal case was not seen by name in that log. |

## Owner decision

On 2026-12-24 the owner chose, in the chat session, to close p-jjusaqtge3 although the plan
`261203-0800-tier-2-git-terminal-rotation-one-door` listed it under `keepOpen` while its cause was unproven. This plan
removes that entry.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Record the evidence and close the rows | - | `plans/261224-2241-close-first-batch-red-rows/**` | 1 | done |
