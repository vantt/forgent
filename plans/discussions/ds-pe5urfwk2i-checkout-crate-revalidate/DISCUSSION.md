---
id: ds-pe5urfwk2i
title: "Revalidate the checkout crate debt (p-nwife3i4kc) and its draft plan 261124-1030 now that the doors plan is done"
domain: coding
status: settled
created: 2026-11-29
source:
  - p-nwife3i4kc
  - p-fdkdy26tba
  - plans/261124-1030-checkout-crate-create-prune-held-remove/plan.md
  - plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md
---

discussion: settled

## Why open

Owner order (2026-11-29, via the supervisor ranking in plans/reports/supervisor-261129-0242-wake-drain.md): draft plan `plans/261124-1030-checkout-crate-create-prune-held-remove` cannot go ready because a planner binds only to a discussion. Revalidate the draft against main as it is now (what has changed or landed since it was written, what is still needed), then shape it to a settled hand-off (outcome, constraints, non-goals, acceptance criteria marked core or debt-ok) so the supervisor can start a planner. Rank 1: it carries wave-2 disk and worktree work; its source discussion ds-wqsrwmiier is on hold with plan 261124-1026, so check whether that hold still applies.

**Answer to the hold check (§3 R12):** the hold no longer applies to this plan. ds-wqsrwmiier is `settled`; what it
waited on was O7 (doors `261121-2110` closed, `261122-2108` landed), and both plans are now `done`. That gate was
also only ever on HARDEN's phase 0. This plan is the D26 "debt repaid alone" track and never waited on
`261124-1026`. The only HARDEN link left is the D26 stop rule (§ Constraints below).

## Hand-off to the planner

**Outcome.** Unchanged from backlog row `p-nwife3i4kc` and the draft plan's own Outcome:
`fgos-checkout` (door `checkout-make-provision-remove`) is the one door that makes, prunes and removes linked
checkouts for every Node caller. It creates at a caller-given branch, path and base; it prunes the registration of a
checkout whose directory is gone; and its remove accepts a custody hold the caller already holds. The four Node copies
move onto it and are deleted in the same change (L10). The four `debt` entries and the `retiredBy` key on the door row
are gone, and the job leaves `NAMED_DOOR_DEBT`.

**What the planner does.** Refresh plan `261124-1030-checkout-crate-create-prune-held-remove`. Do not write a new
plan: its scope, phases, acceptance criteria and risks still match the code (see §3). The refresh is:

1. Remove `261121-2110-component-authority-doors` from `blockedBy` (status `done`). Also note that
   `261122-2108-delete-dead-node-execution-closure`, which the order paragraph names, is `done`.
2. Rebase `base:` onto current `main` and rerun `node scripts/plan-contract-check.mjs` and
   `fgos resource-check --plan`. This could not run from the shaper's confinement because it needs an addon build.
3. Add the `## Unattended run` section (Host steps, Cleanup, Beyond the rule, Split) that the ready-plan rule now
   requires. The host steps are the plan's own land, activate, doctor and smoke on this machine (D11 of ds-wqsrwmiier),
   each written as an exact `fgos` argv with its executor and checked with `fgos can-i`.
4. Mark each acceptance criterion `[core]`, all six. The owner order asked for core/debt-ok marks. None qualifies as
   `debt-ok`: criteria 1–5 are the debt itself, and criterion 6 (the close report on this machine) is the proof the
   repayment did not grow the system (RUL104). An unmarked criterion counts as `core` anyway.
5. Record the footprint collision with `261125-2137-domain-agnostic-item-component` phase 9, which writes
   `src/runner/merge.mjs` and `test/runner/merge.test.mjs`. Both plans are `draft`. Use the plan's existing order rule:
   whichever turns `ready` first runs first, and the other adds it to `blockedBy` when it flips.
6. Then set the plan and its phase rows to `ready` and land `plan.md` alone, as the plan already says.

**Constraints.** Every constraint and non-goal in the draft plan stays: no new verb, flag or config key (RUL104); no
change to `fgw/<id>`, dispatch or claim checkouts beyond the shared create path; Land is not moved into Rust (it moves
with HARDEN phase T7). The D26 stop rule also stays. If a boundary question appears (for example, who owns custody of a
Land candidate), the work stops and the debt waits for HARDEN T2–T3. Plan `261124-1026-harden-next-round` is still
`draft`, so that wait would be open-ended. Say so in the plan's risk row.

**Non-goals.** Same as the draft plan. This discussion also adds no scope.

**Acceptance criteria.** The six criteria of the draft plan, unchanged, each `[core]`.

**Open points that block only some parts.** None.

**Owner questions.** None asked. Nothing here changes the approved goal (owner answer B to q-lnjt5zzbfq) or needs a
new trust boundary.

## 1. Trạng thái hiện tại

Settled in one round (2026-11-29 07:0x). The topic was to recheck whether the draft plan for `p-nwife3i4kc` is
still true now that its blocker, the doors plan, is `done`. Scouting showed it is: all four copies are still live and
unchanged, the crate gaps the plan names are still the gaps, and the door row still carries its four debt entries. What
went stale is only the paperwork: `blockedBy`, `base:`, the missing `## Unattended run` section and acceptance marks,
and a new footprint collision with draft plan `261125-2137`. Handed to a planner for that refresh. No open owner
question; no open point.

**Land blocked (not a shaping point):** `fgos land` refused `land-conflict-aborted` (ticket `c-2177-1795910750529`).
This branch was cut at `342aee191e`, one commit before the secretary's seed `ebf6587a09` added this same file. The
branch copy holds the seed text verbatim, so the fix is to merge main into the branch keeping the branch side of this
file, then land. The shaper's git is read-only, and `fgos supervisor raise --kind coordination-help` is refused from
this head with `host-output-unreadable` (the worktree's `.fgos` counts as a disconnected snapshot). The supervisor or
secretary has to do the merge and land.

## 2. Mục tiêu & đề bài

Backlog row `p-nwife3i4kc` (P1, git) comes from the owner's answer B to q-lnjt5zzbfq (2026-11-23). It kept the four
Node checkout copies as named debt on door `checkout-make-provision-remove` until the `fgos-checkout` crate could
create at any branch, path and base, prune a missing checkout, and remove under a custody hold the caller already
holds. Draft plan `261124-1030` was written 2026-11-24 against base `5044d4cf44`. It was blocked on the doors plan and
said it should turn `ready` once doors was done. Five days and 1636 commits later, this discussion checks whether the
plan's premises still hold, so a planner can flip it without re-planning from scratch, or re-plan where a premise fell.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| R1 | Blocker `261121-2110-component-authority-doors` | clear: `status: done` | `plans/261121-2110-component-authority-doors/plan.md` front matter |
| R2 | The sibling `261122-2108-delete-dead-node-execution-closure` named in the plan's order rule | clear: `status: done`, no longer competes | its `plan.md` |
| R3 | Do the four copies still exist? | clear: yes, all four | `src/runner/repo-locks.mjs:81,106,113` (`createWorktreeCheckoutSync`, `addWorktreeSync`, `addWorktree`); `src/workflow/unit-handoff.mjs:12,343` (create through repo-locks); `src/runner/merge.mjs:675-683` (Land catch-up `createGitWorktree(...).create` under `dispatch-cwd` custody at :684); `scripts/lib/git-ports.mjs:53` `pruneMissingCheckouts`, called from `scripts/run-tests.mjs:614` and `scripts/lib/test-file-watchdog.mjs:128` |
| R4 | Did the footprint move since base `5044d4cf44`? | clear: no product change. Only `scripts/run-tests.mjs` changed, in its `.fgos` leak check and write witness (`5f44a1cb2e`, `ffcf08a359`, `b4581336d9`, `07965d1f21`, `91ce789b59`), not its prune call | `git log 5044d4cf44..HEAD -- <footprint>` |
| R5 | Is the door debt still recorded? | clear: four `debt` entries plus `retiredBy: p-nwife3i4kc…`; `NAMED_DOOR_DEBT` still lists `make, provision and remove a checkout` | `packages/component-authority/model/doors/checkout-make-provision-remove.yaml`; `test/architecture.test.mjs:1796` |
| R6 | Are the crate gaps still the gaps? | clear: yes. Public entries are `create`/`CreateRequest`, `remove`/`RemoveRequest`, `create_worktree`/`create_dispatch_worktree`/`create_claim_worktree`/`create_verify_checkout`, `remove_worktree`/`remove_dispatch_worktree` (these take their own custody lease, `work_remove.rs:88`), and `reclaim_orphaned_checkout`. There is no public prune entry, and no remove taking a caller-held handle. The addon namespace `checkout` (`packages/git/node-addon/src/checkout.rs:193-311`) mirrors these | `packages/execution/checkout/src/lib.rs:23-37` |
| R7 | Owning authority row | clear: `checkout-make-provision-remove` (door, high); no declare needed | `fgos authority locate "make, provision and remove a linked checkout"` |
| R8 | Footprint paths exist | clear: every non-glob footprint path and `test/setup/git-mutation-census.test.mjs` exist | file check, 2026-11-29 |
| R9 | Plan contract shape | stale: no `## Unattended run` section, no `[core]`/`[debt-ok]` marks (both now required by the ready-plan rule); the contract check could not run from this confinement (addon build on a read-only FS) | `core/instructions/ready-plan-runs-unattended.md`; draft `plan.md` |
| R10 | New collisions | clear, one: `261125-2137-domain-agnostic-item-component` (draft) phase 9 writes `src/runner/merge.mjs` and `test/runner/merge.test.mjs`. Other non-done plans that mention the files only read or cite them (`261024-2008` U2 cites `unit-handoff.mjs` loop names; `261030-1029` cites `stepSubjectDigest`; `261106-1216`'s merge.mjs phase 04 landed 11-08 `85e081b59`) | `plans/*/plan.md` grep, 2026-11-29 |
| R12 | Does the ds-wqsrwmiier hold (owner order's question) still apply? | clear: no. Its pause was O7 (doors closed, `261122-2108` landed), both `done`; the discussion is `settled`; its O7 gate was on HARDEN phase 0 only, and this plan runs alone under D26 | `plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md:10,28-29,74` |
| R11 | Where does a D26 stop wait? | clear: HARDEN next round `261124-1026` is `draft`, so a stop would wait open-ended. Not a reason to change scope, only a risk-row note | `plans/261124-1026-harden-next-round/plan.md` |

## 4. Quyết định đã chốt

No new D-IDs. This round only rechecked facts. The decisions the plan rests on are D11, D23–D26 of
`plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md` §4 and owner answer B to q-lnjt5zzbfq, reused
unchanged.

## 5. Q&A log

- 2026-11-29 07:04, shaper (round 1): opened from the head brief. Scouted the plan's blocker, the four copies, the
  crate's public entries, the door row and guard, the footprint history since base, and other plans' footprints.
  Result: premises hold, paperwork stale (§3 R9, R10). No owner question needed: nothing changes the approved goal,
  and unmarked criteria already count as `core`. Settled and handed to a planner.
- 2026-11-29 07:2x, shaper: the first land was refused `land-conflict-aborted`. Main holds the secretary's seed of this
  file (`ebf6587a09`, the owner order), and this branch was cut one commit before it. Folded the seed's "Why open"
  text in verbatim and answered its hold question (§3 R12). The branch merge with main goes through the supervisor
  because the shaper's git is read-only.

## 6. Thiết kế đã chốt {#design}

The design is the draft plan's own, rechecked against the code on 2026-11-29 and found still true.

```mermaid
flowchart LR
  subgraph today[Today: four copies beside the door]
    RL[repo-locks.mjs<br/>createWorktreeCheckoutSync / addWorktreeSync / addWorktree]
    UH[unit-handoff.mjs<br/>wf/run/unit create] --> RL
    MG[merge.mjs Land catch-up<br/>create + remove under dispatch-cwd custody]
    GP[git-ports.mjs pruneMissingCheckouts<br/>from run-tests / test-file-watchdog]
    RL & MG & GP --> PORT[Git worktree port]
  end
  subgraph after[After: one door]
    UH2[unit-handoff] & MG2[Land catch-up] & GP2[test launcher prune] --> WT[src/runner/worktree.mjs]
    WT --> ADDON[addon namespace checkout] --> CRATE[fgos-checkout<br/>create at branch/path/base<br/>prune missing<br/>remove under held custody]
    CRATE --> PORT2[Git worktree port]
  end
```

The crate gains three public entries: create at a caller-given branch, path and base; prune of a missing checkout's
registration (today only reachable inside `reclaim_orphaned_checkout`); and a remove that takes a custody handle the
caller holds instead of taking its own lease. The addon exposes them in the existing `checkout` namespace. Unit
handoff, Land's catch-up and the test launcher call them through `src/runner/worktree.mjs`. The four copies, the door
row's `debt`/`retiredBy` and the `NAMED_DOOR_DEBT` entry are deleted in that same change.

## 7. Danh mục hạng mục / task {#tasks}

### Refresh and run plan 261124-1030 {#task-refresh-plan-261124-1030}

- Goal: the refresh steps 1–6 of the hand-off block, then the plan runs as written (phases 1–4).
- §6 excerpt: one door for create, prune and remove; the four copies deleted in the same change.
- D-IDs: D11, D23–D26 of ds-wqsrwmiier (reused).
- Siblings: folds in `p-fdkdy26tba`; collides with `261125-2137` phase 9 on `src/runner/merge.mjs` and
  `test/runner/merge.test.mjs`.
- Draft verify: `node scripts/plan-contract-check.mjs plans/261124-1030-checkout-crate-create-prune-held-remove/plan.md`
  green, then the plan's acceptance criteria 1–6.
