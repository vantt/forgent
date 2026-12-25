---
id: p-j4flc6ls6b
title: An Approve a shaper records from its own chat is stored as answered, but the settle door does not count it
status: proposed
area: questions
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-zeou@fg-server
---

# Why

On 2026-12-25 the owner approved in the chat of head:shaper-ds-odda2leple. The shaper recorded Approve on q-r4kozcc52d and the question store accepted it (via shaper). backlog set settled then refused end-state-not-approved, because approves() in apps/fgos/src/wiring/backlog_host.rs leaves out answers with via agent or shaper. The shaper had to ask the same question a third time (q-bbbeywmqpu). The owner answers once and the work still waits.

# Done when

Recording an Approve through a route the settle door does not count is refused at once, with a text that names the routes that do count; or the owner decides that the shaper route counts. A test owns the chosen behaviour.

# Notes

The settle rule itself looks deliberate (its comment says the owner approves in person). Different from p-xlsrv65xxn, which is about the ref form.
