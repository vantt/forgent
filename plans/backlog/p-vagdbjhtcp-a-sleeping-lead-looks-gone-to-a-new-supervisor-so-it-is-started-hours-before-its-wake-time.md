---
id: p-vagdbjhtcp
title: A sleeping lead looks gone to a new supervisor, so it is started hours before its wake time
status: proposed
area: session-host
workType: task
created: 2026-12-22
createdBy: lead:fgos-loy5@fg-server2
---

# Why

On 2026-12-22 on fg-server2 the lead of plan 261222-1351 was put to sleep with wakeAt 2026-12-23T03:26Z and was started twice before it: at 15:19Z and at 17:30Z, both close to a supervisor start. No due event for its wait was found on record. The supervisor's friction notes (class session-list-reply-too-large, five that day) say why: fgos session list answers reply-too-large (about 60200 bytes, cap 60000) because it prints every retired head, and fgos supervisor plans shows a sleeping lead only as leadLive false; at 17:31Z supervisor plans was over the cap too. That the supervisor ran the starts is inferred from the timing and those notes; no start record naming the caller was found. Each early start resumes a long transcript and asks for another sleep.

# Done when

1. fgos session list fits one reply from a confined head however many retired heads exist (for example live and sleeping heads by default, retired ones on request). 2. fgos supervisor plans fits one reply too and shows a sleeping lead as sleeping with its wakeAt. 3. The supervisor's procedure says a sleeping lead is not started before its wakeAt; session start naming a sleeping head before that instant says so instead of starting it silently.

# Notes

Read session-host/spec.md section 8.10 and the start door apps/fgos/src/wiring/head_session/start.rs. Whether point 3 needs a refusal in the door or only the procedure is for the planner to weigh.
