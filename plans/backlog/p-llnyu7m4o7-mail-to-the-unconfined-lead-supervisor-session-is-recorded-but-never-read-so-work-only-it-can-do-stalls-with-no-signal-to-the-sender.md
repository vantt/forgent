---
id: p-llnyu7m4o7
title: Mail to the unconfined lead:SUPERVISOR session is recorded but never read, so work only it can do stalls with no signal to the sender
status: proposed
area: agent-mailbox
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-mzmv@fg-server2
---

# Why

The supervisor skill sends work a confined head cannot do (a unit resume, a host build) to lead:SUPERVISOR by mailbox. On 2026-12-29 on fg-server2 that session (claude-xkmn, started by hand) was alive, yet the mailbox record shows last_drain_at null for it and at least twelve mails since 2026-12-28 with zero offers. Two of them, 07:46 and 08:01, asked for one resume command that blocks eight phases of plan 261228-2356; the owner had to be asked instead (q-mfozv2bxtu).

# Done when

A mail sent to a live lead:SUPERVISOR session is offered to it, or the send answers that this recipient has never read its mail, so the sender takes another route in the same wake.

# Notes

The cause is not known: whether the hand-started session lacks the mailbox hook or its hook fails was not checked. Evidence: fgos mailbox status, line 'pending with no drain since: forgent-claude-46'. Related: p-uakc3mczcz (the socket refuses run --resume), p-3lnt76trsr (owner questions that only ask for a shell command).
2026-12-30 09:05 +07, head:supervisor-forgent: a likely part of the cause. Pane w6:p45Z now belongs to two live sessions, claude-xkmn (the role holder) and claude-o66y (a Claude background session); a line typed at lead:SUPERVISOR was handled by claude-o66y, whose inbox is empty. Row p-dt57cqoozc. Whether claude-xkmn takes turns at all was not checked.
