---
id: p-5bcerxiz6e
title: A lead's request socket can die mid-run and the lead has no door left to report it
status: done
priority: P1
area: run-supervisor
created: 2026-12-01
createdBy: supervisor:fgos-ljkj@fg-server2
---

# Why

On 2026-12-01 at about 18:57 the request socket of lead head:lead-forgent-261201-1203-git-se-cb6dc started refusing connections (request-socket-unavailable). Every door the lead uses (run, land, supervisor raise, mailbox send, request result) goes through that socket, so it sat idle with phase 4 unlanded and could only write an untracked handoff. The supervisor learned of it only from a later session-gone event and restarted the lead by hand.

# Done when

A dead request socket of a live head is detected and either restored or raised on the supervision queue without the head's help, and the cause of the 18:57 failure is named.

# Notes

Evidence: plans/261201-1203-git-settles-a-dead-writers-operation-itself/reports/lead-261201-1900-handoff.md. Related rows: p-nyhaakrsvz (session stop with a gone socket).
2026-12-02: fixed by plan 261202-1740, commits d52baa0a34, 348bbcd298; a head socket with no listener is raised as head-socket-dead and an OOM in a gate child no longer takes the head socket down. Set done when the plan closes.

Done 2026-12-03 by plan 261202-1740-ops-blockers-the-five-faults-that-stall-the-machine, landed in 176ffe729a and 4f38b455f1.
