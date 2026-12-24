---
id: ds-mwhaxte35z
title: "Discovery: The Git one-door census scan cannot run inside the seat sandbox, because the Git floor probe cannot write its verdict (git, priority medium; source: `plans/261117-1430-portfolio-driving-draft/reports/trial-261117-1705-solo-driving-trial.md`)"
status: settled
source:
  - p-w26qcthj37
created: 2026-12-24
case: wf-run-1798144499993-44d61cb7
---

# Discovery: The Git one-door census scan cannot run inside the seat sandbox, because the Git floor probe cannot write its verdict (git, priority medium; source: `plans/261117-1430-portfolio-driving-draft/reports/trial-261117-1705-solo-driving-trial.md`)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The scan now runs to the end in a read-only seat with a fresh staged addon. The --write-census part of the item no longer exists. What is left: when the checkout's stage is missing or stale (likely in a linked worktree), the scan and the architecture check need a build that writes under .fgos, which a cage mounts read-only.

## 4. Quyết định đã chốt

**D1**

> Scope the work to the missing or stale addon stage; --write-census and the tracked census file were removed by d4f6a66f74.

**D2**

> The mechanism (host pre-stage before the seat, or a seat path that needs no writable checkout stage) is a planning choice; a host pre-stage alone would not cover a seat that edits Rust sources.

**D3**

> Proof must be a test or live seat run that starts without a fresh stage; a run with a fresh stage already passes. Kind bug, risk standard.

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

**Verify command**

> node scripts/git-one-door-scan.mjs && node scripts/run-tests.mjs test/setup/git-mutation-census.test.mjs test/architecture.test.mjs

**Evidence**

> scripts/git-one-door-scan.mjs:37-38 - nothing is persisted; the answer is computed from the checkout
> scripts/git-one-door-scan.mjs:2747-2749 - the script lists files through inspectRepo, so it needs the addon
> scripts/lib/git-ports.mjs:90-96 - with no shipped addon it calls ensureGitAddon
> scripts/lib/git-addon-stage.mjs:73-77 - the stage lives under the checkout's .fgos/runtime/git-addon, one per checkout
> scripts/lib/git-addon-stage.mjs:209-218 - a missing or stale stage that cannot be written fails with git-addon-unavailable (read from code, not reproduced)
> live run in this read-only seat - node scripts/git-one-door-scan.mjs ended with 0 undeclared sites
> live run in this read-only seat - census test and architecture test under plain node --test: 82 of 83 passed; the failure at test/architecture.test.mjs:601 is git-addon-not-shipped because no runner staged the addon
> scripts/run-tests.mjs:377 - the repository's test runner reuses or builds the staged addon
> plans/261117-1524-windows-plain-path-fold/phase-04-integration.md:34 - the hand-run seed check (inferred to be the one the item names)
> commit d4f6a66f74 - removed --write-census and packages/git/contracts/mutation-census.v1.json

Source: p-w26qcthj37

discussion: settled
