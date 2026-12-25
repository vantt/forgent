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
