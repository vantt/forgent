---
id: p-e5vp5rab62
title: An answered question whose asker runs on another machine is queued only on the machine that raised it, so nobody resumes the asker
status: proposed
area: supervision
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-ppky@fg-server2
---

# Why

Seen 2026-12-25 on fg-server2: the owner answered q-icksmikuny at 15:52:51Z. Its asker, head:shaper-ds-xv3yks3w6f, runs on fg-server. The question-answered event appeared in the fg-server2 supervisor queue with no successor. By the code, QueueStore::raise stamps ownerMachine from the claim its ref names, else from the raising machine; the subject here is a question id with no claim, so the first machine to raise the event owns it. The event id is shared, so the raise on the asker's machine answers Duplicate and that machine's queue does not show it. supervisor::successor returns none for a remote asker, on the premise that the asker's machine continues it. Neither supervisor therefore restarts an idle asker. Read from packages/supervision/rust/src/queue.rs (raise, owned_here) and supervisor.rs (successor); not reproduced in a test.

# Done when

A question-answered or question-defaulted event is owned by the machine the question's record names for its asker, whichever machine raises it first. That machine's supervisor queue shows it with its successor, and the other machine's queue does not. An asker record with no machine keeps today's behaviour. The queue's owning test covers a raise from the machine that is not the asker's.

# Notes

Workaround used: one mailbox send --wake to the asker, answered remote-recorded, then the event was marked handled on fg-server2. Related: p-47pu2chrur counts false question-answered wakes, including askers with no session to resume.
Seen again 2026-12-28 on fg-server2 with four answers at once (q-iatdxqpqcq, q-ijtu6jpj74, q-atwmmrrg2o, q-2tcffive5q). The mail workaround answered unknown-name because all four askers on fg-server had ended, and Identity listed no fg-server session under their shaper roles. The supervisor resumed each shaper on fg-server2 with session start shaper --for-question; without that the answers would have reached nobody.
Checked in the shared log (stream project:identity): the last fg-server session of each of the four shapers ended on 2026-12-25. A fifth answer the same day, q-2bxfti23md for a plan led on fg-server, showed two more things. Identity list on fg-server2 still named the lead's old session claude-qm3r, so a send by that handle answered unknown-name; a send by role reached its successor claude-d3iw. Address the asker by role, not by handle.
