---
id: ds-lv4wx3me7w
title: "Discovery: Show the sender's role in the mailbox frame (mailbox, priority medium)"
status: open
source:
  - p-nxr47yacrc
created: 2026-12-24
case: wf-run-1798127964609-9731c101
---

# Discovery: Show the sender's role in the mailbox frame (mailbox, priority medium)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The frame shows from, agent, handle, id and attempt, but no sender role. For local mail the role is already stamped on the message header (reply_role), so showing it looks like a small change. The item's 'measured' condition cannot be settled from the repo: its stated reason (a freeze by test/live/mailbox-behaviour.v7n-addendum.json) no longer holds since that file and its harness were removed, while the spec still ties frame wording to live measurement.

**Open: the missing point**

> What 'measured' requires now that the V7n addendum and behaviour harness are gone. A (suggested): add the role attribute, prove it with the core frame tests (escaping and size bound) and no live re-measure; cost: the new header has no behaviour evidence. B: require a live behaviour re-measure of the new frame; cost: an instrument has to be rebuilt first, either here or through plan 261201-2353 (verification and eval engine, status draft, phase 7 moves mailbox behaviour onto it), and the bar (cells, CLIs, N) has to be chosen. Also to confirm under either: mail from another machine appears to carry no sender role, so decide whether local-only is enough.

**Evidence**

> plans/backlog/p-nxr47yacrc-show-the-sender-s-role-in-the-mailbox-frame.md:14 - the measurement is justified by mailbox-behaviour.v7n-addendum.json freezing frame.v1.txt; 'Done when' is 'frame shows role, measured'
> test/live/ - holds only coach-run, head-grant-probe and mailbox-heads live files; git ls-files matches no v7n or mailbox-behaviour file
> plans/261124-1026-harden-next-round/reports/phase-00-recount.md:215 - decision D-R9: frozen mailbox measurement harnesses are deleted and their recorded measurements stay in history
> plans/261124-1026-harden-next-round/phase-04g-frozen-harnesses-and-twins.md:18-29 - lists scripts/lib/mailbox-behaviour-*, test/scripts/mailbox-* and test/live/mailbox-behaviour* for deletion
> docs/platform/agent-mailbox/spec.md:313 - when the handle attribute was added, the new frame was frozen in measurement addenda (V7c, V7e)
> docs/platform/agent-mailbox/spec.md:328 - the frame wording is not final until other models are re-measured or accepted
> plans/261201-2353-verification-eval-engine/plan.md:5 - status draft; phase-07-first-suite-and-mailbox.md:3 marks its acceptance criteria debt-ok
> packages/mailbox/rust/core/src/envelope.rs:60-64 - reply_role is the sender's head role stamped at send
> apps/fgos/src/wiring/mailbox_verbs.rs:859-881 - send resolves from_role from Identity
> packages/mailbox/rust/core/src/delivery.rs:301-321 - MailFrom, the input of the frame renderer, has no role field
> packages/mailbox/rust/core/src/frame.rs:250-261 - render_message fills from, agent, handle, id, attempt, body and reply only
> packages/mailbox/contracts/frame.v1.txt - the [message] section has no role attribute
> packages/mailbox/rust/core/tests/frame.rs:60-76 - the owning proof of the exact frame text

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Show the sender's role in the mailbox frame (mailbox, priority medium)
> 
> 
> # Why
> 
> Needs a new frame measurement because `test/live/mailbox-behaviour.v7n-addendum.json` freezes `packages/mailbox/contracts/frame.v1.txt`; the record and resolver already carry the role (plan 261118-0947 phase 7e).
> 
> # Done when
> 
> frame shows role, measured
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> What 'measured' requires now that the V7n addendum and behaviour harness are gone. A (suggested): add the role attribute, prove it with the core frame tests (escaping and size bound) and no live re-measure; cost: the new header has no behaviour evidence. B: require a live behaviour re-measure of the new frame; cost: an instrument has to be rebuilt first, either here or through plan 261201-2353 (verification and eval engine, status draft, phase 7 moves mailbox behaviour onto it), and the bar (cells, CLIs, N) has to be chosen. Also to confirm under either: mail from another machine appears to carry no sender role, so decide whether local-only is enough.

Source: p-nxr47yacrc
