---
id: ds-rebubq4bbz
title: "Discovery: Runner items: fanout cannot run outside the fgOS checkout, step/discover/plan Unit templates move into composer units, and fgos-runner use is measured (core/platform; source: owner via the agent-start-door shaper, 2026-11-22 19:45)"
status: settled
source:
  - p-gd3rm7rbvw
created: 2026-12-25
case: wf-run-1798163176651-078214fc
---

# Discovery: Runner items: fanout cannot run outside the fgOS checkout, step/discover/plan Unit templates move into composer units, and fgos-runner use is measured (core/platform; source: owner via the agent-start-door shaper, 2026-11-22 19:45)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> All three parts are overtaken. Part 1: the fgos-fanout skill and fanout-batch.mjs are removed, and parallel units run through the native `fgos workflow start --units`, whose tests run it in a fresh temporary project. Part 2: src/ no longer exists, so the Node objective templates, work-compat buildPrompt and the discover/plan steps are gone; the Node-to-composer equivalence has nothing left to compare. Part 3: fgos-runner was deleted by phase 05d without a use measurement or a runner-specific owner question that I found, so there is no shipped entry left to retire. Remaining work is only to close the row through a thin plan that cites it and states this.

## 4. Quyết định đã chốt

**D1**

> Build nothing for parts 1 and 2; they are satisfied by deletion and the native units door.

**D2**

> Part 3 is moot: the retirement already happened under D-R2 (decision 78, delete Work). The closing record must say that no use measurement was found, not claim that one was made.

**D3**

> Stale references to src/runner prompt templates in docs/platform/runner/spec.md are outside this row and are reported as discovered work.

## Hand-off

**Outcome (the item as written)**

> Runner items: fanout cannot run outside the fgOS checkout, step/discover/plan Unit templates move into composer units, and fgos-runner use is measured (core/platform; source: owner via the agent-start-door shaper, 2026-11-22 19:45)
> 
> 
> # Why
> 
> Owner decision 2026-11-22 19:45, three parts.
> 
> 1. The `fgos-fanout` skill runs `node src/runner/fanout-batch.mjs`, a path that exists only in the fgOS checkout, so fanout cannot run in any other project. This breaks mission #1 (fgOS serves other projects). Move the fanout batch onto `fgos workflow start --units`. Do this now, in parallel with Agent Start Context slice 0, since they share no files.
> 2. The operation step of `fgos step`, `discover` and `plan` creates its Unit through the same function `fgos run --unit` uses. Its objective templates (work-compat `buildPrompt`, `src/runner/prompt-templates`) move into composer units, after Agent Start Context slice 1.
> 3. Measure the use of `fgos-runner`. Retiring a shipped entry is an owner decision with that evidence.
> 
> # Done when
> 
> Part 1: fanout runs from an installed fgOS in a project that is not the fgOS checkout, through the workflow door, with one owning test. Part 2: the Node templates are gone and the composer produces the same Units. Part 3: a use measurement exists and any retirement is put to the owner as a decision question.
> 
> # Notes
> 
> Seed: `plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md`, row P14, section 5 at 19:55 and 20:00, hand-off block "Order with the runner item". Relayed by that discussion's shaper; the secretary has not read the owner's words directly. Part 1 first, as its own plan lane.

**Verify command**

> test ! -e src/runner && test ! -e bin/fgos-runner.mjs && test ! -e core/skills/fgos-fanout && cargo test -p fgos --test all workflow_verbs::a_units_start && node --test test/docs/run-doors-doctrine.test.mjs

**Evidence**

> CHANGELOG.md:293 - region lists the removals: fgos-runner Work loop, fgos-fanout skill, fgos discover and fgos plan
> plans/261124-1026-harden-next-round/plan.md:205 - phase 5d (runner engine and fgos-fanout deleted) is done
> plans/261124-1026-harden-next-round/phase-05d-runner-engine-and-take-pick.md:88 - fgos-fanout was retired rather than moved onto native doors
> plans/261124-1026-harden-next-round/reports/phase-00-recount.md:208 - D-R2, decision 78: delete Work, port none of it
> core/skills/fgos-run/SKILL.md:40 - several tasks run through `fgos workflow start --units`
> apps/fgos/tests/workflow_verbs.rs:1910 - owning test of a units start; Project::new at line 98 builds a fresh temporary project, not the checkout
> plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md:42 - the owner's order of the three parts, written before the deletions

Source: p-gd3rm7rbvw

discussion: settled
