---
contract: plan-v1
title: "fgos git layer times out (git-timeout) on land sync and worktree create while plain git is fast"
lane: fast
status: running
blockedBy: []
base: 7d6ad803f0f5f1bde620203d9b8ce00d9d73563a
lead: head:lead-forgent-261222-1329-fast-p-0157c
host: fg-server-sqs7es
source:
  - p-szbeke5db4
footprint:
  - plans/261222-1329-fast-p-szbeke5db4/**
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - apps/fgos/src/wiring/worktree.rs
  - packages/execution/checkout/tests/checkout.rs
  - packages/execution/checkout/src/work_create.rs
  - changelog.d/261222-1340-git-timeout-says-what-changed.md
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-22
---

# fgos git layer times out (git-timeout) on land sync and worktree create while plain git is fast

## Outcome

fgos land and fgos worktree create answer git-timeout repeatedly (9 friction records of class git-timeout since 2026-12-13). On 2026-12-15 fgos land of a one-commit branch ran 8 min and failed at "fast-forward main: git-timeout" (sync 54484 ms) while plain git status in the same checkout took 0.1 s; a retry passed sync. fgos worktree create --branch answered "git-timeout: the worktree operation was refused; no checkout state changed" although the worktree and branch had been created. An earlier friction ties it to the git journal scan (~124k entries, land tail journal-scan ~43 s). Every land waits or fails on it, so fixes cannot reach main.

## Acceptance criteria

1. [core] 1. Worktree create and land sync are measured on this machine, each with `uptime` before and after and the git journal size noted (the journal is the file WAL under `.git/fgos/git`; the "~124k entries" figure in this row is unverified), and each finishes well inside its timeout. Worktree create: `time fgos worktree create --branch <scratch> ...` then `fgos worktree remove --delivered-to main`, only while nothing else lands. Land: time the next real land. 2. The cause is named. Worktree create: the ignored-tree walk, fixed by 8483a13386. Land: confirm from the first `git-timeout` friction record after 8cbcd567ea (it now names the land step and the Git command), or state that none has occurred; the row's "journal-scan" claim is tied to a code path (rg finds it only in packages/land/rust/src/land.rs) or dropped. 3. A `git-timeout` refusal states whether state changed. Worktree create with a known path is already truthful (8483a13386, refusal_of in apps/fgos/src/wiring/worktree.rs). Add: a land timeout refusal says whether main or a candidate changed and whether a chain is pending, and a test covers a timeout after the create that carries no path. 4. If the measurements are good but no post-fix `git-timeout` has been seen under load 50 or more, close the row and record one named follow-up (owner supervisor, due instant recorded) in the closing report instead of waiting.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-szbeke5db4` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-szbeke5db4 | `git` | fast lane: modifies existing code in area `git` |
| state sentence of a land timeout refusal | `land` | extends the existing refusal in `packages/land/rust` |
| state of a failed worktree create | `checkout-make-provision-remove` | extends the existing door in `packages/execution/checkout` |

Impact analysis: degraded. GitNexus is present and answers low risk for `register` (5 callers), but its index does not know `with_target_slot`, so the callers were also read with `rg`.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-szbeke5db4](phase-01-fast-lane.md) | - | `plans/261222-1329-fast-p-szbeke5db4/**`, `packages/land/rust/src/land.rs`, `packages/land/rust/tests/land.rs`, `apps/fgos/src/wiring/worktree.rs`, `packages/execution/checkout/tests/checkout.rs`, `packages/execution/checkout/src/work_create.rs`, `changelog.d/261222-1340-git-timeout-says-what-changed.md`, `packages/git/contracts/mutation-census.v1.json` | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
