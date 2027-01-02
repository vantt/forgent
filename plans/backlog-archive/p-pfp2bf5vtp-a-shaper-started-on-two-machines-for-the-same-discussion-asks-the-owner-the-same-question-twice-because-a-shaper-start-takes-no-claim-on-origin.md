---
id: p-pfp2bf5vtp
title: A shaper started on two machines for the same discussion asks the owner the same question twice, because a shaper start takes no claim on origin
status: done
statusC: done
area: supervision
workType: bug
created: 2026-12-24
createdBy: supervisor:fgos-jsge@fg-server
---

# Why

On 2026-12-24 the shaper of ds-bdhpy2vkim-discover-p-rkgx7up3bt was live on fg-server and on fg-server2 at the same time. Each asked the owner to close row p-rkgx7up3bt under the same ref (#Q1): q-j7ocf5rwak at 01:24:26Z from fg-server2 and q-f6bhbtp5qj at 01:28:51Z from fg-server. The owner has to read one decision twice, the two recommendations differ in wording, and two sessions did the same work. In apps/fgos/src/wiring/head_session/start.rs a planner claims its input on origin and a lead refuses a plan another machine holds, but no check of either kind was found for a shaper; origin held no claim ref for this discussion or its row.

# Done when

When one machine already shapes a discussion, a shaper start for it on another machine (by the keeper or by hand) is refused and names the holding machine, before any session is placed; a discussion is never open with two owner questions for the same ref from two machines because of a double start; a test with two machines and one origin proves the refusal.

# Notes

Found by the supervisor from the two open questions and the claim refs on origin; the double start itself was not reproduced. Reuse the claim door the planner start already uses (claim_planner) instead of adding a second mechanism. Related: p-7mquufufe4 (short and directory addresses of a discussion are claimed as two items).

Second case, 2026-12-24: the shaper of ds-ojphuz26rd-discover-p-wh7nw2jfbr was live on both machines, and this time the two gave the owner opposite advice. On fg-server2 the supervisor started it by hand; it asked q-o7pcrnw32c at 11:06Z, recommending to keep the release rule and close the row. On fg-server claude-454v asked q-iuset3ywox at 12:17Z, recommending to change the rule. The fg-server2 session found the clash itself, withdrew its question and asked to be stopped; it was stopped at about 14:19Z. Its commit c1741c2ef6 is left unlanded as stale text, and the other session had to join two histories of one discussion branch (fce7c4218d). Neither start was refused.
