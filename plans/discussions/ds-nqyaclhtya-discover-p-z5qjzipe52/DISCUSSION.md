---
id: ds-nqyaclhtya
title: "Discovery: No GitHub release has published since v0.2.0-rc.21: the Release workflow failed for nine tags in a row, rc.22 to rc.30"
status: settled
source:
  - p-z5qjzipe52
created: 2026-12-24
case: wf-run-1798107714073-99d2ed99
---

# Discovery: No GitHub release has published since v0.2.0-rc.21: the Release workflow failed for nine tags in a row, rc.22 to rc.30

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item can be planned and is partly overtaken. Repository records say the rc.52 Release run ended success and rc.48, rc.49, rc.52 and rc.53 are GitHub releases (not re-checked on GitHub). The unmet part is that a tag whose Release run fails must reach a head without anybody looking; no code found in the repository reads tag Release runs.

## 4. Quyết định đã chốt

**D1**

> Treat the first half of Done when (a new tag's Release run succeeds and the release is listed) as met by the rc.52 record; planning confirms it once with gh. The failed Windows and macOS jobs named in Notes belong to rows the roll-up plan records as green.

**D2**

> The remaining scope is detection and report of a failed tag Release run. The publish gate stays as it is.

**D3**

> Reuse the existing doors: a scheduler job pulses the check and a failure is raised as a coordination-help supervision event. Prefer a project row in scheduler.jobs for this repository over a new built-in product mechanism.

**D4**

> The check must remember which runs it already reported, because a coordination event id includes the raise instant and a repeated raise would be a new event.

**D5**

> p-ch3ylgdvwj covers red CI runs on main, not tag Release runs; planning should share the GitHub-reading code with it and not build two.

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

> node --test test/scripts/release-run-report.test.mjs test/scripts/release-packaging.test.mjs

**Evidence**

> plans/261224-1655-close-fixed-trunk-red-rows/plan.md:74 - rc.48, rc.49, rc.52 and rc.53 are on GitHub releases
> plans/261224-1655-close-fixed-trunk-red-rows/plan.md:75 - rc.52 release run 50890181702 green; the rc.53 run is red at publish for a different cause (no macOS runner)
> .github/workflows/release.yml:5 - the Release workflow runs on v* tag pushes
> .github/workflows/release.yml:74 - publish refuses unless every other job of the run is success, so any red job blocks the release
> .github/workflows/release.yml:192 - the workflow ends at gh release create; it has no step that reports a failed run
> core/config-standard/scheduler.yaml:6 - a project can add its own rows to the scheduler job table
> packages/supervision/rust/src/queue.rs:36 - coordination-help is one of the kinds a caller may raise
> packages/supervision/rust/src/queue.rs:127 - the event id is derived from kind, subject and timestamp
> plans/backlog/p-ch3ylgdvwj-trunk-red-is-detected-and-owned-a-trunk-verifier-runs-after-code-lands-and-a-red-github-ci-run-on-main-is-raised-instead-of-staying-silent.md:20 - that row raises a failed GitHub CI run on main only

Source: p-z5qjzipe52

discussion: settled
