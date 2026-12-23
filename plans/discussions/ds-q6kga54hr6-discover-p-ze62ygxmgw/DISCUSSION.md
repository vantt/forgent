---
id: ds-q6kga54hr6
title: "Discovery: Three branches hold finished documents that never reached main, and 88 branches count as unmerged although most are not (git, priority medium; source: owner via Miu, 2026-11-21)"
status: open
source:
  - p-ze62ygxmgw
created: 2026-12-23
case: wf-run-1798049060570-bcb3261b
---

# Discovery: Three branches hold finished documents that never reached main, and 88 branches count as unmerged although most are not (git, priority medium; source: owner via Miu, 2026-11-21)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item as written is stale. The three documents landed in 7127547187 (2026-11-21) together with a table of the 88 branches, 46 branches were then approved and deleted, and no branch from that set shows as unmerged today. A different set of 85 unmerged refs exists now (14 local, 71 origin).

**Open: the missing point**

> Which scope is left: (A, recommended) close the row on the existing evidence through a thin plan that records it, treating the 2026-11-21 set of 88 as the whole scope and leaving today's branches to other work; or (B) redo the verdict table and group-by-group deletion approval over today's unmerged refs. 'Done when' says 'every unmerged branch' and the item does not say whether that means the 2026-11-21 snapshot or the current set. Also not found: a record of owner approval for removing the branches kept after the first 46 (the search covered plans/reports, the program board and archive/ only partly, and did not cover the .fgos event store).

**Evidence**

> plans/backlog/p-ze62ygxmgw-three-branches-hold-finished-documents-that.md:18 - Done when: three documents on main, a table of every unmerged branch, owner approves deletion by group, only the approved group is deleted
> plans/reports/review-261121-1011-unmerged-branch-verdicts.md:101-104 - the three named branches are 'real work to land'; commit 7127547187 added their three documents (plan 261117-0831 and two research reports) and this table to main
> plans/reports/review-261121-1011-unmerged-branch-verdicts.md:121-128 - counts for all 88 branches: 73 on main, 6 superseded, 4 to land, 1 keep, 4 live lanes
> plans/reports/secretary-261121-1445-miu-restart-handoff.md:18 - 46 branches approved and deleted; 28 group A branches and groups B-E kept; never delete one the owner has not approved by group
> git for-each-ref --no-merged=main refs/heads refs/remotes (2026-12-24) - 14 local and 71 origin refs, none of them a branch from the 88
> archive/branch-records-261211/README.md:3 - a later cleanup on 2026-12-11 carried records before deleting branches; commit 61b282f415 and tag archive/harden-t2-p08-census-slices keep the old content reachable

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Three branches hold finished documents that never reached main, and 88 branches count as unmerged although most are not (git, priority medium; source: owner via Miu, 2026-11-21)
> 
> 
> # Why
> 
> Documents missing on main: `research/rust-verb-migration` (assessment of moving the legacy-cli verbs to the Rust host), `research/three-layer-vision-gap` (how far the code reaches the Execution, Workflow and Domain layers), `mail/frame-reword-remeasure-plan` (three mailbox plan files). Bring each onto main through the land door, as docs. Of the 88 branches `git branch --no-merged` lists, 46 carry no patch that main lacks and 25 more carry commits whose subjects are on main; the rest need a verdict per branch: `execution-read-door/parity-runner` (43 files, 9 absent on main), `harden/t2-p08-census-slices`, `cook/zombie-land`, `mail/live-confined-zombie`, `work/es-ab-head`, `opc/scan-lows`, `backup/main-checkout-20261118`, `shape/work-data-model`; live lanes (`doors/p03`, `s6/p19c-*`) are left alone. The owner decided 2026-11-21: keep every branch, delete nothing until each group is reviewed; the branches cost almost no disk, so there is no hurry.
> 
> # Done when
> 
> The three documents are on main; a table lists every unmerged branch with one verdict (already on main, superseded with the commit that replaced it, real work to land, keep) and its evidence; the owner approves deletion by group, and only the approved group is deleted.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Which scope is left: (A, recommended) close the row on the existing evidence through a thin plan that records it, treating the 2026-11-21 set of 88 as the whole scope and leaving today's branches to other work; or (B) redo the verdict table and group-by-group deletion approval over today's unmerged refs. 'Done when' says 'every unmerged branch' and the item does not say whether that means the 2026-11-21 snapshot or the current set. Also not found: a record of owner approval for removing the branches kept after the first 46 (the search covered plans/reports, the program board and archive/ only partly, and did not cover the .fgos event store).

Source: p-ze62ygxmgw
