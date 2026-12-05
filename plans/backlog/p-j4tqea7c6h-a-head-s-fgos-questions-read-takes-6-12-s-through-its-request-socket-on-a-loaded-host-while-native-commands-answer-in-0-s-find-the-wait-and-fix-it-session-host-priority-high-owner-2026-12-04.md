---
id: p-j4tqea7c6h
title: A head's `fgos questions` read takes 6-12 s through its request socket on a loaded host while native commands answer in 0 s; find the wait and fix it (session host, priority high; owner 2026-12-04)
status: done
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

2026-12-05, plan 261204-2320, two halves.

Read wait: the scout measured the host child folding the whole questions stream (about 3.2 s of user CPU), not the socket itself; every `questions` read went through a full from-zero fold. `StoreLog::read_stream` (`apps/fgos/src/wiring/identity_log.rs`) now calls `read_checkpointed` with a rebuildable cache at `state_root/cache/<stream>/<sha256 of the git common dir>.json`, the same path the receipt hook already used for the questions stream, and `receipt_fold` in `apps/fgos/src/wiring/questions.rs` no longer keeps its own copy of that read: it opens the stream through `StoreLogDoor::open_store` and folds `envelopes()`, so list, show, answer, ack and ask all continue from a checkpoint. The identity stream moves with it, because it is the same `StoreLog`. Owning test `a_read_after_a_checkpoint_folds_only_the_events_after_it` in `apps/fgos/tests/questions_verb.rs` (aa7cec6e25). Times after the fix were not taken from a confined head in this plan: this workspace has no request socket (`request-socket-unavailable`), so a measured `time fgos questions` under 1 s from a confined head is still owed. The list without `--answered` still starts a Node child for the Work section, which phase 4's steps did not cover; if that keeps it over 1 s it becomes an owner question.

Session write: `write_and_publish` (`packages/run-supervisor/rust/src/head_request.rs`) restores on every publish refusal — an existing file goes back to its pre-write bytes, a created file is removed — but only while the file still holds what the request wrote, and the decision is read from Git's real state instead of a list of refusal codes, so a refusal that arrives after the commit reached local main never reverts it. Owning test: a `resource-recovery-required` refusal leaves an existing file byte-identical (7b59b34641).
