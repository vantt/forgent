---
id: p-n6uqim5idq
title: A read verb refused to a head raises a coordination-help event, so each refused read wakes the supervisor with nothing to do
status: proposed
area: session-host
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-bu24@fg-server
---

# Why

On 2026-12-22 between 05:30:08Z and 05:31:18Z the shaper of ds-wp7ibx6xtx ran five reads its persona does not hold (slots, supervisor plans, and config explain for three keys). Each was refused with `read-not-granted ... nothing is asked`, yet each also put a coordination-help event on the supervision queue, and a supervisor session was started. The shaper had gone on by itself; all five events needed nothing. A supervisor wake costs a full session start.

# Done when

A head that is refused a read with `read-not-granted` gets the refusal and no coordination-help event is raised for it, or repeated refusals of one head are carried by one event that starts no wake; a test at the layer that raises the event covers it.

# Notes

Events 73b074948a49b0ea, f8ea81dced4f667d, d81d3beaeab6cacf, 25246fde23b0e9d5, c638fd29ff2a355a. A separate question for whoever plans this: whether shaper should hold slots, supervisor plans and config explain as reads; config explain is refused to the supervisor too. That widens a grant, so it is the owner's.

Same cost for a second refusal class, 2026-12-24: head:shaper-ds-qnop6dswnm mistyped two `fgos friction record` arguments (`--ref discussion:<id>`, `--layer cli`). Each `friction-invalid-input` answer, which already names the accepted values, raised a coordination-help event (9c75742a1e5aec9c, c0565b9699515b40) with nothing for the supervisor to do. The fix should cover argument refusals the caller corrects itself, not only `read-not-granted`.
