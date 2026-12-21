---
id: p-gu5u2zrj35
title: "pi and omp heads have no version source, so session type refuses them as unknown (session-host, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: proposed
priority: P2
area: agent-mailbox
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-11-29
---

# Why

recipient_version in packages/mailbox/rust/store/src/adapters/version.rs serves only claude, codex and agy. A live pi or omp head is refused unknown by session type and by the mailbox typed wake, although its profile can now judge the composer.

# Done when

A live pi or omp head is typed to or woken like a claude head. The version is read from the pane's process, as the claude path does.

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 4. It blocked no criterion of that plan.

Plan 261203-1159 (2026-12-04): code landed in 1fddd99e7e (version source and typed nudges for pi 1.3.0 and omp 18.11.2; full gate green at a85112d263). Stays open: Done-when needs a live pi or omp head typed to or woken, and none existed on this machine. Run `fgos mailbox --wake` against one when it does. Status reset from done (the plan-done commit closed it by mistake).
