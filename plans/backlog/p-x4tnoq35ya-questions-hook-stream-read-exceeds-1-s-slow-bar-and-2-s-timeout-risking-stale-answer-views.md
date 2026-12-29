---
id: p-x4tnoq35ya
title: Questions hook stream read exceeds 1 s slow bar and 2 s timeout, risking stale answer views
status: proposed
area: questions
workType: bug
created: 2026-12-29
createdBy: agent:shell-227k@fg-server2
---

# Why

Goal: Ship Faster (core/instructions/product-priority-order.md:21) and Release con người (core/instructions/product-priority-order.md:22). Across 2026-12-28T12:46Z to 2026-12-29T12:27Z, questions-hook recorded 7 slow reads (1,242-1,849 ms) and 2 timeouts (2,041-2,131 ms) across 3 sessions. On every hook call, read_stream (apps/fgos/src/wiring/questions_hook.rs:265-301) runs GitDriver::topology_at plus receipt_fold (apps/fgos/src/wiring/questions.rs:271-276); past STREAM_DEADLINE (2 s) it falls back to the cached view, which cannot certify it holds remote answers (questions_hook.rs:277-279).

# Done when

The root cause of receipt_fold / topology_at exceeding SLOW_READ (1 s) is measured and fixed so questions_hook completes under 1 s under normal load without falling back to an uncertified cache, proven by a benchmark or timing test beside apps/fgos/tests/questions_hook.rs.

# Notes

Friction signatures: questions-hook-slow-read (7), questions-hook-timed-out (2). Sessions: d7a0c69c-f72e-49aa-a964-16a789e88ad8, 91842cba-0917-4c44-bc29-486cb74f5edc, b0ba4a6c-e9e8-484c-aacb-baaa0775f38b. Source: apps/fgos/src/wiring/questions_hook.rs:241-301, apps/fgos/src/wiring/questions.rs:222-276.
