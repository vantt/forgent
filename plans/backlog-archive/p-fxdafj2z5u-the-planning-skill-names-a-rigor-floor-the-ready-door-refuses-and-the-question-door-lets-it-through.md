---
id: p-fxdafj2z5u
title: The planning skill names a rigor floor the ready door refuses, and the question door lets it through
status: done
statusC: done
area: questions
workType: task
created: 2026-12-26
createdBy: planner:fgos-6ce2@fg-server2
---

# Why

fgos-coding-planning tells the planner to write `rigorFloor=<light|standard|high|critical>` in the approval question. The door reads RIGOR_ORDER (packages/workflow/rust/src/definition/guide.rs), which is low, standard, high, critical. On 2026-12-26 the owner approved q-m24dlp3lse with rigorFloor=light, `fgos backlog set --status ready` then refused `end-state-not-approved`, and the owner had to be asked a second time (q-6pewbkuj2p).

# Done when

The planning skill names exactly the words the door accepts, and `fgos questions ask` at stage approve-end-state for a plan refuses a run frame line the ready door would refuse, so a bad line never reaches the owner. A test owns it.

# Notes

Skill source: domains/coding/skills/fgos-coding-planning/SKILL.md, section Approval question; regenerate the skills. The parser is stated_frame in apps/fgos/src/wiring/backlog_host.rs. Its refusal could also name the bad value. If the ask-time check is judged too much, the one-word skill fix alone removes the known cause.
