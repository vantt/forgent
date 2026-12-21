---
id: p-ttkcd62qbb
title: "The questions hook has no deadline: a busy Event Store makes every prompt wait until the hook times out at 10 s"
status: done
statusC: done
priority: P2
area: questions
workType: task
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-gbuq@fg-server
---

# Why

On 2026-12-20 the UserPromptSubmit hook `fgos hook questions --event user-prompt-submit` timed out after 10 s. Alone it takes 0.05 to 0.08 s, but one burst of 12 parallel runs all took exactly 4.23 s, so they waited on one shared thing (store lock or checkpoint build) that could not be reproduced afterwards. Each prompt, tool use and stop runs `receipt_fold` (apps/fgos/src/wiring/questions.rs), which opens the Event Store and reads and folds the whole question stream, although the hook needs only to know whether an answered question exists. The hook has no deadline of its own; the cached-view fallback in `receipt_view` runs only when the store read fails, not when it is slow.

# Done when

The hook opens the store and folds under a deadline of about 2 s; past it, it uses the cached view or prints nothing, and the stop hook still delivers the notice once. A test with a held store lock shows the hook returning within the deadline. A hook call slower than 1 s records one friction or metric row naming whether it waited on a lock or built a checkpoint, so the cause of the stall can be read later.

# Notes

Raising the hook timeout in .claude/settings.json is not the fix. Owning test: apps/fgos/tests/questions_hook.rs. Cheaper check before the full fold (is there an answered, unacknowledged question) is optional; the planner or lead picks the source. Cause of the 4.23 s stall not found.
