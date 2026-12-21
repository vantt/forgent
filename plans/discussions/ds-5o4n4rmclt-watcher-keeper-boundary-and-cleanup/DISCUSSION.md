---
id: ds-5o4n4rmclt
title: "Watcher and keeper boundary, and detecting resources that need cleaning (heads, branches, worktrees)"
status: settled
source:
  - p-doniwoyqn7
created: 2026-12-21
---

discussion: settled

# Watcher and keeper boundary, and resource cleanup detection

## Hand-off (settled 2026-12-21, round 4)

discussion: settled

**Outcome.** One pulse, one scheduler, a clean boundary: one OS timer per project; a scheduler that alone knows what is
due when and does no job's work; a watcher that only detects; a keeper that decides and acts through existing doors;
a supervisor woken only for judgement. Leftovers are noticed and freed before disk runs low, and a released plan's
re-check happens at its due time without anyone remembering it.

**Constraints.** No new deletion path (every free goes through an existing door; the branch delete reuses the Git
port's compare-and-swap ref delete). L10: every caller of a replaced mechanism moves in the same change and the old
path is deleted (three timer units, the tick's tending, keeper time waits). RUL104: no feature beyond D1-D6. Jobs
never depend on each other (D2). Never-delivered work is never deleted. Host id on events stays where host-aware
claims phase 06 put it (`queue.rs`).

**Non-goals.** Retired head records (row 8); deleting remote branches; scheduled jobs of other projects beyond the
contract (D3: first delivery internal only); a "run now" trigger between jobs (D2); real-time cross-machine wake.

**Acceptance criteria (marks approved by the owner, round 4: "duyệt").**
1. [core] One timer unit per project runs the scheduler; the mailbox-sync and account-probe units are gone and an
   upgrade removes the old units; doctor checks the one unit.
2. [core] The scheduler runs each due job in its own process under its own lock, skips one still running, records each
   run, and a read verb lists jobs with last run and next due; it takes its pulse through a port, so a later `fgosd`
   can pulse it with no change to the scheduler (D7).
3. [core] The watcher calls no door that changes state; presence is published once per pulse.
4. [core] Claim takeover, head tending, ticket closing, disk sweep and question defaults run as keeper rules; a failed
   rule raises one keeper event and the next rule still runs.
5. [core] The keeper holds no time wait: wakeAt, question deadlines, `until` expiry and backlog `notBefore` reach it as
   events raised by the scheduler at the due instant.
6. [core] Delivered worktrees and closed-lane build directories are freed with disk above the floor; merged local
   branches are deleted through `fgos worktree remove`.
7. [core] Never-delivered worktrees, unmerged and remote branches and leftover timer units are reported once per id in
   one daily digest per machine to the secretary, and nothing deletes them.
8. [core] A `[core][live-proof]` follow-up of a done plan raises an event at its due instant that reaches its owner.
9. [debt-ok] The job table contract lets a project add its own job rows (D3), documented; no project job is shipped.
10. [core] Supervision spec rewritten to D1, the scheduler's spec and authority row exist (D5), the drift of D6 fixed;
    the decision history records that D1 supersedes ds-64l3h22msc D11 (D7).

**Open points that block only some parts.** Row 14 (what long supervisor wakes spend their time on): not
measured; the planner measures wake time per step before changing the supervisor skill, and changes nothing there on
a guess. Blocks no other part.

**Source ids.** p-doniwoyqn7; q-4vnchzgdew; D1-D7 above; supersedes ds-64l3h22msc D11.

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
compare-and-swap ref delete. The owner then recorded A in the store and the shaper acked it. Not yet a D-ID (one
answer; held from round 3 on).

Round 3 (2026-12-21, owner in the head's chat): asked what is left to discuss, and raised two new points: how the
timer works and how it shapes the watcher (§3 row 13), and what the supervisor actually does, since each wake runs
long and does a lot, and it is unclear whether it does others' work or coordinates and unblocks (§3 row 14). Both
are in scope: the supervisor is the third side of the boundary of §6. The branch could not be committed this round
(the worktree's git dir is read-only in this head); the round sits in the worktree and lands with `land --paths`.

Round 4 (2026-12-21): the owner agreed the shape timer -> scheduler -> jobs (D1), jobs with no dependencies (D2), the
scheduler serving projects too (D3), cleanup without a disk gate for what a door can free (D4), the scheduler as a
declared component (D5), the drift fixes (D6), and D1 superseding ds-64l3h22msc D11 with a swappable pulse source
(D7). The owner approved the acceptance marks: **settled**, handed to a planner. Only row 14 stays open, blocking only
the supervisor-skill part.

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
| 2 | Boundary wording | settled D1 | Watcher = detect: read state, raise events by stable id, write nothing else. Keeper = decide (pure, `keeper.rs`) and act through existing doors; a failure raises one keeper event. Supervisor = judgement no rule covers. "Keeper never acts itself" is rewritten as "keeper decides purely; its executor runs only door calls". |
| 3 | Placement of each step | settled D1 (§6 table) | Every current step classified; awaiting owner reaction. |
| 4 | Merged branches | **answered A (owner, round 2, q-4vnchzgdew)**: extend `fgos worktree remove` to delete a merged local branch, with or without a checkout, through the Git port's existing compare-and-swap ref delete; proof as for a worktree (tip on main, no process, no live claim); remote branches stay report-only | No verb deletes a branch today. The Git port already has a compare-and-swap ref delete (`driver.delete_ref` with expected oid), used only by `workflow_advance.rs:57` after removing its own worktree. The row says "no new deletion path"; A reuses the existing delete, so it is no new path. |
| 5 | Delivered worktrees above the floor | settled D4 | Same door as today (`fgos worktree remove --delivered-to <trunk> --discard-ignored`), same idle floor (`max(3600 s, leafTtlDays)`), no disk gate. 14 of 48 qualify on fg-server2 today. |
| 6 | Build directories above the floor | settled D4 | Closed-lane targets (`fgos worktree targets --reap`) on every tick: nothing uses them. Shared land/seat/head trim stays floor- and budget-gated: trimming them costs a rebuild (Ship Faster). |
| 7 | Never-delivered worktrees, unmerged branches | settled D4 | "Abandoned" = idle past `cleanup.ttlDays` (7), no live session in it, no running plan or open discussion naming its branch, no held claim. Raised once per id; one daily digest per machine to the secretary, never one owner question per finding (34 worktrees today). |
| 8 | Retired head records | non-goal | 289 records, 5.2 MB under `.fgos/runtime/session-rotation`; no door frees them and the disk cost is nil. Idle live heads are already slept by the keeper (`conversationSleepMaxSec`). Reopen if a real cost appears. |
| 9 | Authority row | settled D5 | No component row for watcher or keeper. Decide at settle time whether `fgos coding authority declare` is needed (a new component row needs an owner question). |
| 10 | Host id (ds-czb3fvckeo) | proposed; phase 06 landed on main (2ead2b2773: every coordination event has an owner machine) | Detect half raises through the queue; host-aware claims phase 06 adds the owner machine in `queue.rs`. That is the one place. Phase 05's takeover decision on the tick moves to the keeper side (§6); its detection of stale holders stays on the detect side. Sequencing is the planner's. |
| 11 | Drift found while scouting (in scope, RUL11) | settled D6 | (a) the sweep runs a `journal` step (`git_housekeeping::sweep_journal`) the spec does not list; (b) `tend_tickets` runs on the tick path but not inside a wake (`supervision.rs:3571-3578` vs `:5267`); (c) `cleanup.ttlDays` doc still describes a "cleanup stage that reclaims its worktree and branch", which was the Node work FSM's `cleanup` status (c436304b10, Aug 2026) and no longer exists. |
| 12 | Wake asymmetry | settled D1 (keeper runs every pulse) | Today tending runs on a tick only when the tick did not wake, and once inside a wake. With one keep pass per full tick the asymmetry goes: waking the supervisor becomes one keeper action. |
| 13 | The timers and the watcher (owner, round 3) | clear (facts) | Two fgOS timers serve this project, both every 60 s: (a) `fgos-mailbox-sync-<hash>.timer` runs `fgos hook mailbox-sync` (takes mail from other machines; it also publishes this machine's claim presence, as the watcher tick does: doctor row `identity-claims-presence` names both); (b) the watcher timer below. A third kind, `account-probe-timer`, exists but is off while `dispatch.probeAccount.intervalSec` is 0 (not installed here). Leftover found: a third installed timer `fgos-watcher-e2b8b5cc` still ticks every 60 s for `/home/vantt/projects/doors-audit-fixture`, an audit fixture last committed 2026-11-21; doctor's `stranded-timer-units` misses it because its directory and binary still exist (a cleanup finding for row 7's report). Watcher timer: one systemd user timer per project (`fgos-watcher-<hash>.timer`, rendered by `packages/distribution/rust/src/timer.rs`): `OnUnitActiveSec=60`, oneshot service running `fgos watcher tick --dir <main checkout>`. The timer always fires every 60 s; the tick itself decides: a full tick while a `watcher-active` pace row exists, otherwise it exits early until `watcher.idleIntervalSec` (900 s) passes, except a plan/discussion status change forces a full tick. A tick holds the repo lock `watcher`, so ticks never overlap. Every timed step therefore lives on this one 60 s/900 s clock (row 1); a slow tending step delays the next detection. Effect on the boundary: none of the proposed placement changes the clock; it changes only what runs in the tick, in which half. |
| 14 | What the supervisor does, and why wakes are long (owner, round 3) | open, blocks only the supervisor-skill part (hand-off) | Facts: one fresh LLM session per wake (generation 2321 on 2026-12-21). Last 26 wakes on this machine (2026-12-20 17:35 to 2026-12-21 14:01): mean 16.8 min, 6 of 26 ran 50-66 min, the rest 1-12 min; the 66 min one (gen 2313) ended by `session-stop`, not by `supervisor done`. The skill makes every wake do more than its events: inspect every running plan even on an empty queue, drain moot questions, settle releases (`release run` and `done` refused while it runs), go on site to stuck heads, mail work its cage refuses to `lead:SUPERVISOR`, file owner questions, checkpoint the backlog, record wake verdicts. Not yet known: what the long wakes spent their time on (their transcripts are gone with their confinement home, and the wake-verdict query is not a shaper read). Hypothesis to test, not a finding: long wakes are release waits and operations chores (disk, catch-up, branch moves) that no rule covers today and that the keeper half of §6 would take. |
| 15 | One timer or three (owner, round 3) | answered by D1 (one timer) | Why three today: no recorded decision chose separate timers. They came from three features at different times (mailbox-sync and account-probe ported to Rust in f308dcf51a, 2026-11-15; watcher tick added in f4370684a7, 2026-11-18, the spec calling it "a third per-project OS timer"), each with its own on/off switch and interval key (`mailbox.crossMachine.enabled` + `eventStore.sync.intervalSec`; `dispatch.probeAccount.intervalSec`; `watcher.enabled` + `watcher.activeIntervalSec`), all in `packages/distribution/rust/src/timer.rs`. Real benefit of separation: a slow or hung watcher tick (fetch, tending, a wake) never delays mail sync, and each job fails alone. Costs: three units to install, check and clean (the leftover fixture timer of row 13), presence published twice, and the "one clock" overlap of row 1 repeated across units. Shaper's lean: one timer, one scheduler that runs each job on its own interval and in its own process, so isolation is kept; a simplification (fewer units), not a new mechanism. Scope (this discussion or a separate row) is the owner's call. |
| 16 | Scheduler: role, function, use cases (owner, round 3) | settled D1, D3 | Owner: timer and scheduler are two concepts; a scheduler seems needed, e.g. a released plan owes a re-check after N hours/days and nobody remembers it. Prior art found: the keeper already "decides who acts next and when" over scheduling records whose `waitingOn` may be `time` with an `until` (`packages/supervision/contracts/scheduling-record.v1.json`); time waits already served: lead `wakeAt`, owner-question default deadline (`tend_question_defaults`), daily periodic review (`review-due` definition). Backlog rows carry a store-owned `notBefore` (`packages/work-item/contracts/backlog-item.schema.v2.json`), written by the door but read by no supervision code (`rg not_before` hits only `backlog_door.rs`), and no scheduling source reads the backlog (`watcher.schedulingSources` = plans, workflow-cases, questions, standing-orders). A `[core][live-proof]` follow-up becomes a backlog row at close (ready-plan-runs-unattended), so its due time is lost. Proposed split: timer = the OS pulse only (no knowledge of jobs); scheduler = the one place that knows what is due when, recurring (mail sync, account probe, detect, keep, review, cleanup digest) and one-off (re-check at T, notBefore, wakeAt, question deadline), which on due hands the item to the keeper or raises an event and does no work itself. Open: whether the scheduler is the keeper's time side (no new component, shaper's lean, RUL104) or its own component; whether it also serves scheduled jobs of projects and business workflows using fgOS (mission #1/#2). |
| 17 | Dependencies between scheduled jobs (owner, round 3) | **answered A (D2)** | Question: must keeper run after watcher, or may it just read what is there? Facts: the keeper reads the event queue (watcher's output) and scheduling records from sources that do not depend on the watcher (plans, workflow cases, questions, standing orders); its decisions are already idempotent (an unchanged open decision is not appended again; events have stable ids), so a run on partial data is safe and the next run completes it. Today a watcher event's action (wake) runs in the same tick: zero lag but full coupling (a slow fetch or a stuck step delays every decision). Options: A no edges, jobs talk only through stored data, up to one pulse (60 s) of lag (shaper's lean; 60 s is small beside a 17 min mean supervisor wake); B fixed order watcher then keeper in one pulse (zero lag, today's coupling); C no edges plus a "run now" trigger: a job that writes new data marks its reader due at once (zero lag, small extra; held back until a lag is measured to hurt). |
| 18 | fgosd as the scheduler's host; conflict with ds-64l3h22msc (owner, round 4) | **answered (D7)**: D1 supersedes D11; pulse port; fgosd hosting left to ds-64l3h22msc | Owner: when `fgosd` exists, should it run the scheduler instead of systemd, systemd then keeping only `fgosd` alive? Prior art: discussion ds-64l3h22msc (gateway cluster; paused 2026-11-28, row p-i33nf2avje `backlog`, no plan; fgosd not built) settled with the owner: D7 one machine daemon `fgosd`; D8 timers and the daemon service through one managed-unit door, "timers stay as the floor and run independently of the daemon, so a dead daemon only slows"; **D11 one OS timer per job, "not one shared timer for all jobs"** (reasons: it would rebuild a scheduler the OS already has, and one job could block another); D17 the OS supervises fgosd's children, not an fgOS supervisor process (supersedes D7's self-supervision); D18 keep-alive recipe (Restart=always, watchdog). Our D1 (one pulse, one scheduler) already contradicts D11; the owner's fgosd idea also contradicts D8 and the spirit of D17. New evidence against D11's reasons: (1) the OS scheduler cannot hold data-driven one-off due entries (a re-check at T, `notBefore`), which is what is missing today; three units already left a forgotten timer (row 13); (2) D2 answers "one job blocks another" (own process, own lock). Shaper's lean: supersede D11 by D1 now; build the scheduler behind a pulse port so its pulse source is swappable (one OS timer today; fgosd later); decide fgosd as pulse source in ds-64l3h22msc when fgosd is planned, keeping D8's floor question there. |

## 4. Quyết định đã chốt

| D-ID | Decision | Rounds held | Source |
|------|----------|-------------|--------|
| D1 | Shape: one OS timer per project pulses; a scheduler is the one authority on when (recurring jobs and one-off due entries) and does no job's work; watcher only detects and raises; keeper decides and acts through existing doors and waits on events, not time; supervisor judges only what no rule covers (§6 shape B). | 3→4 (owner agreed round 3, held round 4) | owner, 2026-12-21 round 3 |
| D2 | Scheduled jobs have no dependencies: each reads only stored data (event queue, records), is safe to rerun, and never waits on or calls another job; up to one pulse (60 s) of lag is accepted. A "run now" trigger (row 17 option C) is added only if a lag is measured to hurt. | 3→4 (owner A round 3, held round 4) | owner, 2026-12-21 round 3 |
| D3 | The scheduler serves projects and business workflows that use fgOS, not only fgOS itself: its job table is a contract a project can add rows to; the first delivery builds only the internal jobs. | 4 (owner Q2 A, round 4); whole hand-off approved at settle) | owner, 2026-12-21 |
| D4 | The keeper frees, through existing doors and with no disk gate: delivered worktrees (same door and idle floor as today), build directories of closed lanes, merged local branches (`fgos worktree remove` extended with the Git port's compare-and-swap ref delete, q-4vnchzgdew A). Never-delivered worktrees, unmerged and remote branches and leftover timer units are only reported: once per stable id, one daily digest per machine to the secretary, never deleted. The shared build-directory trim stays floor- and budget-gated. | 4 (owner Q3 A, round 4; branch part held since round 2); whole hand-off approved at settle) | owner, 2026-12-21 |
| D5 | The scheduler is a declared component (`fgos coding authority declare`, approved by this decision); the watcher and keeper are recorded under their existing component. | 4 (owner Q4 A, round 4); whole hand-off approved at settle) | owner, 2026-12-21 |
| D6 | The drift found while scouting is fixed in the same plan: the sweep's `journal` step goes into the spec, `tend_tickets` runs on both paths (it becomes a keeper rule), the stale `cleanup.ttlDays` doc line is rewritten. | 4 (owner Q5 A, round 4); whole hand-off approved at settle) | owner, 2026-12-21 |
| D7 | D1 supersedes ds-64l3h22msc D11 (one OS timer per job): one pulse unit per project runs the scheduler. The scheduler takes its pulse through a port, so the pulse source can be swapped (one OS timer today; `fgosd` later) without rewriting it. Whether `fgosd` replaces the OS timer, and D8's "timers stay as the floor", stay with ds-64l3h22msc when fgosd is planned. | 4 (owner chose this scope, round 4); whole hand-off approved at settle) | owner, 2026-12-21 |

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

- **2026-12-21 round 3 (owner, in the head's chat).** Asked what is left; asked how the timer works and affects the
  watcher, and what the supervisor does given long, heavy wakes. Shaper read the installed unit
  (`~/.config/systemd/user/fgos-watcher-e9756c48.{timer,service}`), spec §5 tick flow, `core/skills/fgos-supervisor/SKILL.md`,
  and the attempt records of the last 26 supervisor wakes (`.fgos/assignments/head-supervisor-forgent-*/runs/01/closed.json`).
  Rows 13-14 added. Owner then recalled two timers: confirmed (mailbox-sync and watcher, both 60 s, both publish
  presence), plus a forgotten watcher timer of an old audit fixture still ticking; row 13 updated. Two owner questions were filed by mistake by a `metrics query` the shaper persona does not hold
  (q-ktwfbck2l6, q-niuo7btelx) and cancelled at once.

- **2026-12-21 round 3, later (owner).** Asked what the one tick triggers today (answered from `run_tick`,
  `tend_on_tick`, the wake door: watcher, keeper, supervisor, reviewer, planners, leads and every tending step all ride
  one 60 s pulse; presence is published by two timers). Then proposed placing the scheduler between the timer and
  everything else. Shaper's reading and revised lean in row 16 and §6 (proposed shape B).

## 6. Thiết kế đã chốt {#design}

Settled (D1-D7). Timer -> scheduler -> jobs; watcher detects, keeper keeps, supervisor judges.

```mermaid
flowchart LR
  P[pulse source: one OS timer per project today, fgosd later D7] --> SC[Scheduler: one authority on when]
  SC -->|own process, own lock, no job calls another D2| J1[presence once]
  SC --> J2[mailbox sync]
  SC --> J3[account probe]
  SC --> D[detect: watcher]
  SC --> K[keep: keeper]
  SC --> J4[periodic review, cleanup digest]
  SC -->|due entry: notBefore, re-check, wakeAt, question deadline| Q[(event queue)]
  D -->|events by stable id| Q
  Q --> K
  R[(scheduling records)] --> K
  K -->|door calls only| X[existing doors: session, worktree remove, worktree targets, questions, claim, run]
  K -->|no rule covers it| S[wake supervisor: judgement]
  K -->|report-only findings| M[daily digest to secretary]
```

- **Pulse source.** One OS unit per project pulses the scheduler once a minute and knows no job; it is a port, so
  `fgosd` can pulse it later with no scheduler change (D7; whether fgosd replaces the OS unit is ds-64l3h22msc's).
- **Scheduler.** A job table as data (name, interval or due instant, on/off switch), which a project may extend (D3),
  plus one-off due entries. On a pulse it starts each due job in its own process under the job's own lock, skips one
  still running, records each run, and does no job's work. A due entry raises one event. A declared component (D5).
- **Detect (watcher).** Reads state and raises events by a stable id; writes nothing else and calls no door that
  changes anything.
- **Keep (keeper).** Reads the open events and the scheduling records, decides purely (`keeper.rs`), and runs each
  decision through a door that already exists, including every former tending step and the cleanup of D4. It waits on
  events, actors and persons, never on time. A failed door call raises one keeper event and the next decision runs.
- **Supervisor.** Judgement only: what no rule covers, and what a rule escalates.
- Jobs share nothing but stored data (event queue, records); a job reading partial data is safe and the next pulse
  completes it; up to one pulse of lag is accepted (D2).

Placement of every current step:

| Step today | Side | Note |
|------------|------|------|
| Fetch trunk, run `watcher.definitions`, raise | Detect | a scheduler job |
| `review-due`, `main-notes-outrun-code`, `session-idle` | Detect | unchanged |
| `lead-turn-ended` raise (`raise_ended_leads`) | Detect | already only raises; moves out of `tend_heads` |
| Presence publish (phase 05) | Scheduler job | once per pulse; the mailbox-sync duplicate goes |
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

Draft (round 4), for the planner; phases and order are the planner's.

1. Scheduler component: spec, authority row (D5), job table as config data, one-off due entries, run records, one
   read verb listing jobs with last run and next due.
2. One timer: the watcher, mailbox-sync and account-probe units become one pulse unit running the scheduler; old units
   removed on upgrade; doctor rows `watcher-timer`, `mailbox-sync-timer`, `account-probe-timer` become one row (L10).
3. Jobs out of the tick: presence (once), mailbox sync, account probe, detect, keep, periodic review, cleanup digest,
   item due; no job calls another (D2).
4. Watcher detects only: claim takeover and every tending step move to keeper rules; `run_tick`/`tend_on_tick`/the
   wake door's tending call are deleted (L10).
5. Keeper waits on events, not time: lead `wakeAt`, question deadlines, `until` expiry and backlog `notBefore` become
   scheduler due entries that raise an event.
6. Cleanup (D4): delivered worktrees and closed-lane targets with no disk gate; merged local branches through the
   extended `fgos worktree remove`; report-only findings and the daily digest.
7. Release re-check: a `[core][live-proof]` follow-up carries its due instant, and its due event reaches its owner.
8. Specs and docs: supervision spec §1/§1.2 rewritten to D1; drift fixes (D6); config docs; changelog fragment.
