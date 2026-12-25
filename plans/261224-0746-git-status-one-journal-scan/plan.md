---
contract: plan-v1
title: "fgos git status answers in under 10 seconds"
status: running
lead: head:lead-forgent-261224-0746-git-st-422bd
host: fg-server-sqs7es
base: 42fe41a93f22ae9ef3f2d673ab80d12cb0b7524a
blockedBy: []
footprint:
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/recovery.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/incidents.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/git/spec.md
  - changelog.d/261224-0746-git-status-reads-the-journal-once.md
  - plans/261224-0746-git-status-one-journal-scan/**
source:
  - plans/discussions/ds-3kdhsjis37-discover-p-5tprbf4be4/DISCUSSION.md
  - p-5tprbf4be4
created: 2026-12-24
---

# fgos git status answers in under 10 seconds

## Outcome

`fgos git status` on this repository answers in under 10 seconds on an installed release. A profile says where its time
goes, and the slow part is fixed inside the command, with the same report as today. One status reads the Git journal
once, instead of up to five times. The target is for a second run on a calm disk; a first run after a long pause can
still take longer.

## Acceptance criteria

1. [core] `reports/profile.md` in this plan directory names where the time of `fgos git status` on this repository goes,
   per part (journal ledger, finished chains, pending list, retained Land list, worktree check, the rest), before and
   after the fix. Each figure comes with the machine, the number of chains, ledger entries and worktrees, a first and a second run,
   and the disk pressure (`/proc/pressure/io`) at that moment.
2. [core] One status opens the records of each finished chain once and each ledger entry once; the at most 20 finished
   chains it lists may be opened once more. Proof: the number of successful opens divided by the number of chains and
   of ledger entries, before and after, in the same report, from `strace -f -y`.
3. [core] The report of `fgos git status` keeps its parts, their order and their failure rules, and still verifies every
   ledger entry. Proof: `cargo test -p fgos-git` passes with no assertion of `packages/git/rust/tests/incidents.rs`
   weakened, plus one new test there with two cases: a damaged ledger entry with no operation directory fails
   the pending and retained Land parts and leaves the worktree part readable; one whose operation directory still
   exists fails all three.
4. [core] `docs/platform/git/spec.md` says that a status reads the journal once, and its section 20 records the cause
   with the profile's figures.
5. [core][live-proof: supervisor] On an installed release that carries this plan, `time fgos git status` on this
   repository on fg-server2, where the row's 13.8 seconds were measured, answers in under 10 seconds on the second of
   two runs in a row. Both times are recorded with the release digest, the chain and ledger counts and the disk
   pressure. When it is measured: see Beyond the rule.

## Non-goals

- Draining finished chains. Plan `261224-0717-git-journal-drains-finished-transfers` does that.
- How long ledger entries stay (row `p-42y2bz3c6r`).
- Counting the ledger without verifying it in a status (decision D4).
- A new verb, flag, config key, cache file or journal format (decision D2).
- Making admission, land or doctor faster, beyond what they gain from the shared code.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| One verified journal reading that all parts of a status use | `git` | extends `Wal::scan`; survivor: git; retired: the separate journal readings inside `read_git_status`; at: packages/git/rust/src/wal.rs |

## Design

**What the code does today** (`read_git_status` in `packages/git/rust/src/incidents.rs`). Four parts each read the whole
journal: the journal facts, the pending list and the retained Land list through `Wal::scan`, and the worktree part
through `Wal::active`. The retained Land list then reads every finished chain again. That is up to five readings of each
finished chain and three of each ledger entry.

**What is known about the time.** It is not profiled yet (D1), and there are two suspects:

- *The journal.* On 2026-12-11 a status took about 7 minutes at 1% CPU with 1,886 finished chains, and 8 seconds with
  106 (spec, section 20; it does not name the machine). So it waits for the disk, and the wait grows with the finished chains. A repeated reading is
  probably cached, so reading once may save less than five to one suggests. On fg-server on 2026-12-22, at load 4.4,
  a status took 4.2 seconds with 1,188 finished chains and 22,272 ledger entries
  (`plans/261222-1329-fast-p-szbeke5db4/reports/lead-261222-1333-git-timeout-baseline.md`).
- *The worktrees.* A status checks that every linked worktree is clean, one after another. On fg-server on 2026-12-15 that check
  took 10 to 15 seconds for one checkout not in the page cache, and 0.03 seconds on the second read (spec, section 20).

**The fix.** The profile comes first. The shared reading is then always made, because it is simpler code and also makes
all parts describe one moment. After it, the lead profiles again and stops as soon as the first and the second run are
both under 8 seconds. While they are not, it takes the largest remaining part of the slower run and applies that part's
row, once each:

| Largest part | Fix |
|---|---|
| Finished chains or ledger, waiting for the disk | Read the entries with a small fixed number of threads (at most 8), for the reading of a status only; results keep their order |
| Finished chains or ledger, on the CPU | Remove the repeated opens and lookups per entry inside the scan |
| Worktree check | First remove work done twice for one worktree (its repository is resolved twice); then check at most 4 worktrees at a time. The issues keep their order |

If every row that applies is done and the second run is still over 8 seconds, the lead stops and reports. It does not
invent another fix. A first run that is still slow does not hold the plan; the report names its time.

**Reused.** `Wal::scan` stays the one verifying reader. It keeps the chains it read only when a status asks for them, so
admission, activation and doctor use no more memory than today and get no threads. `list_pending` and `list_retained_land` keep their signatures for
land, recovery and the Node addon.

**Alternatives rejected.** Counting the ledger instead of verifying it breaks D4. A cached status needs a new file and
can be wrong. Only waiting for the drain plan leaves the repeated reading, and the ledger keeps growing.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Profile the status, then read the journal once](phase-01-profile-and-read-once.md) | - | packages/git/rust/src/wal.rs, packages/git/rust/src/recovery.rs, packages/git/rust/src/incidents.rs, packages/git/rust/src/worktree.rs, packages/git/rust/tests/incidents.rs, packages/git/contracts/mutation-census.v1.json, docs/platform/git/spec.md, changelog.d/261224-0746-git-status-reads-the-journal-once.md | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row says "under 10 seconds" with no conditions. The live proof takes the second of two runs in a row, while the disk is not saturated (`some avg60` in `/proc/pressure/io` below 20). The supervisor tries it 24 hours after activation, and again each day for 3 days if the disk is busy; after that it records the time as it is and asks the owner. A first run after a long pause can still take about a minute. | q-kgpxyq6qqh |

### Split
One phase and one land: the profile chooses the fix, both touch the same functions, and one revert undoes them.

## Owner questions

- `q-kgpxyq6qqh` (approval of the plan, with the Beyond the rule item): the owner chose `Approve` on 2026-12-24.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: a second run is estimated at 2 to 4 seconds for 5,877 chains plus up to 5 seconds for 180,000 ledger
entries, so it can come close to 10. A first run stays over 10 seconds: the 7 minutes of 2026-12-11 shared perfectly by 8
threads is still about 52 seconds, and 15 uncached worktrees checked 4 at a time take about 40 to 56 seconds. No recorded
disk pressure was below 20 (43 to 80), so the calm disk of the live proof may be rare. These are estimates from old
figures, not measurements.
Not checked: no build, test or status was run; how the time splits between journal and worktrees; whether the 4.2 second
run was a first or a second run; whether a status with a temporary state root works on the main checkout from a lead's
sandbox.

| finding | disposition |
|---|---|
| The target can pass on a cached run while a first run stays slow, and a 4.2 second run was not cited | accepted: Outcome and Beyond the rule say so, the fix table now also looks at the first run, the live proof records both, the run is cited |
| Figures from two machines were mixed | accepted: figures name their machine, and the live proof is on fg-server2 |
| "The worktree part never read the ledger" is false when the operation directory still exists | accepted: checked in `Wal::retained`; the rule and the new test cover both cases |
| The live proof could wait forever for the drain plan or a calm disk | accepted: it no longer waits for the drain plan, and has a last day |
| The `strace` recipe could not count per chain | accepted: `-y`, successful opens only, criterion 2 reworded |
| The profile needs a release build, and its time limit can cut the first run | accepted: for the time limit, each part is printed as it ends. The release build is not taken: the compile rule forbids a release build by hand; CPU time is recorded apart from waiting, and a debug build only makes the 8 second limit stricter |
| One worktree costs several Git commands | accepted: they are timed apart, and repeated work goes first |
| Keeping chains or adding threads in `Wal::scan` would reach admission and doctor | accepted: only a status asks for them |
| The listed chains are read a sixth time, and the row's verify command changed without a note | accepted: criterion 2 allows for it; the live proof uses `time` instead of `timeout 10` so that a miss still gives a figure |

## Risks and rollback

- **The journal is large now.** On fg-server on 2026-12-24 at 07:46 it held 5,877 operation directories and 10,661 ledger
  entries, and a status asked from a head session was stopped at the 60 second limit, on a disk with 80% pressure. The
  drain plan shrinks the pile, but this plan does not wait for it.
- **The ledger grows.** The drain plan expects 150,000 to 180,000 entries on fg-server2. Verifying them once is estimated
  at 5 seconds when cached, until row `p-42y2bz3c6r` shortens their stay.
- **A chain compacted during a status.** With one reading the parts can no longer disagree. A chain that finishes after
  the reading shows as it was at the reading.
- **Shared files.** Plan `261224-0717` also changes `wal.rs`, `tests/incidents.rs`, the Git spec and the generated
  census. The one that lands second rebases and regenerates the census.
- Rollback: `git revert` of the land commit. No stored data changes.
