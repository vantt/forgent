---
id: p-whvn2fgyep
title: "Measure and fix mailbox delivery latency and reliability (mailbox, priority medium; source: owner 2026-11-19, 'anh chưa cảm nhận mailbox reliable và nó đang bị trễ'; `docs/discussions/secretary-supervisor-powers/DISCUSSION.md` §3 row 15)"
status: done
statusC: done
priority: P2
area: agent-mailbox
goal: p-zo3fzdvn5e
ceiling: execute
created: 2026-11-19
---

# Why

The owner does not yet feel the mailbox as reliable and sees delays. The intended data source is the Observe evidence of which of the three delivery means actually reached the session (same discussion, §3 row 15 and the Observe evidence it names). Related: the frame-role row p-nxr47yacrc.

# Done when

Delivery latency and loss are measured from Observe evidence per delivery means, with numbers before any change; the causes are proven; a fix has one owning proof and the measured latency and loss after the change are reported to the owner.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

## Evidence

Measured 2026-12-21T02:17Z by `fgos mailbox status --json` and reported by the coach run in `plans/reports/coach-261221-0928-mail-latency-question-default-hook-frames.md` (problem 1); added by the secretary on the owner's yes, as the row's first numbers (scope unchanged).

- Offer latency (`offerLatencyMs`): n = 71, p50 4.49 h, p95 18.75 h, max 22.95 h, against a 24 h record TTL (`docs/platform/agent-mailbox/spec.md:283`).
- Offered 71, unanswered 71: no offered message has a reply recorded.
- Refusals: `record-ttl` 94, `notice-expired` 38, `sender-share-full` 24, `reply-to-not-offered` 22, `unknown-name` 436.
- Hook outcome `record:lock-busy` 24 times: the hook never got the record's lock, so those turns offered nothing.
- Cross-machine: sent 2, offered 0, waiting 2.
- Cause as the coach reads it: by design a drained CLI sees mail only at its next tool call (`docs/platform/agent-mailbox/spec.md:369`); the problem is that the slowest delivery already spends 96% of the TTL.
