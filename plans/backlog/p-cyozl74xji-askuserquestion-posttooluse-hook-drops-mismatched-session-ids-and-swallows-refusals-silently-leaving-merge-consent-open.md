---
id: p-cyozl74xji
title: AskUserQuestion PostToolUse hook drops mismatched session ids and swallows refusals silently, leaving merge consent open
status: proposed
area: questions
workType: task
created: 2026-12-23
createdBy: agent:shell-capz@fg-server2
---

# Why

merge-consent-missing (10 unsettled records, 2026-12-16 to 2026-12-23T04:04Z, 10 distinct refs) and askuserquestion-answer-not-recorded (q-pxyjpyxwqy, 2026-12-22T15:53Z): in apps/fgos/src/wiring/questions_hook.rs:431-458, answer_tool_result compares Claude payload.session against resolve_current().id (returning nothing silently on mismatch) and swallows every answer_from_tool_result error via .ok() with zero output. When the owner picked approve in AskUserQuestion, the question stayed open and fgos land kept refusing merge-consent-missing until answered again at a terminal. Goal: Ship Faster and Release con nguoi - core/instructions/product-priority-order.md:21-22.

# Done when

AskUserQuestion PostToolUse in apps/fgos/src/wiring/questions_hook.rs records answers when the payload session matches the caller session format (with or without machine prefix) and surfaces or records a clear diagnostic when a marked answer cannot be recorded instead of failing silently; owning tests prove both the session match and non-silent failure path.

# Notes

Friction signatures: askuserquestion-answer-not-recorded, merge-consent-missing. Evidence: q-pxyjpyxwqy, apps/fgos/src/wiring/questions_hook.rs:414-462, packages/questions/rust/src/usecase.rs:502-540, and 10 merge-consent-missing friction records. Opened by coach run 2026-12-23.
