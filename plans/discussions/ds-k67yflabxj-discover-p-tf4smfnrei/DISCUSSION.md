---
id: ds-k67yflabxj
title: "Discovery: LTTO AC9: the land checks that the verified tree equals the landed tree"
status: open
source:
  - p-tf4smfnrei
created: 2026-12-24
case: wf-run-1798078074122-68f2ddac
---

# Discovery: LTTO AC9: the land checks that the verified tree equals the landed tree

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The verification record now exists (fgos coding verify, filed by the branch HEAD tree), and the tree to compare is the branch tip's, not the merged candidate. But because records are filed by tree, a changed tree just has no record, so the refusal only works if land refuses a branch with no passing record. That makes verification mandatory at land, against the current 'land trusts its caller' contract, and no decision says for which lands.

**Open: the missing point**

> Which lands must carry a passing verification record for the branch tip's tree, and what land does when there is none. Options for shaping: (A, recommended) branch lands of changes the coding domain verifies require it, while --paths lands, discussion branches and projects without coding verification are exempt; cost: a domain-declared way for land to read the record, and confined leads must be able to record it first. (B) every branch land requires it; blocks discussion and non-code branches. (C) refuse only when the caller names a verified tree that differs from the tip; catches nothing when none is named.

**Evidence**

> plans/backlog/p-tf4smfnrei-ltto-ac9-the-land-checks-that-the-verified-tree-equals-the-landed-tree.md - Done when: refuse by name when the tree hash recorded at verification differs from the tree about to land; says nothing of a missing record or which lands
> domains/coding/rust/src/verify.rs:129 - the recorded tree is that of the verified worktree's HEAD
> domains/coding/rust/src/verify.rs:193 - evidence is filed under .fgos/runtime/coding/verify/<tree>/, so a changed tree has no record rather than a differing one
> plans/261215-1220-land-trunk-transaction-only/plan.md:210 - Q4 deferred the check: it needs a record format and a writer land would read; wording is 'a tree that differs from the tip the closing gate checked'
> plans/261215-1327-coding-pack-test-and-verify/plan.md:294 - AC10 leaves land checking verify evidence against the landed tree as a follow-up
> packages/land/rust/src/land.rs:1766 - the landed candidate is a merge of the branch onto the current target, so it need not equal any verified tree
> packages/land/rust/src/land.rs:1886 - land's own evidence is the candidate alone; it reads no verification record
> docs/platform/land/spec.md:43 - 'A land trusts its caller's verification'; line 60 puts verification under must-not-own
> plans/261223-2330-lead-verify-ticket/plan.md:42 - a confined lead recording verify evidence is a separate plan

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> LTTO AC9: the land checks that the verified tree equals the landed tree
> 
> 
> # Why
> 
> AC9 of land-trunk-transaction-only was marked debt-ok: the land no longer verifies, so nothing proves the tree the domain verified is the tree that lands.
> 
> # Done when
> 
> A land refuses by name when the tree hash recorded at verification differs from the tree it is about to land; a test proves the refusal.
> 
> # Notes
> 
> Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.

**Open point**

> Which lands must carry a passing verification record for the branch tip's tree, and what land does when there is none. Options for shaping: (A, recommended) branch lands of changes the coding domain verifies require it, while --paths lands, discussion branches and projects without coding verification are exempt; cost: a domain-declared way for land to read the record, and confined leads must be able to record it first. (B) every branch land requires it; blocks discussion and non-code branches. (C) refuse only when the caller names a verified tree that differs from the tip; catches nothing when none is named.

Source: p-tf4smfnrei
