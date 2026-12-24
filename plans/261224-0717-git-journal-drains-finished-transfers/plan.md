---
contract: plan-v1
title: "Finished claim and presence transfers leave the Git journal"
status: running
lead: head:lead-forgent-261224-0717-git-jo-9210d
host: fg-server2-jdp2bv
base: df10affaa278d7570b3968fba6ca52d4bbb6eb00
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
them all. After this plan they are picked up like any other finished transfer. The sweep acts by itself past 256
chains, so the pile shrinks to a few hundred, not to zero, and the doctor's hint about retained chains (past 64) can
still show.

## Acceptance criteria

1. [core] `fgos git compact` and the supervision sweep compact a finished `RemoteFetch` or `RemotePush` chain on a
   `refs/fgos/` ref. Three kinds stay: a chain with no outcome, which `fgos git recover` still settles; a chain whose
   recorded remote outcome is unknown, kept as evidence; and a chain Publication owns, which Publication compacts.
   Proof:
   `compaction_drains_settled_transfer_chains_and_keeps_an_interrupted_one_recoverable` in
   `packages/git/rust/tests/incidents.rs`, which fails on the old rule.
2. [core] The Git component's own verbs report and settle the pending operations (none undecided), and the ledger has
   an archive path that keeps it under capacity, meaning the 1,000,000 entries where Git verbs refuse. Both already
   hold and must still hold: `cargo test -p fgos-git` passes, including
   `compaction_archives_remote_transfer_receipts_older_than_6_hours_and_keeps_other_ledger_entries_for_30_days`.
3. [core] `docs/platform/git/spec.md` (the Compaction item) states the rule the code follows, and no longer says that
   `fgos git recover` needs a chain with an unknown outcome.
4. [core][live-proof: supervisor] 24 hours after the release that carries this plan is activated, `fgos doctor --json`
   on fg-server2, check `git-operation-journal`, reports `retainedChains` below 800, and `pendingCount` 0 in at
   least one of three reads a minute apart (a transfer running at that moment counts as pending). The sweep starts past
   256 operation directories; the longest gap between passes since 2026-12-11 was 152 minutes, about 300 more chains.

## Non-goals

- The 30-day ledger age of claim and presence entries (row `p-42y2bz3c6r`). It is an owner decision of 2026-12-13.
- Settling or draining a chain with an unknown outcome (row `p-4swypuwxoz`).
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
| 1 | [Carry the reviewed drain rule onto main](phase-01-carry-the-drain-rule.md) | - | packages/git/rust/src/wal.rs, packages/git/rust/src/publication.rs, packages/git/rust/tests/incidents.rs, packages/git/contracts/mutation-census.v1.json, docs/platform/git/spec.md, changelog.d/261224-0020-claim-transfer-chains-leave-the-git-journal.md | 1 | running |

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
| item | question |
|---|---|
| The row asks for a ledger under capacity because the doctor warned. The hard limit stays far away, but the doctor's warning (100,000 entries) is expected back about 19 days after the release, until row `p-42y2bz3c6r` shortens how long claim and presence entries stay. | q-irwx5pquiw |
| The row says finished transfer chains do not accumulate. Chains whose remote outcome is unknown still do; the volume is unmeasured and expected to be low (row `p-4swypuwxoz`). | q-irwx5pquiw |

### Split
One phase and one land: the rule, its proof and its spec text change together, and one revert undoes them.

## Owner questions

- `q-irwx5pquiw`: "Duyệt kế hoạch: dọn các lượt fetch/push đã xong đang dồn lại trong nhật ký Git của fgOS?"
  Answered `Approve` on 2026-12-24, with both items under Beyond the rule accepted.
- `q-sqxoaegp7d`: the run frame of phase 1, at most 8 dispatches, 3 of them writing. Answered `Approve` on 2026-12-24.
- `q-rxu63ua7n4`: close the first case and open a second with 4 dispatches, 3 of them writing, to merge main. Answered A on
  2026-12-24.
- `q-catvndz5nq`: for this plan only, land when every new red of the closing gate is one of four known flaky tests with its
  recorded symptom (rows `p-ln6kvsltgm`, `p-jad2fnogoq`, `p-jsmjpfypeq`, `p-6adhm5lsgo`). Answered A on 2026-12-24.
- `q-cqegfcdael`: the owner makes the last merge commit by hand, because the runner refuses it. Answered A on 2026-12-24.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: the pile clears within hours, and about 19 days later the ledger passes 100,000 entries and the doctor shows
the same capacity warning the row was opened for. It settles near 150,000 to 180,000 entries. Nothing is refused, but
`fgos git status`, `fgos git recover` and worktree prune read every entry and get slower.
Not checked: no build or test was run, so "the owning test fails on the old rule" is from reading; how many chains have
an unknown outcome today; how long a scan takes at 150,000 ledger entries; whether a lead may run each `verify.checks`
entry directly.

| finding | disposition |
|---|---|
| The ledger warning the row complains of comes back, and Beyond the rule said None | accepted: listed under Beyond the rule and put to the owner |
| Criterion 1 said recovery still reaches a chain with an unknown outcome; it does not | accepted: checked in `list_pending` and `recover_transfer_with_admin`; criteria 1 and 3 and the phase steps corrected, exception put to the owner, row `p-4swypuwxoz` opened |
| Criterion 2 dropped the row's words "none undecided" | accepted: restored |
| The live proof could fail on a transfer that is running at that moment, and 600 leaves little margin | accepted: three reads for `pendingCount`, and 800 chains |
| More compactions make an existing read race in `Wal::retained` likelier | accepted: named under Risks; the repair is deferred to row `p-wz7qqt3e33` because it changes how every admission reads the journal |
| Only convention keeps the `remote-` id prefix to Publication | rejected: no production caller breaks it, the comment of `TRANSFER_ID_PREFIX` now states it, and the effect would be a chain that stays |
| Row `p-42y2bz3c6r` has no file on main yet | deferred: the next `fgos backlog checkpoint` renders it; its substance is under Risks |
| "The pile clears by itself" needed a qualifier | accepted: Outcome says a few hundred chains remain |

## Risks and rollback

- **The ledger grows faster.** Each drained chain leaves an entry for 30 days. Measured on fg-server2 on 2026-12-24
  between 00:20 and 07:18: finished chains 2,864 to 3,685 (about 2,800 a day) and ledger entries 3,609 to 4,259 (about
  2,200 a day). If both rates held for 30 days, the ledger would settle near 150,000 entries. That passes the doctor's
  warning (100,000, which refuses nothing) and is about 15% of the limit where Git verbs refuse (1,000,000).
  The
  remedy is in row `p-42y2bz3c6r`: archive claim and presence entries after 6 hours, as `remote-*` entries are.
- **A rare refusal.** `Wal::retained` can fail when a chain is compacted while it is being read. The race exists today;
  about 2,800 more compactions a day make it likelier. A retry succeeds (row `p-wz7qqt3e33`). Not reproduced.
- Plan `261224-0529-one-unreadable-cwd-warning-per-run` also changes `docs/platform/git/spec.md` and the generated
  census. Whichever lands second rebases; the census is regenerated, never merged by hand.
- Rollback: `git revert` of the land commit. Chains already compacted are not rebuilt. Their ledger entries still
  reject a reused id, and `fgos git compact --restore-archive` brings archived entries back.

## Facts

- The other points of the row already hold (`fgos doctor --json`, 2026-12-24 07:18): 0 pending operations, 4,259
  ledger entries, no capacity warning.
- Since the old branch forked (`2e101807c3`), main has not changed the three Rust files of the footprint. The spec
  conflicts in one place, where both sides add a section 20 entry; the generated census conflicts too.
