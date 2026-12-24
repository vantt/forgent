---
id: ds-yneovhz7vg
title: "Discovery: Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render"
status: settled
source:
  - p-jt6lp4ce7f
created: 2026-12-24
case: wf-run-1798105324287-b3e5f9dd
---

# Discovery: Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both named tests have a plain pass criterion. The projection failure matches trunk red from a stale committed rules.json, regenerated on 2026-12-19; a second possible cause (a worktree-admin race) is inferred only and already sits in p-gh6ihriifc. The sync custody failure has no known cause: its release log is not in this checkout, and the file passes alone. Finding that cause is debugging work for planning, not a question for a person. A release recorded on 2026-12-24 suggests checks can pass again, but the node check selects affected tests only, so it does not prove these two ran.

## 4. Quyết định đã chốt

**D1**

> First measure on current main, in a linked worktree with a built addon; do not change code for a test that cannot be made to fail.

**D2**

> For the sync custody test, reproduce under release-check load and capture the failing assertion before any fix; its 15 s wait and 30 s test timeout are an unproven suspect. Do not weaken the custody assertions.

**D3**

> Do not redo the rules.json regeneration. The worktree-admin race belongs to p-gh6ihriifc.

**D4**

> p-elyifnn2my covers the same sync test (the unknown-rejection variant) and should be handled together with this item; p-6hf2iirsx5 is already merged into it.

## Hand-off

**Outcome (the item as written)**

> Release checks red on two node tests: sync controller-death custody and linked-worktree staged projection render
> 
> 
> # Why
> 
> fgos release run (ticket c-1713439-1797695153911, 2026-12-19) answered checks-failed: the node suite failed "sync: controller death retains custody and recovers immutable commit without replay" and "in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy". Releasing has stopped until trunk is green again.
> 
> # Done when
> 
> Both tests pass on main under fgos coding test run --only node, and fgos release run gets past its checks.
> 
> # Notes
> 
> Log: .fgos/runtime/head-tickets/supervisor-forgent/c-1713439-1797695153911.log. Raised as coordination-help 1eeff681215fd060.

**Verify command**

> node --test test/git/commit-parent-death.test.mjs test/setup/instruction-projections.test.mjs

**Evidence**

> test/git/commit-parent-death.test.mjs:19-24 - until() waits 15000 ms and each of the four custody variants has a 30000 ms timeout; Linux only
> test/git/commit-parent-death.test.mjs:57-63 - the test kills the controller, asserts custody is kept, then waits for Git to release it
> node --test --test-name-pattern='controller death' test/git/commit-parent-death.test.mjs on 2026-12-24 - 4 pass, 0 fail, about 9 s
> test/setup/instruction-projections.test.mjs:434-453 - the staged test compares staged AGENTS.md and rules.json with a fresh render and skips in the main checkout
> git log 24f7d553e4 (2026-12-19 23:34) - 'chore: regenerate the effective rules file'
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md:58 - the staged test also failed on branch point 0a9b55a09d because committed rules.json was stale
> packages/git/rust/src/driver.rs:793-795 - topology_on_disk fails the whole resolve if any worktree admin entry has no readable gitdir file
> plans/backlog/p-gh6ihriifc-...md:29-30 - the projection test failure under load is inferred from that code, not reproduced, and has a proposed fix
> plans/backlog/p-elyifnn2my-...md:14 - the sync unknown-rejection variant failed a release check on 2026-12-20
> packages/session-host/rust/src/release.rs:704-769 - the released commit is recorded only after checks, apply and probe succeed
> .fgos/runtime/release/state.json - released 8a5d07b227 (file written 2026-12-24 05:13)
> .fgos/config.yaml:469 - the release check runs only the tests a change can affect since the last release

Source: p-jt6lp4ce7f

discussion: settled
