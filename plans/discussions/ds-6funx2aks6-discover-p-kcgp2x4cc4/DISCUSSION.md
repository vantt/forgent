---
id: ds-6funx2aks6
title: "Discovery: fgos questions list --all fails with host-output-unreadable while list and list --answered work"
status: settled
source:
  - p-kcgp2x4cc4
created: 2026-12-24
case: wf-run-1798142241980-5be6b60c
---

# Discovery: fgos questions list --all fails with host-output-unreadable while list and list --answered work

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The questions read path itself never emits host-output-unreadable; a confined head's list goes through the request-socket relay, which used to cut host stdout at 262144 bytes so the JSON did not parse. Commits fd5d073f1e and 98c848ef84 (2026-12-22, after the item was filed) refuse such an answer as reply-too-large, which the item's 'Done when' accepts. The cause is inferred from code and history, not reproduced.

## 4. Quyết định đã chốt

**D1**

> A named refusal (reply-too-large) satisfies 'Done when' for a confined head; paging or a larger reply bound is not in scope.

**D2**

> Do not change the relay again. The refusal of an over-long forwarded answer is already proven in packages/run-supervisor/rust/tests/head_request.rs; do not duplicate it.

**D3**

> The item names apps/fgos/tests/questions_verb.rs: the remaining proof there is that a local 'questions list --all --json' prints a list larger than the relay bound whole, or that an existing proof is cited instead if planning finds that adds nothing.

## Hand-off

**Outcome (the item as written)**

> fgos questions list --all fails with host-output-unreadable while list and list --answered work
> 
> 
> # Why
> 
> On 2026-12-20 `fgos questions list --all` and `fgos questions list --all --json` both answer `host-output-unreadable: the host verb printed no JSON document`, while `fgos questions list` and `fgos questions list --answered` print their JSON. A head or the owner cannot read the full question history (cancelled and acked questions) through the door, which is how a renamed head's or a misfiled question is found. Likely the full list exceeds a host reply size or one stored record fails to serialize; not confirmed.
> 
> # Done when
> 
> `fgos questions list --all --json` prints the whole list on this machine's store, or refuses with a named code that says why; the owning test in apps/fgos/tests/questions_verb.rs covers the case that failed.
> 
> # Notes
> 
> Found by the planner of p-u6geosaqa2 while checking the split-out rows. Not part of that plan.

**Verify command**

> cargo test -p fgos --test questions_verb && cargo test -p fgos-run-supervisor --test head_request a_forwarded_output_longer_than_the_relay_reads

**Evidence**

> apps/fgos/src/routing.rs:538 - a confined 'questions list' is sent as one window frame through the request socket
> apps/fgos/src/routing.rs:747 - questions list is a Window door for a confined worker
> apps/fgos/src/wiring/questions.rs:962 - only writes branch to the socket inside the verb; the list itself is built locally with no size bound
> packages/session-host/rust/src/forwarder.rs:569 - a successful host verb with no parsable document is host-output-unreadable, the exact reported message
> packages/session-host/rust/src/forwarder.rs:580 - a parsed answer over 60000 bytes is refused reply-too-large
> packages/run-supervisor/rust/src/head_request.rs:2328 - relay bound is 4 * 65536 bytes; output over it is now refused reply-too-large and never parsed
> git show fd5d073f1e - before it, stdout was sliced to that bound before parsing
> CHANGELOG.md:24 - fix recorded: reply-too-large, no longer host-output-unreadable
> packages/run-supervisor/rust/tests/head_request.rs:3694 - owning proof for the over-long forwarded output
> git tag --contains 98c848ef84 - v0.2.0-rc.53 carries the fix

Source: p-kcgp2x4cc4

discussion: settled
