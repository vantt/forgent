---
id: p-xtoff5w3za
title: An on-demand observer watches running agents, records what goes wrong and never touches their work
status: proposed
area: workflow
workType: task
source:
  - discussion:ds-avdi52hegu
ceiling: execute
created: 2026-12-29
createdBy: agent:claude-o66y@fg-server2
---

# Why

On 2026-12-28 and 29 a plain session watched several plans by hand on the owner's request and found problems nothing else surfaced: a seat cut at its time limit, /tmp used up, a false red verify, blocked runs that could not continue. It worked badly by hand: it stopped watching twice for hours, missed the seat timeout until the owner asked, wrongly reported that no owner question existed, and pieced the state together from session screens, run records, ticket logs, questions, git and uptime.

# Done when

(1) The owner can ask for an observer with a scope (one plan, or everything now running); it runs only when asked and ends when the watched work ends or the owner says stop, after writing a report. (2) It reads every running head, seat, pane and ticket, their records and transcripts; it writes only its own reports, backlog rows and friction, never another agent's files or state. (3) One command gives a snapshot of everything running and what each is waiting on and for how long; the same command can wait until something worth looking at happens (seat timeout, blocked unit, idle head, new owner question, filling disk) or a sweep interval passes, so the observer does not stop watching while assigned. (4) It does not unblock: it records and tells the supervisor or the owner. (5) Private words from transcripts never enter a tracked file.

# Notes

Owner approved this shape 2026-12-29. Reuse first: the coach persona's permission rows and report rules, session read, the run records, the ticket logs, the watcher's detectors. New code only where needed, expected to be the one snapshot-and-wait command.
