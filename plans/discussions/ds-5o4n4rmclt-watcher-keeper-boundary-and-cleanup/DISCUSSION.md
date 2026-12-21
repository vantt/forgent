---
id: ds-5o4n4rmclt
title: "Watcher and keeper boundary, and detecting resources that need cleaning (heads, branches, worktrees)"
status: open
source:
  - p-doniwoyqn7
created: 2026-12-21
---

discussion: open

# Watcher and keeper boundary, and resource cleanup detection

Domain: coding (supervision area, `docs/platform/supervision/spec.md`). Authority: `fgos coding authority locate` names
no component row for the watcher or keeper (best matches are unrelated: `event-store-maintain-policy`,
`agent-start-context`); the crate is `fgos-supervision`. Whether a declare is needed is open (§3, row 9).

## 1. Trạng thái hiện tại

Round 1 (2026-12-21, shaper head ds-5o4n4rmclt). Scouted spec §1 and §1.2 against code. The overlap is real and has a
single cause: the watcher tick is the only clock, so every timed step lands on it (the latest is claim takeover, phase
05 of host-aware claims, commit 100996c59f). The tending steps are neither watcher definitions nor keeper decisions: a
third, unnamed rule set in `apps/fgos/src/wiring/supervision.rs` (`tend_on_tick`, `tend_heads`, `tend_disk`,
`tend_tickets`, `tend_question_defaults`). Proposed shape (§6, provisional): one tick, two halves, detect then keep;
every step placed in the table of §6. Nothing is settled yet (no point has held across two rounds).

Round 2 (2026-12-21): the owner answered **q-4vnchzgdew** in the head's chat with option A ("dùng cơ chế xoá an toàn
Git đã có sẵn"): merged local branches are deleted by extending `fgos worktree remove` with the Git port's existing
compare-and-swap ref delete. The store still shows the question open: `questions answer` refuses an agent caller
(`answer-not-owner`), so the owner records it there with `fgos questions answer q-4vnchzgdew --option A`. Not yet a
D-ID (one answer; held from round 3 on).

Next round: owner reaction to the §6 placement table; then mint D-IDs for the points that hold.

## 2. Mục tiêu & đề bài

The owner saw the watcher and the keeper doing each other's work and wants one clean line between them, and wants the
system to notice leftovers (heads, branches, worktrees, build directories) before disk runs out instead of only below
the 20 GiB floor. Today the spec says the watcher "decides, starts and stops nothing", yet each full tick it also
sleeps and rotates heads, refreshes logins, nudges idle heads, closes dead tickets, sweeps disk, applies owner-question
defaults and now takes over stale claims; the spec says the keeper "never acts itself", yet its decisions are executed
in the same wiring, and tending failures are raised as keeper events. Cleanup is close to absent in practice: on
fg-server2 today there are 48 worktrees, 14 of them delivered to main and still kept because free disk (124 GiB) is
above the floor; 164 local branches, 33 already merged; 289 retired head records against 3 live. The outcome is one
written boundary (watcher detects and raises; keeper decides and acts through existing doors; supervisor judges what
no rule covers), every existing step placed on one side, new detections for leftovers raised by stable id while disk
is still fine, the keeper freeing what an existing door can free, and never-delivered work reported, never deleted.
Separate from ds-czb3fvckeo (host-aware claims), which goes on; the host id on events should be added in one place,
the place this boundary names.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|-------|-------|-----------------|
| 1 | Cause of the overlap | clear | One OS timer (`watcher-tick`) is the only clock; `run_tick` then `tend_on_tick` (`supervision.rs:5171`, `:5245`). Steps went where the clock is, not where their job is. |
| 2 | Boundary wording | proposed (§6) | Watcher = detect: read state, raise events by stable id, write nothing else. Keeper = decide (pure, `keeper.rs`) and act through existing doors; a failure raises one keeper event. Supervisor = judgement no rule covers. "Keeper never acts itself" is rewritten as "keeper decides purely; its executor runs only door calls". |
| 3 | Placement of each step | proposed (§6 table) | Every current step classified; awaiting owner reaction. |
| 4 | Merged branches | **answered A (owner, round 2, q-4vnchzgdew)**: extend `fgos worktree remove` to delete a merged local branch, with or without a checkout, through the Git port's existing compare-and-swap ref delete; proof as for a worktree (tip on main, no process, no live claim); remote branches stay report-only | No verb deletes a branch today. The Git port already has a compare-and-swap ref delete (`driver.delete_ref` with expected oid), used only by `workflow_advance.rs:57` after removing its own worktree. The row says "no new deletion path"; A reuses the existing delete, so it is no new path. |
| 5 | Delivered worktrees above the floor | proposed: remove | Same door as today (`fgos worktree remove --delivered-to <trunk> --discard-ignored`), same idle floor (`max(3600 s, leafTtlDays)`), no disk gate. 14 of 48 qualify on fg-server2 today. |
| 6 | Build directories above the floor | proposed: split | Closed-lane targets (`fgos worktree targets --reap`) on every tick: nothing uses them. Shared land/seat/head trim stays floor- and budget-gated: trimming them costs a rebuild (Ship Faster). |
| 7 | Never-delivered worktrees, unmerged branches | proposed: report | "Abandoned" = idle past `cleanup.ttlDays` (7), no live session in it, no running plan or open discussion naming its branch, no held claim. Raised once per id; one daily digest per machine to the secretary, never one owner question per finding (34 worktrees today). |
| 8 | Retired head records | proposed: out of scope | 289 records, 5.2 MB under `.fgos/runtime/session-rotation`; no door frees them and the disk cost is nil. Idle live heads are already slept by the keeper (`conversationSleepMaxSec`). Reopen if a real cost appears. |
| 9 | Authority row | open | No component row for watcher or keeper. Decide at settle time whether `fgos coding authority declare` is needed (a new component row needs an owner question). |
| 10 | Host id (ds-czb3fvckeo) | proposed | Detect half raises through the queue; host-aware claims phase 06 adds the owner machine in `queue.rs`. That is the one place. Phase 05's takeover decision on the tick moves to the keeper side (§6); its detection of stale holders stays on the detect side. Sequencing is the planner's. |
| 11 | Drift found while scouting (in scope, RUL11) | clear | (a) the sweep runs a `journal` step (`git_housekeeping::sweep_journal`) the spec does not list; (b) `tend_tickets` runs on the tick path but not inside a wake (`supervision.rs:3571-3578` vs `:5267`); (c) `cleanup.ttlDays` doc still describes a "cleanup stage that reclaims its worktree and branch", which was the Node work FSM's `cleanup` status (c436304b10, Aug 2026) and no longer exists. |
| 12 | Wake asymmetry | proposed | Today tending runs on a tick only when the tick did not wake, and once inside a wake. With one keep pass per full tick the asymmetry goes: waking the supervisor becomes one keeper action. |

## 4. Quyết định đã chốt

| D-ID | Decision | Rounds held | Source |
|------|----------|-------------|--------|
| — | none yet | | |

## 5. Q&A log

- **2026-12-21 round 1 (shaper).** Scouted `docs/platform/supervision/spec.md` §1, §1.2; `apps/fgos/src/wiring/supervision.rs`
  (`run_tick`, `tend_on_tick`, `tend_heads`, `tend_disk`, `tend_tickets`, `tend_question_defaults`, the wake path);
  `apps/fgos/src/wiring/workflow_advance.rs` (branch delete); `core/config-standard/cleanup.yaml`; commit 100996c59f
  (claim takeover on the tick); live counts on fg-server2 (worktrees, branches, heads, disk). Prior art: the Node work
  FSM had a `cleanup` status between `delivered` and `done` (c436304b10) that reclaimed worktree and branch; it left
  with the Node layer, and only a config doc line remains. Proposed the boundary and placement table of §6. Parked one
  owner question (branches): q-4vnchzgdew.
- **2026-12-21 round 2 (owner, in the head's chat).** Asked what the discussion is about and what is settled; answer:
  nothing settled yet, round 1 proposals listed. A "chốt" that followed was a typo fix of the question, not an order to
  settle (the owner said so); nothing was settled on it. Owner then answered q-4vnchzgdew: "dùng cơ chế xoá an toàn Git
  đã có sẵn" = option A. Recording it in the store was refused for the agent (`answer-not-owner`); the owner records it.

## 6. Thiết kế đã chốt {#design}

**Provisional (round 1); nothing here is settled until it holds a second round.**

One OS timer, one tick, two halves in fixed order, and the supervisor only for judgement:

```mermaid
flowchart LR
  T[watcher-tick timer] --> D[Detect: watcher]
  D -->|events by stable id, host id added once in the queue| Q[(event queue)]
  Q --> K[Keep: keeper decides, pure]
  R[(scheduling records)] --> K
  K -->|door calls only| X[existing doors: session, worktree remove, worktree targets, questions, claim, run]
  K -->|no rule covers it| S[wake supervisor: judgement]
  K -->|report-only findings| M[daily digest to secretary]
```

- **Detect (watcher).** Reads state and raises events by a stable id; writes nothing else (publishing this machine's
  own presence is the one write, a report of itself, not a decision). It never calls a door that changes anything.
- **Keep (keeper).** Reads the open events and the scheduling records, decides purely (`keeper.rs`), and its executor
  runs each decision through a door that already exists. A failed door call raises one keeper event and the next
  decision still runs. Waking the supervisor is one of its decisions.
- **Supervisor.** Judgement only: what no rule covers, and what a rule escalates.

Placement of every current step:

| Step today | Side | Note |
|------------|------|------|
| Fetch trunk, run `watcher.definitions`, raise | Detect | unchanged |
| `review-due`, `main-notes-outrun-code`, `session-idle` | Detect | unchanged |
| `lead-turn-ended` raise (`raise_ended_leads`) | Detect | already only raises; moves out of `tend_heads` |
| Presence publish (phase 05) | Detect | own-state report |
| Stale claim holder seen (phase 05) | Detect | raise `claim-holder-stale` |
| Claim takeover (phase 05) | Keep | decision on that event, through the claim door |
| Sleep idle heads, release rotations, login refresh | Keep | already keeper rules; leave `tend_heads` |
| Idle-mail nudge steps 1-2; step 3 raise | Keep; Detect | the nudge is an action, the third-step raise is a finding |
| Close dead-runner tickets (`tend_tickets`) | Keep | also runs on the wake path today only by omission |
| Question defaults (`tend_question_defaults`) | Keep | a decision applied through the questions door |
| Disk sweep: candidates, check-checkouts, journal | Keep | always; nothing uses what they free |
| Closed-lane targets | Keep | new: every tick, `worktree targets --reap` |
| Shared target trim | Keep | floor- and budget-gated, unchanged |
| Delivered worktree | Detect finding, Keep removal | no disk gate; same door and idle floor |
| Never-delivered worktree, unmerged branch | Detect finding, report | never deleted; daily digest |
| Merged local branch | Detect finding, Keep removal | `fgos worktree remove` extended (q-4vnchzgdew A); remote merged branches report-only |
| Admission, lane fill, planner start, standing orders | Keep | unchanged (wake door and keeper) |

## 7. Danh mục hạng mục / task {#tasks}

Not filled yet: the shape is not concrete enough. Likely one plan with phases (boundary move, resource detections,
keeper cleanup rules, spec and config doc), sequenced after or alongside host-aware claims phases 05-06; the planner
decides.
