---
id: ds-cggu2xjz2o
title: "Discovery: A test run by an agent has a load cap and a disk floor, so it cannot fill the disk or starve the machine"
status: settled
source:
  - p-hpxdx4w2rf
created: 2026-12-24
case: wf-run-1798108964967-985befd3
---

# Discovery: A test run by an agent has a load cap and a disk floor, so it cannot fill the disk or starve the machine

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item states the three behaviours, where they live and what proves them. The test runner already has a by-name refusal path, memory-based concurrency sizing and a sibling watchdog to extend, and the release check's Node step reaches the same runner through `fgos coding test run`. No start floor, stop floor or load limit exists in the test door today. Key names, defaults and the load-to-jobs formula are left to planning.

## 4. Quyết định đã chốt

**D1**

> Scope is the test door scripts/run-tests.mjs (full, chosen and shard runs) and the release check's Node step that calls it; the release check's Rust step (`fgos coding test run --only rust`) does not call run-tests.mjs and is outside the item as written.

**D2**

> Extend scripts/lib/test-file-watchdog.mjs for the stop floor, as the item says; do not add a second watchdog.

**D3**

> The stop floor must end the whole run, not only one test file's process tree as the watchdog does today.

**D4**

> Planning must cover the release build and addon staging, which run before the watchdog starts.

**D5**

> New floors are new config keys for the test door, separate from supervisor.diskFreeFloorGb (worker/lead start gate) and cleanup.diskFreeFloorGb (build-target trim); defaults are chosen in planning.

**D6**

> Load limiting combines with the existing memory-based sizing and leaves an explicit --test-concurrency rule to be stated in the plan.

## Hand-off

**Outcome (the item as written)**

> A test run by an agent has a load cap and a disk floor, so it cannot fill the disk or starve the machine
> 
> 
> # Why
> 
> On 2026-12-11 a full `npm test` run in a worktree filled `/` to 100% and ran at load 8-13; a later triage needed the owner to free about 20 GiB by hand, and a fresh release build of the workspace cost about 5 GiB per target directory. Nothing in the test door refuses to start or stops a run when free space or load crosses a floor; the guard had to be a hand-written watchdog.
> 
> # Done when
> 
> `node scripts/run-tests.mjs` (and the release check that calls it) refuses to start below a configured free-space floor, stops the run below a lower floor, and limits parallel jobs by load; the floors are config keys in core/config-standard; one owning test proves each refusal.
> 
> # Notes
> 
> Related but different: p-sted27obso (budget of each head's cargo directory) and p-6sd4fslxv7 (landed worktrees stay on disk). This row is the run-time guard on the test door. Reuse the existing watchdog in scripts/lib/test-file-watchdog.mjs rather than adding a second one.

**Verify command**

> node scripts/run-tests.mjs test/scripts/run-tests.test.mjs && cargo test -p fgos-config

**Evidence**

> scripts/run-tests.mjs:890-897 - runSelectedTests already refuses by name before spawning; no free-space check is there
> scripts/run-tests.mjs:316-332 - sizeConcurrency sizes jobs from memory and cores only, not load
> scripts/run-tests.mjs:905-911 - an explicit --test-concurrency wins over the sized value
> scripts/run-tests.mjs:955-958 - the watchdog starts inside runSelectedTests
> scripts/run-tests.mjs:1241-1253 - queueAfterStaging stages and builds release artifacts before the suite and its watchdog
> scripts/lib/test-file-watchdog.mjs:258-283 - the watchdog polls and kills only overdue test-file trees; it reads no disk space
> .fgos/config.yaml:414 - the project's Node test runner is [node, scripts/run-tests.mjs]
> .fgos/config.yaml:470-490 - release checks run `fgos coding test run --only node` and `--only rust`
> core/config-standard/release.yaml:25-26 - release.gate.memoryPercent is the precedent for a test-run resource limit read through the host config door
> core/config-standard/supervisor.yaml:17-18 - supervisor.diskFreeFloorGb gates lead and worker starts only
> test/scripts/run-tests.test.mjs:12 - the existing test file already covers both the runner and the watchdog

Source: p-hpxdx4w2rf

discussion: settled
