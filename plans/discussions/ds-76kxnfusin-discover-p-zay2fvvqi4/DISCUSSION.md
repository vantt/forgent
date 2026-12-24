---
id: ds-76kxnfusin
title: "Discovery: convention-conformance test is red: 121 post-cutoff naming violations"
status: settled
source:
  - p-zay2fvvqi4
created: 2026-12-24
case: wf-run-1798097104830-4ffb6606
---

# Discovery: convention-conformance test is red: 121 post-cutoff naming violations

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The red described by the item is already addressed by commit e915c82402 (legacy backlog names accepted in plans/backlog-archive). The Convention host now reports 93 violations, all under plans/reports, none blocking and none in backlog-archive. Comparing with each cutoff tree gives 91 pre-cutoff and 2 post-cutoff; both of the 2 are untracked local files in the main checkout, so a clean checkout of main should have 0 post-cutoff. No rename or rule change is needed. The test itself was not seen green: the git addon is unavailable in the worker sandbox.

## 4. Quyết định đã chốt

**D1**

> Make no further repository change for this item; record e915c82402 as the reason the archive names no longer count.

**D2**

> Confirm with the test in a clean checkout of main that has the git addon, then close the item through its plan.

**D3**

> Leave the two untracked plans/reports files alone; they are not part of main. Until their owner renames them, the test would stay red in the main checkout itself.

## Hand-off

**Outcome (the item as written)**

> convention-conformance test is red: 121 post-cutoff naming violations
> 
> 
> # Why
> 
> Trunk red reported 2026-12-14 by plan 261213-0816-stop-self-congestion: test/scripts/convention-conformance.test.mjs 'this repository has no blocking convention violation and no post-cutoff naming violation' fails (119 pre-cutoff, 121 post-cutoff; examples under plans/backlog-archive/STR*). Seen in gates c-1902-1797221629393 and c-11032-1797225387160; every node closing gate shows it as trunk red.
> 
> # Done when
> 
> The convention-conformance test passes on main, by renaming the violating paths or by correcting the cutoff rule, with the reason recorded.
> 
> # Notes
> 
> Not caused by stop-self-congestion; no plan owns it yet.

**Verify command**

> node --test test/scripts/convention-conformance.test.mjs

**Evidence**

> packages/convention/contracts/convention.rules.v1.json:215 - backlog rule roots include plans/backlog-archive/, with compatibility legacy-backlog-name at line 219 and posture warn
> git log - e915c82402 2026-12-14 11:36:31 'fix(convention): accept legacy backlog names kept in plans/backlog-archive'
> fgos host convention check --all (read through scripts/lib/host-bin.mjs) - 93 violations, all pattern-mismatch under plans/reports, 0 under plans/backlog-archive, none with posture block
> git ls-tree at each rule cutoff - 91 pre-cutoff, 2 post-cutoff: plans/reports/agent-261216-linux-addon-reproducible.md and plans/reports/agent-261216-linux-first-rc-publish.md
> git status --porcelain --ignored - both of those files are untracked (??)
> test/scripts/convention-conformance.test.mjs:200 - the repository wiring test; in this sandbox it fails with git-addon-unavailable before judging any name

Source: p-zay2fvvqi4

discussion: settled
