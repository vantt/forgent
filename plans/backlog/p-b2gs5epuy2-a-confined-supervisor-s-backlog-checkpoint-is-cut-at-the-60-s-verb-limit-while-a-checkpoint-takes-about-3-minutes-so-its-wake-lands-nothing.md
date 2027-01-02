---
id: p-b2gs5epuy2
title: A confined supervisor's backlog checkpoint is cut at the 60 s verb limit while a checkpoint takes about 3 minutes, so its wake lands nothing
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-3gch@fg-server
---

# Why

On 2026-12-22 between 11:57 and 11:59 (+07, fg-server) head:supervisor-forgent ran `fgos backlog checkpoint` twice; both answered `verb-timeout` with an empty detail, the second after 60.06 s, and nothing landed. The limit is VERB_TIMEOUT = 60 s in packages/run-supervisor/rust/src/head_request.rs:44. Right after, a session outside a head ran the same verb: it took about 3 minutes and landed 14 files (0c0c64a67d). The supervisor skill orders one checkpoint per wake that saw a fact written, so that step cannot succeed when the render is this slow.

# Done when

A checkpoint asked for by a confined supervisor or secretary either finishes or answers a ticket that `fgos request result` reads to its outcome, on a repository of this size.

# Notes

The 3-minute run used about 24 s of its own CPU time at 2 min 40 s, not counting finished child processes, and ran git children; where the rest went was not measured. It also held the work-item-record lock, so `fgos backlog add` answered lock-busy after 10 s. Speed of the checkpoint itself belongs to goal p-y62qg6h6ql.

Seen again (coach, 2026-12-29, plans/reports/coach-261229-0023-portfolio-read-refused-and-owner-ids-unexplained.md Problem 3): 39 of 48 unsettled verb-timeout friction records name this verb, 2026-12-11 to 2026-12-28. The refusal has an empty detail and no ticket, so a caller cannot tell slow from stuck; `fgos coding verify` already answers a ticket for the same kind of wait. The coach reads the wait as the merge slot and the checkpoint mutex, from the code and records, not from a timing.
