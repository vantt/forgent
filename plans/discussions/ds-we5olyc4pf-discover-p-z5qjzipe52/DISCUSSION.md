---
id: ds-we5olyc4pf
title: "Discovery: No GitHub release has published since v0.2.0-rc.21: the Release workflow failed for nine tags in a row, rc.22 to rc.30"
status: settled
source:
  - p-z5qjzipe52
created: 2026-12-24
case: wf-run-1798107781224-e312e821
---

# Discovery: No GitHub release has published since v0.2.0-rc.21: the Release workflow failed for nine tags in a row, rc.22 to rc.30

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Repository records of 2026-12-24 say rc.48, rc.49, rc.52 and rc.53 are GitHub releases and rc.52's Release run was green, so the first half of 'Done when' needs no further change (not re-checked live: gh needed an approval this worker could not get). The second half is not met: release.yml has no failure report, and no scheduler job or code under apps/ or packages/ that was searched reads GitHub Actions runs. The goal is explicit and the existing doors can carry it, so no product decision is open.

## 4. Quyết định đã chốt

**D1**

> Remaining scope is the second half only: a tag whose Release run fails is reported to a head without anybody looking. The Windows and macOS job failures listed in the item are handled by their own rows.

**D2**

> Proposed for planning, not locked: a project row in scheduler.jobs of .fgos/config.yaml (not a built-in row, because the Release workflow is this repository's) runs a script that reads release.yml runs and raises 'fgos supervisor raise --kind coordination-help' once per failed tag.

**D3**

> Planning should also treat a tag that has no published release after a time limit as a failure, so a cancelled or never-started run is not silent. rc.53 was red at publish because no macOS runner started.

**D4**

> Planning must check whether the .fgos/config.yaml edit needs the owner's one approval as a protected config change, and that the scheduler's machine has GitHub read access.

## Hand-off

**Outcome (the item as written)**

> No GitHub release has published since v0.2.0-rc.21: the Release workflow failed for nine tags in a row, rc.22 to rc.30
> 
> 
> # Why
> 
> gh release list on 2026-12-15 shows v0.2.0-rc.21 (2026-12-10) as the newest release, while tags rc.22 to rc.30 exist and the Release workflow run of each ended failure. In run 49489236915 (rc.30) the publish job was skipped. A project that installs fgOS from GitHub therefore stays on rc.21, and nothing reported it: the fix of each new rc is believed shipped when only this machine activates it.
> 
> # Done when
> 
> The Release workflow of a new tag ends success and the release is listed on GitHub, and a tag whose Release run fails is reported to a head without anybody looking.
> 
> # Notes
> 
> Failed jobs of rc.30: assets (x86_64-pc-windows-msvc), step External consumer proof, row p-n7d7akmonw (P2, also red on rc.22, rc.26 and rc.29); cross-os macos-latest, 44 tests of the fgos bin, row p-6vo5qjaaks; cross-os windows-latest, the fgos test binary does not compile (E0433 cannot find unix in os, E0599 Permissions::from_mode), related row p-nmhwjv5ymw; test shard 4/5, the config comment test, its own row. Only rc.22, rc.26, rc.29 and rc.30 were opened job by job. Which failed jobs actually gate publish was not checked in the workflow file.

**Verify command**

> node --test test/scripts/report-failed-release-runs.test.mjs

**Evidence**

> plans/261224-1655-close-fixed-trunk-red-rows/plan.md:74 - rc.48, rc.49, rc.52 and rc.53 are on GitHub releases
> plans/261224-1655-close-fixed-trunk-red-rows/plan.md:75 - rc.52 release run 50890181702 green; rc.53 run red at publish (no macOS runner)
> plans/261017-1313-fgos-platform-program-board/log.md:29 - every Windows job was green in the rc.52 Release run and a red Windows job now refuses a release
> .github/workflows/release.yml:58 - publish runs unless cancelled and refuses unless every other job is 'success'; it has no step that reports a failure
> core/config-standard/scheduler.yaml:8 - the built-in jobs are presence, mailbox-sync, account-probe, detect, keep and cleanup-digest; none reads CI
> packages/scheduler/contracts/job-table.v1.json:5 - a project adds rows under scheduler.jobs in .fgos/config.yaml
> apps/fgos/src/wiring/scheduler.rs:198 - only an argv[0] of 'fgos' is rewritten, so a row can start another program
> packages/session-host/contracts/head-permissions.v1.json:33 - supervisor raise --kind coordination-help is an allowed door

Source: p-z5qjzipe52

discussion: settled
