---
id: ds-32m7nqqp3n
title: "Discovery: Trunk red: 20 Node tests fail in the release check on main (fgctl init/upgrade/repair, dev door, crash-idempotency e2e, stage-decompose e2e)"
status: settled
source:
  - p-4k7nx6y7yu
created: 2026-12-24
case: wf-run-1798106527569-e9c5abcf
---

# Discovery: Trunk red: 20 Node tests fail in the release check on main (fgctl init/upgrade/repair, dev door, crash-idempotency e2e, stage-decompose e2e)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row needs no code change. Plan 261224-1655-close-fixed-trunk-red-rows (draft, lane fast, commit af600c8c3e) already lists it for closing: all 5 Linux Node shards green on 5396002b31. That CI result was read from the plan, not re-checked here.

## 4. Quyết định đã chốt

**D1**

> Deliver this row through the existing plan 261224-1655-close-fixed-trunk-red-rows; open no second fix plan.

**D2**

> Take the full Node suite (the 5 CI shards, or npm test) as the proof. A release check runs only affected tests, so a green release is not by itself proof that the listed tests pass.

**D3**

> Note for the closer: 'a supervisor killed midway' (e2e 3) still appeared as not ok once in a lead check log on 2026-12-24 (c-2572, before commit 5396002b31) while that check's recorded failing list did not name it; if it recurs, it belongs in its own load-flaky row.

## Hand-off

**Outcome (the item as written)**

> Trunk red: 20 Node tests fail in the release check on main (fgctl init/upgrade/repair, dev door, crash-idempotency e2e, stage-decompose e2e)
> 
> 
> # Why
> 
> Release ticket c-38393-1797298643155 ended checks-failed, so the supervisor stopped releasing (help event f0169164d80e0e47). The failures sit in fgctl init, upgrade and repair tests, the dev-door test, e2e crash-idempotency and e2e stage-decompose.
> 
> # Done when
> 
> The release check on main passes these tests, or each failure is shown to also fail at an earlier commit and is owned by its own row.
> 
> # Notes
> 
> Log: .fgos/runtime/head-tickets/supervisor-forgent/c-38393-1797298643155.log. Possibly related to the frozen land door (p-w5meuxhkgy) and git-driver-io (p-gh6ihriifc); a shared cause is not yet proven. Related existing rows: p-5ltd7wkj7v (second fgctl init exits 2), p-asil2r35e4.
> 
> Second run, 2026-12-15, ticket c-3284250-1797309378551 at 7b452a5aa4: checks-failed with 7 failing Node tests, so the list has shrunk. fgctl init, upgrade, repair and e2e stage-decompose no longer fail.
> 
> - Timeouts (5s to 60s waits that ran out; two leads were running work on the machine): the iron-law sync-root test (event-store-lock-timeout, row p-rbkxhb3ke4), e2e crash-idempotency, e2e self-improve loop ("Rust host timed out after 5000ms"), the spawnWorker output-budget test, and two dev-door tests. Load as the cause is inferred, not proven by a quiet rerun.
> - Not a timeout: the convention-conformance test, 4 post-cutoff names (row p-zay2fvvqi4, down from 121).
> - The Rust checks did not run, because the recipe stops at the first failing check.
> 
> Evidence of 2026-12-16: the Node step passed in two release checks, c-694087-1797390298466 at 1c80e0b00f (all three checks green) and c-6588-1797396995396 at edbeb9d640 (only one Rust test red, row p-ln6kvsltgm). The supervisor therefore started a release run at 13:01, ticket c-3172643-1797400864163.
> 
> Evidence of 2026-12-18: release ticket c-3778282-1797600522381 at b29cf3b06f ended checks-failed after 12m28s, with 12 Node tests red: sync controller-death custody recovery, business-discussion on a detached HEAD, a supervisor killed midway (e2e 3), four fallback-chain pane cases (limit screen, idle omp wait, chain of three, mutating-gate commit from the fallback), the dev door with INIT_CWD (relative and absolute Cargo output), concurrent dev Cargo targets, the `fgos --help --json` manifest byte-identity, and decision-citation drift (row p-a35yslgjvu). Two leads were live on the machine. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-3778282-1797600522381.log; help event 8ab5bd094c0deba4. The supervisor stopped releasing.
> 
> Evidence of 2026-12-22: release check ticket c-29267-1797925645789 (branch of plan 261222-1351, base 457d6eb251) reported three Node tests red with origin `inherited`: "a supervisor killed midway" (e2e 3), "a pane that sits idle after omp gave up on a provider wait", and the generated mutation census test (row p-zzbn4x6idg owns the census one). The first two passed in the narrower rerun later in the same log, so load is likely but not proven. Log: .fgos/runtime/head-tickets/lead-forgent-261222-1351-keeper-ebab6/c-29267-1797925645789.log; help event ae0415a5fc654f06.

**Verify command**

> npm test

**Evidence**

> plans/261224-1655-close-fixed-trunk-red-rows/plan.md:49 - 'All 5 Linux Node shards green on 5396002b31 (CI run 51529985139)' recorded for p-4k7nx6y7yu
> git 5396002b31 (2026-12-24 13:48 +0700) - ancestor of HEAD
> .github/workflows/ci.yml:33 - job test-shard runs the full suite as 5 shards on Linux
> .fgos/runtime/head-tickets/supervisor-forgent/c-1939679-1798076194630.json:1 - release run on 2026-12-24 ended 'released'; its log shows 881 Node tests, 880 pass, 0 fail, 1 skipped (affected tests only)
> .fgos/runtime/head-tickets/supervisor-forgent/c-2187221-1798078759279.json:1 - later release run failed only on the Rust test fast_lane_lands_one_plan_commit_and_starts_one_lead_and_at_the_cap_writes_the_plan_ready, which is not in this row
> .fgos/runtime/head-tickets/lead-forgent-261223-2330-lead-v-9a60c/c-2572-1798079124971.json:1 - lead check on 2026-12-24 recorded one failing Node test, a door-row test with origin introduced on that branch
> test/run-supervisor/direct-crash-matrix.test.mjs:91 - the 'supervisor killed midway' test, 240s timeout

Source: p-4k7nx6y7yu

discussion: settled
