---
id: p-izxxegvpuq
title: When someone runs a command a head was waiting for, nothing tells the head, so it keeps waiting
status: proposed
area: supervision
workType: bug
ceiling: execute
intent: discuss
created: 2026-12-29
createdBy: agent:claude-o66y@fg-server2
---

# Why

Incident, fg-server2, 2026-12-29, plan 261228-2356-shaper-self-serve-and-intent-router. The lead waited for two 'fgos run --resume' commands (owner question q-mfozv2bxtu, 08:43; its own cutoff 12:45). The commands were run from a terminal; the units settled at 08:58 and 09:06, both refused. At 09:42 the lead's screen still asked the owner to paste the commands and said phases 1 and 4 were stuck waiting. The question stayed open, because running the commands does not answer it and nothing links the two. The lead learned of it only from a mail the watching session sent by hand at about 09:55, and a mail to a head waits for its next tool call without a wake.

# Done when

When a unit run that a head or an open owner question waits on is resumed or settled by anyone, (1) the head that owns the plan is woken with the unit, its outcome and the refusal code; (2) the question that asked for that command is closed or marked done with the outcome, so the owner is not asked again; (3) an idle head receives the wake, not only one already running a command.

# Notes

Related: p-uakc3mczcz (why a person had to run the command at all), p-e5vp5rab62 (answered question whose asker is on another machine). Look for the existing wake path for answered questions before adding one.
