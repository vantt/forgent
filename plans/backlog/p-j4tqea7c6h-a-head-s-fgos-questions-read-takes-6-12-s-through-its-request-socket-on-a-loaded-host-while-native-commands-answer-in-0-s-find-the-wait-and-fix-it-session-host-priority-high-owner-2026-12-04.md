---
id: p-j4tqea7c6h
title: A head's `fgos questions` read takes 6-12 s through its request socket on a loaded host while native commands answer in 0 s; find the wait and fix it (session host, priority high; owner 2026-12-04)
status: proposed
priority: P1
area: session-host
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

Measured by the secretary on 2026-12-04 12:26: `fgos questions` and `fgos questions show` took 5.8-12.5 s wall with 0.00 s CPU, while `fgos mailbox status` took 0.00 s. A system trace shows the client opens the head's request socket and then waits about 7 s for the host's answer. Host load average was 16 with several `fgos events sync`, `watcher tick` and `hook mailbox-sync` processes at 30-88 percent CPU, and the disk was 90 percent full. A session write the same hour ended `write-not-published: resource-recovery-required fetch`, leaving the file modified and uncommitted in the main checkout. The owner noticed that updating a question in the system is far too slow. The cause (queue behind the supervisor, lock wait, or plain CPU starvation) is not proven.

# Done when

The wait is located with a measurement (socket accept, queue, lock or CPU) and written in the report; after the fix `fgos questions` and `fgos questions answer` from a confined head answer in under 1 s at the same host load, an owning test or bench proves it, and a session write that cannot publish leaves no modified file behind (it restores the file or reports the one verb to run).

# Notes

Evidence: strace of `fgos questions` showed connect to the request socket then 6.9 s to exit; plain `fgos mailbox status` is 0.00 s. Related: p-fwdxupc6fx and the write door rows. Owner request 2026-12-04 via chat with the secretary. A shaper or lead should measure first; do not guess.
