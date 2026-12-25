---
contract: plan-v1
title: "Pick up the bind cases one old branch still holds, then delete the 41 reviewed branches"
status: draft
blockedBy: []
source:
  - plans/discussions/ds-q6kga54hr6-discover-p-ze62ygxmgw/DISCUSSION.md
  - p-ze62ygxmgw
footprint:
  - packages/execution/contracts/bind.v1.json
  - plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/**
base: 0b2d6b6c4db991acc539712ecd09b18c97169791
host: fg-server2-jdp2bv
created: 2026-12-25
---

# Pick up the bind cases one old branch still holds, then delete the 41 reviewed branches

Mode: small (1 flag: an irreversible delete). No smaller lane: the delete is run by the owner and must come after the
pickup is on main.

## Outcome

The 41 branches left from the 2026-11-21 review of 88 no longer exist on fg-server2. The only content among them worth
keeping, 39 test cases of the seat bind on `execution-read-door/parity-runner`, is judged case by case first, and the
cases that still add proof are in today's test corpus. Row `p-ze62ygxmgw` then closes through this plan.

The discussion is settled, so its D1 to D4 are in force and are only cited here.

## Acceptance criteria

1. [core] The three named documents are on main. Already true: `git merge-base --is-ancestor 7127547187 origin/main`.
2. [core] The verdict table covers all 88 branches (`plans/reports/review-261121-1011-unmerged-branch-verdicts.md`,
   already true), and this plan's closing report adds the 2026-12-24 comparison of the discussion's section 6.
3. [core] Each of the 39 cases has one recorded result in `bind-case-results.tsv` of this directory: `added` to
   `packages/execution/contracts/bind.v1.json` and green in `golden_bind.rs`; `proven` by a named test; or `retired`,
   with the decision or commit that changed the rule. A case that shows a fault in today's code gets a backlog row and
   is not fixed here. Check: the command in phase 1, Verify.
4. [core] None of the 41 branches is left in `refs/heads` on fg-server2, and this work deleted no other branch.
   Check: `bash plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/delete-branches.sh` (read-only without `--delete`) reports 41 gone; the
   run's log names every branch it deleted.

## Non-goals

- The 93 newer unmerged branches; remote branches and tags; branches on other machines (the discussion's non-goals).
- New archive tags (D2), a new verb, or a wider head permission (D3).
- Merging any of the 41 whole, or taking the rest of `execution-read-door/parity-runner` (D4).
- Row `p-s2x6ejt575`, which asks to land `mail/live-confined-zombie`: its target file left main in `657a0d8d2a`. The
  closing report tells the secretary that the branch is gone too; the secretary decides the row.

## Approach

**Pickup.** Copy cases from the branch's file into today's file, each only after asking whether a test on main already
proves it. The file is never merged whole (D4).

Measured on 2026-12-25 in a scratch copy of `0b2d6b6c4d`: all 39 cases, unchanged, pass against today's bind, and one
deliberately wrong expectation turned the test red. So no case shows a fault, and the work left is judging duplicates.
Five refusals among them appear in no case of today's `bind.v1.json`: `blind-in-process`, `tier-cell-missing`,
`skills-unavailable`, `pool-unusable` and `no-account-available`. No case has the same input as a case on main.

**39 or 41.** Main's file today lacks 41 names of the branch's file. 39 were never on main. The other two, "explain: an
invalid account inventory is a problem of the pool" and "bind: an unreadable account inventory is no accounts", were on
main until `9702daec00` removed the provider account lists they test. They are recorded as `retired`, so the results
file has 41 rows and no name is left unexplained.

**Delete.** `delete-branches.sh` in this directory holds the 41 names and tips of the discussion's section 6. For each
it checks that the tip is still the recorded one, then calls `fgos worktree remove --branch <name> --delivered-to
<recorded tip>`. That door already refuses a branch that is checked out, claimed or changed during the call. A failed
check skips the branch and names it. `execution-read-door/parity-runner` is also skipped until the results file is on
`origin/main`, so the order does not depend on anyone remembering it.

Rejected:

- Add all 39 without judging them: they pass, but a behaviour has one owning proof (design-principles, 8) and D4 asks
  for a judgment of each.
- Let a head run the delete: no head has the permission, and D3 keeps it so.
- Run the delete in two parts, 40 now and one later: allowed by the discussion, but it asks the owner twice.

Prior art: `plans/261115-2328-execution-read-door/reports/erd-p09-retired-tests.md` maps the tests retired in that
phase to broader cases; phase 1 starts from it. The delete door exists; nothing new is built around it.

| Risk | Level | What proves it |
|---|---|---|
| A deleted branch held something the comparison missed | medium | the discussion's section 6; the comparison was by added line, not by behaviour, and the delete cannot be reliably undone |
| A branch gained commits after the review | low | the script compares each tip, then the door deletes only that tip; all 41 matched on 2026-12-25 |
| The branch with the cases is deleted too early | low | the script's check for the results file on `origin/main` |
| A case is called proven when it is not | low | each `proven` row names a test, and the phase's reviewer reads that test |

Impact-analysis: full posture (`fgos dispatch decide --for impact-analysis` answered `in-process`). No code symbol
changes. `rg` finds two tests that name `bind.v1.json`: `golden_bind.rs`, which replays every case, and
`packages/human-gate/rust/tests/risk.rs`, which uses only the path.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| more cases in the bind vector file | execution/bind.v1 | same file, same format; no new contract |

The script is a one-time file of this plan, not a component.

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Pick up the bind cases](phase-01-pick-up-the-bind-cases.md) | - | packages/execution/contracts/bind.v1.json, plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/bind-case-results.tsv | draft |
| 2 | [Delete the branches and close](phase-02-delete-the-branches-and-close.md) | 1 | plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/reports/** | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change, before phase 1 lands | fgos release check --worktree <path> | lead |
| land the pickup | fgos land pick-up-bind-cases-delete-reviewed-branches/plan | lead |
| delete the 41 branches, all through one run of delete-branches.sh --delete | fgos worktree remove --branch <name> --delivered-to <recorded tip> | owner |

### Cleanup
Standing rule. The 41 branches are the work itself, not cleanup.

### Beyond the rule
| item | question |
|---|---|
| Irreversible step: 41 local branches are deleted with no new archive copy | asked with the plan's approval |
| The owner runs one command after phase 1 is on main; phase 2 waits for it | asked with the plan's approval |

### Split
Two phases, because the delete must follow the landed pickup and is run by a person.

## Owner questions

Only the approval of this plan, asked after the reality check. During the run the lead asks once more, when the pickup
is on main, for the owner to run the script (phase 2).

## Reality check

Not done yet.

## Risks and rollback

- Phase 1: revert its commit. Only test data changes.
- Phase 2: a deleted branch can be made again with `git branch <name> <tip>` while Git still holds the commits; the
  tips are in the script and in the discussion. Git drops them at some later cleanup, so this is not a guarantee.
  `harden/t2-p08-census-slices` and `opc/scan-lows` stay reachable through tags already on origin.
- If the owner never runs the script, main has the cases and the branches simply stay; the plan stays open.
