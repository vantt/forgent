---
id: ds-zbjubqquiy
title: "Discovery: Trunk red at release: two landed backlog rows break the decision citation check, and the codex writer-id pane test times out"
status: settled
source:
  - p-uwktdgeseo
created: 2026-12-24
case: wf-run-1798105911955-34812593
---

# Discovery: Trunk red at release: two landed backlog rows break the decision citation check, and the codex writer-id pane test times out

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The two citation findings the item names no longer appear. The remaining change is test-only: give the codex writer-id test an attempt limit that survives a loaded release check, by dropping its 20 s override so it takes the harness default of 60 s. That the override causes the timeout is an inference from the code, not reproduced. If the test still times out after that, the item's own alternative applies: a named row owns the flake.

## 4. Quyết định đã chốt

**D1**

> Do not edit the two backlog rows again: the checker reports nothing for them.

**D2**

> Fix the codex test's attempt limit instead of only filing a flake row; keep every assertion.

## Hand-off

**Outcome (the item as written)**

> Trunk red at release: two landed backlog rows break the decision citation check, and the codex writer-id pane test times out
> 
> 
> # Why
> 
> fgos release run ticket c-3365082-1797752645181 (2026-12-20) ended checks-failed, so no release can ship. (1) test/scripts/check-decision-citation-drift.test.mjs:485 finds 2 new citations: plans/backlog/p-e6l64hhbvn-*.md:16 cites a decision id that is local to another CONTEXT.md, and plans/backlog/p-wffrf4225r-*.md:14 cites an ADR id with no one-line gloss. (2) The test "codex gets the attempt writer id as an explicit setting of its argv, the other CLIs inherit the environment" timed out after 60000 ms waiting for the brief typed at the pane. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-3365082-1797752645181.log.
> 
> # Done when
> 
> node scripts/check-decision-citation-drift.mjs reports no new finding on main, the codex writer-id test passes or its flakiness is owned by a named row, and a release run gets past checks.
> 
> # Notes
> 
> Raised by the supervisor as coordination-help a6e4ee9b248b3f9e. Releasing is stopped until this is handled. The citation fix is a prose edit of the two rows, which is the secretary route.

**Verify command**

> node scripts/run-tests.mjs test/run-supervisor/terminal-cutover.test.mjs && node scripts/check-decision-citation-drift.mjs

**Evidence**

> test/run-supervisor/terminal-cutover.test.mjs:89 - the codex test starts the controller with timeoutMs 20000, then waits for the typed brief
> test/run-supervisor/support/terminal-harness.mjs:137 - the default attempt limit is 60000 ms; line 22 makes the test-side wait 60000 ms
> .fgos/runtime/head-tickets/supervisor-forgent/c-3365082-1797752645181.log:3806 - timed out after 60000 ms waiting for the brief typed at the pane, under test concurrency 23
> .fgos/runtime/head-tickets/supervisor-forgent/c-3365082-1797752645181.log:9741 - the same test passed when rerun alone
> .fgos/runtime/head-tickets/lead-forgent-261205-1653-stabil-262cf/c-34870-1796614913990.log - an earlier release check shows the same timeout of this test
> scripts/check-decision-citation-drift.mjs:246 - the checker reads plans/backlog from disk; its run on 2026-12-24 reported nothing for p-e6l64hhbvn or p-wffrf4225r (the latter now sits in plans/backlog-archive)
> git tags v0.2.0-rc.50 to rc.53 are dated after the failed run, from which it is inferred that a release has since got past checks

Source: p-uwktdgeseo

discussion: settled
