---
id: p-hecwym7yp7
title: Owner-facing questions and requested commands do not say which machine they come from or must run on
status: done
statusC: done
area: questions
workType: task
ceiling: execute
created: 2026-12-22
createdBy: secretary:fgos-jsn2@fg-server2
---

# Why

Several machines (fg-server, fg-server2) now work on the project at once. The owner reported on 2026-12-22 that a question or a command request does not say clearly (1) on which machine to run the command and (2) which machine the question comes from. Observed the same day: a question record already stores asker.machine, but the question list line and the five parts do not have to show it, and some command options say only 'in your terminal at the repo root' (q-ldsbvej2cn, q-r2q6omyomd, q-udi7prtqbc) while another names the machine in free text (q-d27ivr34tp).

# Done when

Every owner question shown by any surface (questions list and show, a head's chat report) names the machine it was asked from, taken from the recorded asker and not typed by the agent. Every command an owner is asked to run names the machine it must run on, and questions ask refuses or fills an option that carries a command without one. The owner communication standard states the same rule for chat messages.

# Notes

Source: owner, 2026-12-22 chat with the secretary. Start from the asker.machine field of questions.asked and core/skills/_shared/owner-communication.md. Extend the existing question shape check; do not add a second mechanism.
