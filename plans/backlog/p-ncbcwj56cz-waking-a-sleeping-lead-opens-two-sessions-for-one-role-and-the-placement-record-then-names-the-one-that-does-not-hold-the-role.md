---
id: p-ncbcwj56cz
title: Waking a sleeping lead opens two sessions for one role, and the placement record then names the one that does not hold the role
status: proposed
area: session-host
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-7rxs@fg-server2
---

# Why

On 2026-12-23 on fg-server2 the sleeping lead of plan 261222-1351 was started twice about seven seconds apart: the attempt of generation 4 was written at 03:22:04Z and that of generation 5 at 03:22:10Z. Generation 4 (claude-loy5) holds the role and drives the plan. Generation 5 (claude-jngs) holds no role, but placement.json names generation 5 (wake mode fresh, reason resume-refused). Every request of generation 5 is refused role-pending-rotation (116 such lines in its supervisor.log), although it reported no rotation record. It stopped by itself; a less careful duplicate would have run a second gate or land on the same branch. Its session stays open and idle, because session stop addresses a role, not an attempt, so the supervisor has no safe verb to close it.

# Done when

1. Two starts or wakes of one sleeping head that overlap leave exactly one session; the other start answers that the role is already being started. A test runs the two starts at the same time. 2. After a wake the placement record names the attempt that holds the role. 3. A session that lost the role is told so with a code that does not say a rotation is pending when none is. 4. A duplicate head session with no role can be closed by its attempt without touching the role holder.

# Notes

Evidence: .fgos/runtime/session-rotation/lead-forgent-261222-1351-keeper-ebab6/placement.json and .fgos/assignments/head-lead-forgent-261222-1351-keeper-ebab6-4 and -5. What made the two starts (keeper, watcher or a person) was not established. Near p-vagdbjhtcp, which is about a sleeping lead started before its wake time, not about two sessions. Attempt left open: cmd_1797996128273_dd426050.
Seen again 2026-12-28 on fg-server2, cause now read from the code: one single `fgos session start lead` opened both sessions. It resumed the slept session as generation 2 (02:14:24Z), then resume_held (apps/fgos/src/wiring/head_session/start.rs) answered false on the first look that found no role holder, and fall_back started generation 3 fresh (02:14:29Z) without ending generation 2. Identity shows the role held by the worker handle at 02:14:26Z and by the resumed CLI only from 02:14:34Z, so a gap in that hand-over is the likely trigger (inferred, not traced). Generation 2 (claude-o52d) holds the role; generation 3 (claude-7thx, pane cmd_1798424069320_834a950e) works without it and is refused role-pending-rotation. session stop would stop generation 3's run from placement.json and then end generation 2's process, so it cannot close only the duplicate.
