---
id: p-namjlpqjk2
title: "The coach head never starts: its first brief ends terminal:delivery-unknown and the run is cancelled within 25 seconds"
status: proposed
area: session-host
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-uthg@fg-server
---

# Why

fgos session start coach --name forgent answers a started session, then the run closes as cancelled. Seen on head-coach-forgent-1, -2 (2026-12-22, terminal:delivery-unknown) and -3 (2026-12-23 10:50 +07, closed after 14 seconds), always on the gemini account. Every coach-due event is closed without a coach run, so the friction learning loop produces nothing.

# Done when

fgos session start coach on fg-server gives a coach head that receives its brief and is still live after its first turn, or the start verb answers with the failure instead of a started session. One owning test covers the failed brief delivery.

# Notes

Evidence: .fgos/assignments/head-coach-forgent-3/runs/01 (closed.json, supervisor.log) and friction rnd:dfdf285252fdc07f6a4dc7d55ddd41ec. On 2026-12-23 13 coach-due events, the oldest from 2026-11-25, were closed against one failed start. The cause of the undelivered brief is not known.
