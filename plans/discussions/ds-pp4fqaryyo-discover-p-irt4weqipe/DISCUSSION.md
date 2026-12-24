---
id: ds-pp4fqaryyo
title: "Discovery: Mailbox is re-tested without the Node agent hook table once component-authority-doors deletes it, and fixed if it is unstable (mailbox, priority P2; owner decision 2026-11-23)"
status: open
source:
  - p-irt4weqipe
created: 2026-12-24
case: wf-run-1798151746612-affc52bc
---

# Discovery: Mailbox is re-tested without the Node agent hook table once component-authority-doors deletes it, and fixed if it is unstable (mailbox, priority P2; owner decision 2026-11-23)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row asks to re-run the mailbox behaviour experiments without the Node hook table and re-record the frozen sets against the Rust table. The first half of that premise is already true (the Node table is gone), but the whole Node measurement harness, its frozen addenda and tests were also deleted later (decision D-R9, plan 261124-1026 phase 4g, done). There is nothing left to re-run, and I found no Rust replacement.

**Open: the missing point**

> Whether the re-measurement is still wanted, and if so in what form. (1) Harness: build a new one, restore the deleted Node one from history (at odds with the rule that Node files only shrink), do a one-off manual run, or close the row. (2) What to measure and the pass rule for 'stable': which CLIs, models, cells and receiver instruction version, on the hook path only or also the wake paths. (3) The budget for live model runs. Plan 261117-0831 (status draft) planned a successor set v7o on the Node harness; no v7o file is in the tree, and that plan cannot run as written now.

**Evidence**

> plans/backlog/p-irt4weqipe-mailbox-lane-re-measurement-has-no-owner.md:14 - the row names test/live/mailbox-behaviour.v7e/v7h/v7i/v7j-addendum.json and test/scripts/mailbox-behaviour-v7*.test.mjs as the sets to re-measure; line 18 asks to re-record them
> plans/261121-2110-component-authority-doors/reports/unit-261123-1952-p2a-result.md:69 - p-irt4weqipe owns the mailbox re-measurement that produces new frozen sets on the new bytes
> docs/platform/packaging-distribution/spec.md:919 - src/setup/agent-hooks.mjs is deleted, packages/distribution/rust/src/agent_hooks.rs is the one hook table, addenda v7e/v7h/v7i/v7j/v7k/v7m are retired, v7n kept as a record, p-irt4weqipe owns the re-measurement
> plans/261124-1026-harden-next-round/reports/phase-00-recount.md:215 - D-R9: frozen mailbox measurement harnesses are deleted; recorded measurements stay in history
> plans/261124-1026-harden-next-round/phase-04g-frozen-harnesses-and-twins.md:52 - step deletes the measurement modules, the fixture recorder, mailbox-live-confined and their tests and fixtures; plan.md:194 marks phase 4g done
> test/live/ and test/scripts/ - directory listings show no mailbox-behaviour file; test/live holds only mailbox-heads.live.mjs, which checks delivery and wake between live heads (lines 1-27), not model behaviour
> docs/platform/agent-mailbox/spec.md:811 - instruction version 3 was pre-registered on the hook path only; the wake paths are not run with it without a fresh owner budget
> plans/261117-0831-mail-frame-reword-remeasure/plan.md:4 - status draft; lines 68-74 plan v7o on the now deleted Node harness

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Mailbox is re-tested without the Node agent hook table once component-authority-doors deletes it, and fixed if it is unstable (mailbox, priority P2; owner decision 2026-11-23)
> 
> 
> # Why
> 
> `src/setup/agent-hooks.mjs` is a duplicate of `packages/distribution/rust/src/agent_hooks.rs` and will be deleted whatever the mailbox result is. The frozen mailbox experiment sets (`test/live/mailbox-behaviour.v7e/v7h/v7i/v7j-addendum.json`, `test/scripts/mailbox-behaviour-v7*.test.mjs`) hash that file, so the mailbox has to be measured again without it. If the result is stable, nothing more is needed; if not, the mailbox is fixed. That is mailbox work in its own right and does not gate the deletion.
> 
> # Done when
> 
> The mailbox behaviour experiments are re-run without the Node hook table and the frozen sets are re-recorded against the Rust table. A stable result closes the item; an unstable one opens a fix.
> 
> # Notes
> 
> Owner decision 2026-11-23: this does NOT block component-authority-doors phases 2a and 2b. Supersedes the first wording of this row, which treated it as their wait.

**Open point**

> Whether the re-measurement is still wanted, and if so in what form. (1) Harness: build a new one, restore the deleted Node one from history (at odds with the rule that Node files only shrink), do a one-off manual run, or close the row. (2) What to measure and the pass rule for 'stable': which CLIs, models, cells and receiver instruction version, on the hook path only or also the wake paths. (3) The budget for live model runs. Plan 261117-0831 (status draft) planned a successor set v7o on the Node harness; no v7o file is in the tree, and that plan cannot run as written now.

Source: p-irt4weqipe
