---
id: ds-kzmehkk7ru
title: "Discovery: Live proof: lands without the Iron Law, re-measure 80 first-parent commits"
status: settled
source:
  - p-cxqcfeuzog
created: 2026-12-24
case: wf-run-1798079406252-5dfd0c34
---

# Discovery: Live proof: lands without the Iron Law, re-measure 80 first-parent commits

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item is criterion 6 of the Iron Law plan: measure 80 first-parent commits of main on the activated release, record the share touching the former iron-law class and the share refused for it (expected 0), and read the hand-back notes of plans closed in that window. Releases v0.2.0-rc.46 to rc.52 carry bf94bbff0a, and 899 first-parent commits follow bf94bbff0a, so enough history very likely exists now.

## 4. Quyết định đã chốt

**D1**

> Method and scope come from criterion 6 and reports/measure-261218-1217-iron-law-before.md.

**D2**

> The window is the first 80 first-parent commits of main after the first activation of a release containing bf94bbff0a. The measurer records that start instant; .fgos/installation/activation.json holds only the current activation. If the instant cannot be recovered, the report says which start was used.

**D3**

> 'Merge consent asks unchanged' means the plan changed no consent behaviour: the iron-law class is still risk high and asks as any other high path, subject to the plan-footprint grant of plan 261218-1049. No numeric comparison with the earlier ask rate is required, since criterion 6 asks for none and that plan changed the rate.

**D4**

> 'Red-then-green lines of the six quality steps' means the failing and passing lines of D4 in hand-back notes, not one line pair per quality step.

**D5**

> Refusals are not recorded anywhere durable, so the refusal count is a search of transcripts under .fgos/assignments and .fgos/runtime, as in the before-measure.

## Hand-off

**Outcome (the item as written)**

> Live proof: lands without the Iron Law, re-measure 80 first-parent commits
> 
> 
> # Why
> 
> Plan 261218-1217-iron-law-refusal-from-facts landed (bf94bbff0a, D-ADR0096 (the Iron Law refusal leaves the land)). Its criterion 6 is provable only on the activated release.
> 
> # Done when
> 
> After a release carrying bf94bbff0a activates, the supervisor measures the next 80 first-parent commits on main (no iron-law-unacknowledged refusals, merge consent asks unchanged) and reads implement hand-back notes for the red-then-green lines of the six quality steps.
> 
> # Notes
> 
> Owner: supervisor. Source: plans/261218-1217-iron-law-refusal-from-facts/reports/lead-261218-1705-closing-report.md.

**Verify command**

> grep -q 'iron-law-unacknowledged' plans/261218-1217-iron-law-refusal-from-facts/reports/measure-*-iron-law-after.md

**Evidence**

> plans/261218-1217-iron-law-refusal-from-facts/plan.md:179 - criterion 6 [core][live-proof: supervisor] states the window, both shares and the hand-back reading
> plans/261218-1217-iron-law-refusal-from-facts/plan.md:129 - D4 puts the failing and passing lines in the hand-back note
> plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261218-1217-iron-law-before.md:5 - method: first-parent window, class paths, test-carrying rule, transcript search for refusals
> docs/platform/human-gate/spec.md:238 - at the land merge consent is the only gate and an iron-law class path asks as any other high path
> .fgos/config.yaml:541 - class iron-law is still defined with risk high
> plans/backlog/p-cxqcfeuzog-live-proof-lands-without-the-iron-law-re-measure-80-first-parent-commits.md:20 - the row's done-when

Source: p-cxqcfeuzog

discussion: settled
