---
id: ds-q6kga54hr6
title: "Discovery: Three branches hold finished documents that never reached main, and 88 branches count as unmerged although most are not (git, priority medium; source: owner via Miu, 2026-11-21)"
status: open
source:
  - p-ze62ygxmgw
created: 2026-12-23
case: wf-run-1798049060570-bcb3261b
---

discussion: open

## Hand-off

- **Outcome:** the 41 branches left from the 2026-11-21 review of 88 no longer exist as branches on fg-server2, and nothing they hold is lost: each tip stays reachable from an `archive/` tag on origin. Row `p-ze62ygxmgw` then closes with its evidence.
- **Constraints:**
  - Tag first, push, prove the tag is on origin at the exact tip, and only then delete. A branch whose tip differs from the tip recorded in section 6 is skipped and named.
  - Delete through the existing door, `fgos worktree remove --branch <name> --delivered-to <archive tag>`, which checks the tip and deletes only that tip. No raw `git branch -D`.
  - Only the groups the owner approves.
- **Non-goals:** the 93 newer unmerged branches (no open row yet, see S8); remote branches; branches on other machines; a new verb or a wider head permission; landing code from any of the 41.
- **Acceptance criteria:**
  1. [core] The three named documents are on main. Already true: commit `7127547187`.
  2. [core] The verdict table covers all 88 branches. Already true: `plans/reports/review-261121-1011-unmerged-branch-verdicts.md`; the plan adds the 2026-12-24 update of section 6 to its report.
  3. [core] For every approved branch, `git ls-remote --tags origin` shows an `archive/` tag at the tip recorded in section 6, checked before the delete.
  4. [core] No approved branch remains in `git for-each-ref refs/heads` on fg-server2, and no other branch was deleted by this work.
- **Host step:** no head may run the delete with a tag as its target (`fgos can-i` answers `deny` for lead, supervisor and secretary; checked 2026-12-24). The planner writes one script that does tag, push, check and delete. The owner runs it once on fg-server2 in `/home/vantt/projects/forgent`.
- **Open points that block only part:** none.
- **Source ids:** `p-ze62ygxmgw` (this work), `p-s2x6ejt575` (its target file is gone, see S6).

# Discovery: three branches with finished documents, and 88 branches counted as unmerged

## 1. Trạng thái hiện tại

Round 1, 2026-12-24. The documents and the table are done. Discovery said none of the 88 branches is left; that is wrong for this machine. 47 are gone and 41 remain as local branches on fg-server2, with no copy on origin. What is left is the owner's approval by group and the delete. The approval question is the only thing open.

## 2. Mục tiêu & đề bài

On 2026-11-21 three branches held finished documents missing from main, and 88 branches counted as unmerged although most of their content was on main. The owner ordered: keep everything, and delete only after each group is reviewed and approved. The documents landed the same day with a verdict for each branch, and 46 branches were approved and deleted. The rest were kept because their evidence was weaker or their work was still running. A month later the running work has finished, so the remaining groups can be decided together.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| S1 | Are the three documents on main? | **Yes** | `7127547187` is an ancestor of main; all five files are present |
| S2 | How many of the 88 remain? | **41 on fg-server2; other machines not checked** | `git for-each-ref` against the table; none on origin (`git ls-remote`), none in a worktree, none moved since the review |
| S3 | Why did discovery find none? | **Likely another machine** | Local branches differ by machine. Its count of 14 local branches does not match the 134 here. Not confirmed. |
| S4 | Scope: the 88 or today's branches? | **The 88 (D1)** | The item names the 88. The 93 newer ones are separate work (S8). |
| S5 | Are the former live lanes finished? | **Yes** | Plans `261118-1341-s6a-execution-tier-rust` and `261120-0625-work-data-model` are `done`. `s6/p19c-win` has no patch main lacks. `s6/p19c-run` (5 patches) and `work-data-model/p03b` (1 test) do; that main replaced them was not checked patch by patch. |
| S6 | Is `mail/live-confined-zombie` still work to land? | **No** | It fixes `scripts/lib/mailbox-live-confined.mjs`, deleted from main by `657a0d8d2a` (2026-12-15). Row `p-s2x6ejt575` asks to land it and can no longer be done as written. |
| S7 | Is a delete reversible? | **Yes, with a tag first** | The tag keeps the commits; `git branch <name> <tag>` restores the branch. Two of the 41 already have a tag on origin at their tip. |
| S8 | Who tracks the 93 newer unmerged branches on fg-server2? | **Open, blocks nothing here** | I filed row `p-tc6opqqpig` with the wrong machine name (fg-server) and withdrew it. The door refuses the corrected copy as a near duplicate of the withdrawn row and does not reopen it, so the secretary was asked to restore it. |

## 4. Quyết định đã chốt

These take effect with the owner's `Approve` of the hand-off above.

| ID | Decision | Why |
|---|---|---|
| D1 | The scope is the 88 branches of 2026-11-21 | Reviewing 93 more branches is a separate piece of work and would keep this one open |
| D2 | Every tip gets a pushed `archive/` tag before its branch is deleted, group A included | Part of group A was matched by commit subject, not by patch, and these are the only copies. One rule for all needs no further per-branch proof. |
| D3 | The owner runs the delete script; no head permission is widened | One run does not justify a new grant |

## 5. Q&A log

- 2026-12-24, extraction from discovery. What the judge returned and the item as written, quoted as data:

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

- 2026-12-24, scout on fg-server2: corrected discovery's branch count (S2) and settled S1 and S4 to S7. No owner answer yet.

## 6. Thiết kế đã chốt {#design}

One script, run once, takes the approved rows below. For each branch it checks that the tip is still the recorded one, creates `archive/<branch with / as ->` unless a tag already holds that tip, pushes it, reads it back from origin, and deletes the branch through `fgos worktree remove`. It stops touching a branch at the first check that fails, goes on to the next, and prints what it deleted and what it skipped. A second run is harmless.

- **A** (28): content on main as a rebased, reworded or squashed copy
- **B** (5): superseded
- **C** (4): was to land: three documents landed, one fix lost its target (S6)
- **D** (1): was kept: an old reader removal, already tagged on origin
- **E** (3): live lanes of plans now done (S5)

| Group | Branch | Tip |
|---|---|---|
| A | `fix/codex-hook-trust` | `b88ef47767ce33cdabc211379eb0f2e9ab61475e` |
| A | `harden/ci-gc-control` | `89230ebac720e48133cc689695fe25ab9f56b3db` |
| A | `harden/t8-p05-source-doctrine` | `d0d5a42a167152ed34481f2a42b32c82a23e42c7` |
| A | `harden/t8-p09-distill` | `bf2ba97cce08852cc0cbb06ff5d9d328e4253896` |
| A | `mail/v9-accept-row` | `8fd4bc3ae62a94af2bc00ab73e70fcd911b7e8d6` |
| A | `s6/fix-refresh-live-token` | `8d43087f49f5610c40a6c268179aa332edfebca4` |
| A | `s6/p06b` | `3f21f1624a45698110f8736964da0bb586436fee` |
| A | `s6/p11b` | `0363a11fc9191c9a8d81c3921552ab31cbd321df` |
| A | `shape/secretary-supervisor-powers` | `7d526691979058bd237be04534f0b7b6bed68736` |
| A | `shape/supervisor-review-2` | `0eeba41e52e57639b44bdbbb96a717a0084392e7` |
| A | `shape/work-data-model` | `67e6e32397deca0d0a665f3346943cf2dcbc1597` |
| A | `sv/fix-dead-writer-recover` | `179643919cc643e9009bdcc3156112838d6601f2` |
| A | `sv/fix-land-dirty` | `74922c0e7af8cb06d6bdd570df1fab6cf367008a` |
| A | `sv/fix-lead-worktree` | `19a938e5016d12368525d9436c97dc05c30d4fd0` |
| A | `sv/fix-retained-chains` | `2d98c4b0843e242ad40d9f913831947b7f0b832c` |
| A | `sv/fix-ticket-detail` | `93fbb506a71b4b441d90ea00d048bcfc7eab6d89` |
| A | `sv/p03` | `48daba0e9a72a8b2841bcbfa69dfcfe6e513a4bf` |
| A | `sv/p04` | `848622d33643ce77490609fc7080a780e884da7a` |
| A | `sv/p05` | `fdcd844bc108f681c9c9549f9a8e4689f8e6339a` |
| A | `sv/p06` | `7c1635dc0bb8cf45e7ce2a27d5cfb62ed3352e45` |
| A | `sv/p06b` | `0b037983847c1d8c37c3ca28bf70a0ff9cc56e7d` |
| A | `sv/p07a` | `c09846f366c76bd3278cd87d0f1f56adf04c5878` |
| A | `sv/p07a2` | `9b2473accd31d64423d90e5b0c8037357b997052` |
| A | `sv/p10` | `26f1f1b3620b4f92103566fd663dcc685cfaf8d4` |
| A | `sv/p14a` | `48d3ed4c8068d89a4445c02d52afe965764d2abc` |
| A | `sv/p15` | `0f6275ec9d395aadb3db6e76e11186ad4350c552` |
| A | `trial/shaper-workfree` | `2792f524fb09b83ebe37f36ae02e76e0005590a9` |
| A | `v7-invocation-names-fix` | `72bde6597f52ba4fee0b9633e38039e542538808` |
| B | `backup/main-checkout-20261118` | `1ba5ecbd3ce59ad64bebdd34d380bd1aee0f8297` |
| B | `cook/zombie-land` | `3dcebbccc4b63a79635ae21f1bf6926c7e857088` |
| B | `execution-read-door/parity-runner` | `ea9b79ea77faf931557da84651b94af3fbd9d184` |
| B | `opc/scan-lows` | `d184840f7f5c876786b539c353e0791018a89e92` |
| B | `work/es-ab-head` | `9c376bffc24881b5585a7f492268aa41acf61f7f` |
| C | `mail/frame-reword-remeasure-plan` | `7b335fc67f2f1023d8cdd6cbaa445f2c9a7bfe91` |
| C | `mail/live-confined-zombie` | `063ec3059b1300adc17fa7841c5f65d516826e56` |
| C | `research/rust-verb-migration` | `442388dc9a5bf7e1b82dd1f64a4f9e11a43a8b58` |
| C | `research/three-layer-vision-gap` | `68551ddc19f2d88eb79e12861e9750b7fb3f0f76` |
| D | `harden/t2-p08-census-slices` | `984847d5c24718e3e3f12a5bfbbd7bb5210d8f9a` |
| E | `s6/p19c-run` | `93798db0607d8c178a4fba13296b15a8f3aca2ad` |
| E | `s6/p19c-win` | `c0314e1e7523d570368a66e2ef6b64dd88825f47` |
| E | `work-data-model/p03b` | `2123353c1e4de8f8bcb3e2ee76db4d4db6a636f6` |

## 7. Danh mục hạng mục / task {#tasks}

### Tag and delete the approved branches {#task-tag-and-delete}

- Goal: acceptance criteria 3 and 4, then close `p-ze62ygxmgw` through the plan.
- Decisions: D1, D2, D3. One piece, no siblings.
- Draft verify: for each approved row, `git ls-remote --tags origin 'archive/*'` holds the tip and `git show-ref --verify refs/heads/<branch>` fails.
