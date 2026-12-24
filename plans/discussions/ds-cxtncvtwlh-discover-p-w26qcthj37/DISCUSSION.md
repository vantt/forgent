---
id: ds-cxtncvtwlh
title: "Discovery: The Git one-door census scan cannot run inside the seat sandbox, because the Git floor probe cannot write its verdict (git, priority medium; source: `plans/261117-1430-portfolio-driving-draft/reports/trial-261117-1705-solo-driving-trial.md`)"
status: open
source:
  - p-w26qcthj37
created: 2026-12-24
case: wf-run-1798144615769-001e870a
---

# Discovery: The Git one-door census scan cannot run inside the seat sandbox, because the Git floor probe cannot write its verdict (git, priority medium; source: `plans/261117-1430-portfolio-driving-draft/reports/trial-261117-1705-solo-driving-trial.md`)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row is partly out of date. The census file and `--write-census` were removed on 2026-12-24, so the scan now only computes and stores nothing; `node scripts/git-one-door-scan.mjs` ran in this confined read-only session and reported 0 undeclared sites, with `git-addon.mjs --check` printing no stale status. The floor-verdict cause was already addressed by tier-2 phase 8 according to the row's own note. What remains is a missing or stale addon stage where `.fgos` is not writable: publishGitAddon then fails with `git-addon-unavailable`. The seed check is a by-hand edit of a product `.rs` file followed by test/architecture.test.mjs, and that edit changes the addon source digest, so by code reading it makes the stage stale; this was not run live.

**Open: the missing point**

> Should a seat be able to restage the addon when `.fgos` is read-only, so that tests and the seed check run inside the seat after Rust edits? Or is the current standing rule final (a missing or stale stage runs in the closing gate on the host), so the row is narrowed to the scan and closed? The row's Done-when asks for the first, AGENTS.md states the second. If the first, the writable stage location and any new write grant still have to be chosen; row p-b5rkwpkq6i reserves an owner question on a writable in-cage stage for the case where stale stages are routine, and whether they are routine has not been measured.

**Evidence**

> docs/platform/git/spec.md:1190 - 2026-12-24 decision: the one-door census is computed when checked, `--write-census` removed (p-mvzxcjqlj2)
> scripts/git-one-door-scan.mjs:28-30 - usage is `[--json] [--root <dir>]`, nothing is persisted
> plans/backlog/p-w26qcthj37-the-git-one-door-census-scan-cannot-run-inside.md:24 - floor verdict fixed by tier-2 phase 8 (27116c1baa); open for the addon-staging remainder
> scripts/lib/git-addon-stage.mjs:228-238 (publishGitAddon) - mkdir failing with EROFS/EACCES throws git-addon-unavailable and asks for a restage from an unconfined session
> scripts/lib/git-addon-stage.mjs:65-77 (gitAddonSourceDigest) - digest covers every .rs/.toml/.json of every Cargo workspace member
> plans/261117-1524-windows-plain-path-fold/phase-04-integration.md:34 - seed check: add a line to a product .rs file, run the architecture test, confirm it fails, revert
> scripts/run-tests.mjs:374-378 - the test runner reuses or builds the staged addon before running tests
> AGENTS.md (A ready plan runs to done, Cleanup is fixed) - a confined head cannot write a linked worktree's stage; a test that finds it missing or stale runs in the closing gate on the host
> plans/backlog/p-b5rkwpkq6i-*.md:17 - live rerun in a confined head still proposed; owner question on a writable in-cage stage if stale stages are routine
> plans/261220-0011-head-grants-and-confinement-gaps/phase-04-confined-node-tests.md:14-15 - addon stage reuses a fresh staged addon inside a confined head since ad62ba4457

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The Git one-door census scan cannot run inside the seat sandbox, because the Git floor probe cannot write its verdict (git, priority medium; source: `plans/261117-1430-portfolio-driving-draft/reports/trial-261117-1705-solo-driving-trial.md`)
> 
> 
> # Why
> 
> On 2026-11-17 the solo seat of the pathfold integration phase could run neither `node scripts/git-one-door-scan.mjs --write-census` nor the seed check: the floor probe writes a machine-wide verdict (see `p-ez232qhrbo`), which the sandbox forbids. HARDEN ran both outside. Routed to the Git lane (`lead:OPC`), which owns `fgos-git` and the floor probe.
> 
> # Done when
> 
> The census scan and the seed check run to an end inside a seat sandbox; a live seat run or a test proves it.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> Plan 261203-0800 tier-2 phase 8 (27116c1baa) keeps one floor verdict per key and lets the probe run from a read-only state root; the census still cannot finish in a read-only seat sandbox because addon staging (.fgos/runtime/git-addon) fails first. Open for that remainder.

**Open point**

> Should a seat be able to restage the addon when `.fgos` is read-only, so that tests and the seed check run inside the seat after Rust edits? Or is the current standing rule final (a missing or stale stage runs in the closing gate on the host), so the row is narrowed to the scan and closed? The row's Done-when asks for the first, AGENTS.md states the second. If the first, the writable stage location and any new write grant still have to be chosen; row p-b5rkwpkq6i reserves an owner question on a writable in-cage stage for the case where stale stages are routine, and whether they are routine has not been measured.

Source: p-w26qcthj37
