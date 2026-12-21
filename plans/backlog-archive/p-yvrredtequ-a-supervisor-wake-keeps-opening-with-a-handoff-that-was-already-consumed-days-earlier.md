---
id: p-yvrredtequ
title: A supervisor wake keeps opening with a handoff that was already consumed days earlier
status: done
statusC: done
priority: P3
area: session-host
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-16
createdBy: supervisor:fgos-myb7@fg-server2
---

# Why

Every supervisor wake on 2026-12-15 and 2026-12-16 that left a report opened with the handoff .fgos/runtime/session-rotation/supervisor-forgent/261210-1030-44b6cc0a.md, written 2026-12-10 17:30 (+07). Its successor consumed it at 17:31 the same day (answered.json, gen 1869), yet latest.json still names it. The text tells the wake to resume release ticket c-4193981-1796898607619, which ended runner-gone on 2026-12-10, and lists owner questions that are long closed. 53 supervisor wake reports name that handoff or ticket; each wake spends calls proving it is dead, and a wake that trusted it would act on false state.

# Done when

A head start that is not a rotation successor does not carry a handoff already consumed by an earlier successor, or carries it marked as consumed with its age; shown by a fresh supervisor wake after one consumed rotation, and a real rotation successor still receives its handoff.

# Notes

Observed, cause not proven in code. Pointer reader: packages/session-host/rust/src/rotation/handoff.rs (latest handoff) and rotation/contributor.rs, whose comment says the handoff is for a start whose lifecycle is a rotation. Check which start path still injects it. Evidence: .fgos/runtime/session-rotation/supervisor-forgent/latest.json, answered.json, rotation.log.
