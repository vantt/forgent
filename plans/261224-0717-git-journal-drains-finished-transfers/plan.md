---
contract: plan-v1
title: "Finished claim and presence transfers leave the Git journal"
status: draft
base: 17d579f858207629bb05d9f69b8a99343034682b
blockedBy: []
footprint:
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/tests/incidents.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/git/spec.md
  - changelog.d/261224-0020-claim-transfer-chains-leave-the-git-journal.md
  - plans/261224-0717-git-journal-drains-finished-transfers/**
source:
  - p-fkbm6ao62y
created: 2026-12-24
---

# Finished claim and presence transfers leave the Git journal

## Outcome

fgOS records every Git fetch and push as a chain of steps in its Git journal. When a chain has finished, housekeeping
(`fgos git compact`, and the supervision sweep by itself) replaces it with one small ledger entry. Finished fetches and
pushes of claims and presence are never picked up today, so they pile up at about 2 a minute and every Git verb reads
them all. After this plan they are picked up like any other finished transfer, and the pile clears by itself.

## Acceptance criteria

1. [core] `fgos git compact` and the supervision sweep compact a finished `RemoteFetch` or `RemotePush` chain on a
   `refs/fgos/` ref. A chain with no outcome or an unknown one stays, and `fgos git recover` still reaches it. A chain
   Publication owns is left to Publication. Proof:
   `compaction_drains_settled_transfer_chains_and_keeps_an_interrupted_one_recoverable` in
   `packages/git/rust/tests/incidents.rs`, which fails on the old rule.
2. [core] The Git component's own verbs report and settle pending operations, and the ledger has an archive path. Both
   already hold and must still hold: `cargo test -p fgos-git` passes, including
   `compaction_archives_remote_transfer_receipts_older_than_6_hours_and_keeps_other_ledger_entries_for_30_days`.
3. [core] `docs/platform/git/spec.md` (the Compaction item) states the rule the code follows.
4. [core][live-proof: supervisor] 24 hours after the release that carries this plan is activated, `fgos doctor --json`
   on fg-server2, check `git-operation-journal`, reports `pendingCount` 0 and `retainedChains` below 600. The sweep
   starts past 256 operation directories and runs at most every 5 minutes, so the count need not reach zero.

## Non-goals

- The 30-day ledger age of claim and presence entries (row `p-42y2bz3c6r`). It is an owner decision of 2026-12-13.
- The sweep's threshold and bounds, a new verb, a config key or a change of journal format.
- Draining config-change chains, which stay on purpose as provenance.
- The wording of the doctor hint and of `fgos git status` for retained chains.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The rule for which finished transfer chain housekeeping compacts | `git` | changes the one function that decides it, `drains_by_housekeeping`; survivor: git; retired: the `PinReleased` condition for transfers on `refs/fgos/`; at: packages/git/rust/src/wal.rs |

## Design

`drains_by_housekeeping` in `packages/git/rust/src/wal.rs` is the only judge. For a transfer whose first resource is
under `refs/fgos/` it waits for `PinReleased`, a phase no transfer reaches. Commit `4775f40977` assumed that such a
transfer belongs to Publication and ends at a released pin. Claims and presence go through the Remote port, which ends
at a recorded outcome.

The new rule: a transfer drains, on any ref, once its outcome is recorded and is not `Transfer{unknown:true}`. The one
exception is a chain Publication owns: an id starting `remote-` (`TRANSFER_ID_PREFIX`) on a `refs/fgos/` ref.
Publication records the outcome and compacts the chain itself, and housekeeping holds no lock that keeps it out of
that window.

No answer is lost: the Remote port answers a repeated id from the ledger entry (since `e00a52e1b9`).

**Alternatives rejected.** Draining every `refs/fgos/` transfer: it races Publication, which would then report a
finished fetch or push as needing recovery. Making the Remote port take and release a pin: more disk syncs on every
claim, for nothing a transfer needs.

**Reused work.** The change is already written and was reviewed with no blocking finding, on branch
`261224-0020-fast-p-fkbm6ao62y/plan`, tip `292f77d547`. That fast plan was withdrawn only because its writing runs
were spent. Its findings and answers are in `plans/261224-0020-fast-p-fkbm6ao62y/phase-01-fast-lane.md`.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Carry the reviewed drain rule onto main](phase-01-carry-the-drain-rule.md) | - | packages/git/rust/src/wal.rs, packages/git/rust/src/publication.rs, packages/git/rust/tests/incidents.rs, packages/git/contracts/mutation-census.v1.json, docs/platform/git/spec.md, changelog.d/261224-0020-claim-transfer-chains-leave-the-git-journal.md | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule. The old branch `261224-0020-fast-p-fkbm6ao62y/plan` and its worktree stay until this plan has landed.
They then count as unmerged, so the closing report names them and nobody deletes them.

### Beyond the rule
None.

### Split
One phase and one land: the rule, its proof and its spec text change together, and one revert undoes them.

## Owner questions

The approval question is asked after the reality check.

## Reality check

Pending: a fresh reader reads the landed draft.

## Risks and rollback

- **The ledger grows faster.** Each drained chain leaves an entry for 30 days. Measured on fg-server2 on 2026-12-24
  between 00:20 and 07:18: finished chains 2,864 to 3,685 (about 2,800 a day) and ledger entries 3,609 to 4,259 (about
  2,200 a day). If both rates held for 30 days, the ledger would settle near 150,000 entries. That passes the doctor's
  warning (100,000, which refuses nothing) and is about 15% of the limit where Git verbs refuse (1,000,000).
  Row `p-42y2bz3c6r` holds the remedy.
- Plan `261224-0529-one-unreadable-cwd-warning-per-run` also changes `docs/platform/git/spec.md` and the generated
  census. Whichever lands second rebases; the census is regenerated, never merged by hand.
- Rollback: `git revert` of the land commit. Chains already compacted are not rebuilt. Their ledger entries still
  reject a reused id, and `fgos git compact --restore-archive` brings archived entries back.

## Facts

- The other points of the row already hold (`fgos doctor --json`, 2026-12-24 07:18): 0 pending operations, 4,259
  ledger entries, no capacity warning.
- Since the old branch forked (`2e101807c3`), main has not changed the three Rust files of the footprint. The spec
  conflicts in one place, where both sides add a section 20 entry; the generated census conflicts too.
