---
id: p-4cstmijshx
title: "Two machines converge on main by themselves: no hand-run command on the other machine"
status: proposed
area: supervision
workType: task
created: 2026-12-23
createdBy: secretary:fgos-b64q@fg-server
---

# Why

Owner, 2026-12-23: the same trouble keeps coming back; landing on one machine should not require hand work on the other. Seen 2026-12-22 and 23: owner questions and relays asking the owner to run restore, move, checkpoint or catch-up in an unconfined shell on fg-server or fg-server2. Causes on record: a land or catch-up refuses a dirty path whose bytes already equal the incoming ones (p-gfclyktgb4); a head's backlog checkpoint is cut at 60 s (p-b2gs5epuy2); a row file that exists on one machine only refuses every checkpoint on the other (p-xq3shspjlt); mail to a head on the other machine is refused unknown-name. Plan 261223-0703-heads-ask-less-and-the-machine-tidies adds a keeper catch-up but not the checkpoint or the dirty-path cases.

# Done when

On two machines sharing origin, a row added or a plan landed on one reaches the other's main checkout with no command typed by a person: the keeper renders, lands and catches up, a content-equal dirty path does not refuse, a slow checkpoint finishes, and one machine's unlanded row never refuses the other's checkpoint. One measured run on both machines shows it.

# Notes

Gather into one plan rather than separate fast lanes, under RUL11 (gather a mess inside the scope of the work at hand). Extends the keeper steps of plan 261223-0703; no second mechanism. Overlaps the three rows named in Why.
