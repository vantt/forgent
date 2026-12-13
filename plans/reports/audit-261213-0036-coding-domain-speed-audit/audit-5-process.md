# Audit 5: process and orchestration overhead of the coding domain

Date: 2026-12-13 (Asia/Saigon). Read-only: git history, plan and report files, `fgos metrics query` (read), skill texts and config. No state-writing verb was run.

## 1. Short answer

A change on this platform spends most of its wall-clock time waiting, not working. For the four plans reconstructed below, real work (planning text plus unit runs plus fix rounds) is 8 to 25 percent of the time from request to done. The rest goes to five things, in this order:

1. **Land failures and land parks.** A finished branch waits 2.5 to 19 hours to reach main. In the only window with land records (2026-12-11 to 12-12), 17 of 28 land attempts failed (61 percent).
2. **Admission and ordering holds.** A `ready` plan waits a median of 0.9 h for a lead, but p75 is 9.5 h and the worst cases are 86 h and 220 h. Only two plans may run at once (`supervisor.maxLeads: 2`).
3. **Owner questions.** 165 questions went to the owner from 2026-12-01 to 12-12 (about 14 per day). Answered ones waited a median of 2.6 h, p90 12.5 h, 382 h in total. Leads park phases on these questions.
4. **Release and live-proof waits at close.** One plan waited 8 h for an rc and its live proofs, then closed them as debt anyway.
5. **System-wide stalls and polling gaps.** In one case the whole project did nothing for about 23 hours: only the hourly event-seal commits ran, and no record says why. The watcher raises an idle lead only after 5 idle periods of 900 s each, which is 75 minutes.

One small change crosses **about 14 to 16 hand-offs, 6 to 8 agent sessions, and 6 or more commits on main**.

## 2. The path one change takes (from the skills and config)

| # | Hop | Who | Latency source |
|---|---|---|---|
| 1 | Classify the request and open a backlog row (`fgos-clarifying`, `backlog add`) | secretary | The secretary's 15-minute `/loop` tick; the backlog land goes through the merge slot |
| 2 | Shaper session and DISCUSSION.md, if the topic needs more than one or two rounds | shaper | Owner rounds; typically 2 h to 20 h (ds-3in4yb5thk: 19.6 h, 513 lines, 23 question refs) |
| 3 | The keeper starts a planner (claims the discussion or row on origin) | keeper, then planner | Keeper tick; planner cap of `min(maxLeads, 2)` |
| 4 | Plan written: plan.md, phase files, footprint, `## Unattended run`, `[core]`/`[debt-ok]` marks | planner (`fgos-coding-planning`, `-validating`) | About 126 lines for an 8-line change; 700 to 1200 lines for big plans |
| 5 | Plan contract check (`scripts/plan-contract-check.mjs`, 808 lines), and a "beyond the rule" owner question before `ready` | planner, then owner | Owner wait |
| 6 | `ready` landed on main; host assignment landed (plan A: two extra commits that reassigned the host) | planner, secretary | Merge slot |
| 7 | Wake door admits in portfolio order within `maxLeads: 2`, publishes `running`, starts the lead | keeper/supervisor | Cap and ordering holds |
| 8 | Lead creates a worktree per phase and runs `dispatch decide` | lead | |
| 9 | `fgos run` unit in a confined seat; the lead polls `request result --wait 50` up to 18 times | lead, then worker | Worker runtime. 41 percent of units fail: 142 runs, 84 ok, 28 exec_failed |
| 10 | Review with a code-reviewer subagent; fix units; then review again | lead | Plan D phase 9 needed 7 units over 5 review rounds |
| 11 | Footprint widen through `fgos supervisor widen` (a ticket) whenever a unit needs a path the plan missed | lead, then supervisor | A unit blocks first (plan B) |
| 12 | Land-ready close step: merge the trunk, `cargo fmt`, `land.regenerate`, matching gates | lead | Sandbox refusals force hand edits or hand-offs |
| 13 | `fgos release check --worktree` (npm test about 22 min, cargo test up to a 30 min timeout) | lead | Load on the machine |
| 14 | `fgos land` through the merge slot and gate | land door | 61 percent of attempts fail |
| 15 | Phase table set to `done` with `land --paths`; plan set to `done` with `land --paths` | lead | One main commit per checkpoint |
| 16 | Supervisor close: board line, backlog rows, `release run`, follow-up rows for live proofs | supervisor, secretary | Waiting for a release; live proofs |

Sessions per plan: secretary, (shaper), planner, keeper/supervisor, lead, workers, reviewer subagent, and often `lead:SUPERVISOR` for host steps the confined seat refuses. That is 6 to 8 sessions. Commits to main that touch the plan directory: 6 for plan A, 15 for plan B, 31 for plan C, 93 for plan D.

## 3. Four real timelines

### Plan A: `261209-1124-land-gate-runs-layering-check` (restore one 8-line `land.gates` entry)

| Time (12-09) | Event | Bucket |
|---|---|---|
| 10:11 | Backlog row p-m6gudauaug opened | — |
| 10:11 to 11:14 | Nothing until the planner wrote the row | waiting for a planner, 1 h 03 |
| 11:14 to 11:32 | Planner splits the restore out and writes a 126-line plan; ready at 11:32. The owner answer was older (q-ibpo55wijp, 12-05) | planning, 18 min |
| 11:41, 11:46 | Two commits assign the plan to a host, the second one correcting the first | ceremony, 14 min |
| 11:46 to 12:03 | Unit writes the hunk plus a 38-line phase report | real work, 17 min |
| 12:03 to 14:15 | The lead parks on an "overlap" with the umbrella plan (the skill says overlap is advice, not a hold). In the end the supervisor merges the branch into its own `sup/identity-warm` branch | land wait, 2 h 12 |
| 14:15 to 14:35 | Land of `sup/identity-warm` at 14:30; close report written; plan closed at 14:35 | land and close, 20 min |

Total: 4 h 24 min. Real work: about 35 min (13 percent). Without fgOS this is a 10-minute edit plus one land. The live proof of the gate was left to "the first code land after this one".

### Plan B: `261208-1813-no-waiting-on-people` (7 code phases and 2 rc phases)

| Time | Event | Bucket |
|---|---|---|
| 12-08 18:41 to 20:01 | Plan added. All code phases (1, 2, 3, 4, 6, 7, 8) were written and committed on a branch on the code-only machine | real work, 80 min |
| 20:01 to 21:12 | Hand-off report written for the "land machine" | hand-off, 1 h 11 |
| 21:12 to 23:00 | Plan made `ready` for a lead to close | ceremony and waiting, 1 h 48 |
| 23:00 to 23:04 | Admitted, lead started | admission, 4 min |
| 23:04 to 23:46 | Lead widens 3 paths through tickets, a unit merges main, review finds 8 issues, 2 fix units run (the first one blocked on a missing widen) | review and fix, 42 min |
| 23:46 to 02:29 | Full gate; census regenerated to work around p-emk3d4batf; land failed 3 times for environment reasons (`wal-record-too-large`, a flaky holder-lock test, a cargo target pruned mid-run); several `capacity-held` holds as free disk swung between 8 and 72 GiB | land, 2 h 43 |
| 02:43 to 10:42 | Phase 5 parked on lead:SUPERVISOR for an rc build and live proofs | rc wait, 8 h |
| 10:42 to 11:05 | Supervisor orders a close without the rc; live proofs recorded as debt; closing land | close, 23 min |

Total: 16.4 h. Real work (code plus fixes): about 2 h (12 percent). The 8-hour rc wait produced no proof: it was closed as debt anyway.

### Plan C: `261205-1653-stabilize-speed-resources-and-flaky-tests` (17 phases)

| Span | Event | Bucket |
|---|---|---|
| 12-05 17:04 to 18:38 | Draft written on three owner questions; ready once answered | planning plus owner, 1.5 h |
| 18:38 to 12-06 08:58 | Held behind plan A1 and the owner's order, then admitted | admission or ordering, 14.3 h |
| 12-06 08:58 to 10:20 | First wave: phases 3, 13, 14 and 16 done, p14 landed | work plus land, 1.4 h |
| 12-06 10:20 to 12-07 09:43 | **No plan activity in the project at all.** Main got only hourly `fgos-events seal` commits. No record gives a cause | system stall, about 23 h |
| 12-07 09:43 to 16:07 | Phases 1, 2, 4 to 7, 10, 11, 15 and 17 landed; phase 10 reopened because its prune broke resume on main; phase 5 parked on q-utf5q4rzfn; phases 8 and 9 parked on the owner | work, land, owner, 6.4 h |
| 16:07 to 23:52 | Phase 12 parked three times: on q-p3fvptalvo, on the supervisor's recipe write, and on the cargo temp directory. Release checks: cargo timed out at 30 min, then one red, then green after npm 1303 s | integration gate, 7.75 h |
| 12-08 00:06 | Done | — |

Total: 55 h (`plan-lead-time` from ready to done: 53.5 h). The plan's own phase 11 measured, for five similar plans, that unit work is 2 to 26 percent of the span (15.4 of 110.7 h). The same measurement saw 9 lands that started within seconds of each other refuse each other on 2026-12-06 between 02:19 and 02:38.

### Plan D: `261125-2137-domain-agnostic-item-component` (18 phases, still running)

| Span | Event | Bucket |
|---|---|---|
| 12-04 18:51 to 12-05 14:29 | Discussion ds-3in4yb5thk (513 lines, 23 question refs) | shaping, 19.6 h |
| 12-05 14:39 to 21:16 | Plan rewritten; owner head-grant answer; ready | planning plus owner, 6.6 h |
| 12-05 21:51 to 12-09 11:09 | Held behind the owner's stabilize order | admission or ordering, 86 h |
| 12-09 11:09 to 11:30 | Phase 1 (rename one YAML row) done by its unit | real work, 21 min |
| 11:30 to 14:13 | Phase 1 land | land wait, 2 h 43 |
| 12-09 14:35 to 12-10 06:27 | Phase 2 parked because its land overflowed the WAL (`wal-record-too-large`, p-emk3d4batf) | land infrastructure, 16 h |
| 12-10 06:27 to 10:05 | Phases 3 to 7 done at about 25 to 40 min each | work, 3.6 h |
| 12-10 to 12-11 16:11 | Phase 9: 7 units over 5 review rounds; phase 12: 3 units over 2 review rounds. Units hand-edit generated blocks because the sandbox refuses `npm run build:skills` and `fgos authority render` | review loops |
| 12-11 16:11 to 12-12 11:20 | Phases 8b and 9 are reviewed and committed but parked: the branch land fails with `prepare: git-output-limit`. Phase 12 parked on an instruction render (owner question q-eiocqdtu5u) | land infrastructure, 19 h |
| 12-12 | Phases 8b, 9 and 12 landed; phases 11 and 13 to 17 still open | — |

From the discussion to now: more than 8 days. From admission to now: 3.5 days. The short phases show that the units themselves are fast (21 to 40 min each); the plan's time goes to land infrastructure and review loops.

## 4. Where wall-clock goes, in aggregate (event store, December)

| Measure | Value | Source |
|---|---|---|
| Plans with a ready-to-done span | 37 December plans, median 13.2 h (all 102 plans: 10.6 h) | `plan-lead-time` |
| Draft to done | median 17.4 h, p25 9.7 h, p75 26.1 h, minimum 1.7 h (n = 43) | `fgos.plan.status` |
| Ready to running (waiting for admission) | median 0.9 h, p75 9.5 h, maximum 220 h; 9 of 41 under 6 minutes | `fgos.plan.status` |
| Running to done | median 9.2 h, p25 3.3 h, p75 16 h | `fgos.plan.status` |
| Owner questions asked since 12-01 | 165 (about 14 per day) | `fgos.question.asked` |
| Owner wait per answered question since 12-01 | median 2.6 h, p75 4.7 h, p90 12.5 h, sum 382 h; 14 waited more than 8 h | `m2-owner-wait` |
| Unit runs | 142 in all: 84 ok (59 percent), 28 exec_failed, 10 verdict_fail, 10 inconclusive, 8 blocked. deepseek: 15 of 35 ok | `fgos metrics runs` |
| Land attempts (only 12-11 to 12-12 have records) | 28 attempts, 11 landed (39 percent). A successful land took 8.7 min on average (maximum 35 min). Failed attempts used 2.0 h in total, more than the 1.6 h of successful ones. Failure kinds: `land-gate-failed` 5, `land-regenerate-failed` 3, `main-checkout-dirty-overlap` 3, `capacity-held` 4, `land-paths-empty` 2 | `fgos.land.attempt` |
| Unit time as a share of plan span | 2 to 26 percent (15.4 of 110.7 h, five plans) | plan C phase 11 report |
| Per-plan unit and phase time | **unmeasured**: 124 of 124 `phase-time` records and 78 of 78 `m2-worker-time` records carry no `ref:plan` | `phase-time`, `m2-worker-time` |

Rough split of the four plans' wall-clock:

| Bucket | A (4.4 h) | B (16.4 h) | C (55 h) | D (to date, ready onward, about 7 days) |
|---|---|---|---|---|
| Shaping | — | — | — | 19.6 h before ready |
| Planning and validation | 0.3 h | about 1.8 h (hand-off and readiness) | 1.5 h | 6.6 h |
| Waiting for admission or ordering | 1.0 h (planner pickup) | 0.1 h | 14.3 h | 86 h |
| Owner questions (attributed) | 0 (answered earlier) | 0 | 2.6 h (4 questions), overlapping parks | phases 8b, 9, 12 parks |
| Real work (units plus fixes) | 0.3 h | 2.0 h | about 5 to 8 h (estimate) | about 10 h (estimate) |
| Review loops | in the unit | 0.7 h | — | phase 9: 5 rounds |
| Land waits, refusals, infrastructure | 2.2 h | 2.7 h | part of 7.75 h | 2.7 h + 16 h + 19 h |
| Release, rc and live-proof waits | — | 8.0 h | part of 7.75 h | — |
| No activity, no record | — | — | about 23 h | overnight gaps |

## 5. Pure idle from polling and wake design

- **Idle lead detection takes 75 minutes.** `watcher.sessionIdleLimit: 5` × `idleIntervalSec: 900` gives 75 minutes before the supervisor hears that a lead went idle. `planNoProgressMinutes` is 60. A lead that ends its turn early (a failure mode the skills warn about repeatedly) costs at least an hour before anyone notices.
- **Nothing wakes a lead when a ticket settles.** The lead skill says: "nothing wakes you when it settles". The lead must stay in its turn and poll `request result --wait 50` up to 18 times (15 minutes), then park the phase. Parking hands the plan to the supervisor's next wake.
- **The secretary polls.** A 15-minute `/loop` relays questions and mail, and help events are taken over only after `staleMinutes: 30`.
- **The supervisor is a stateless wake per event.** It re-reads the whole portfolio and every phase table on every wake and ends with `supervisor done`. Every restart of a lead or answer of a question costs a stop, a start and a cold context read.
- **One stall has no record at all.** Plan C's 23-hour gap shows that when the whole project stops, nothing records it and nothing reaches the owner.

Estimate of pure polling and wake idle: 1 to 3 hours per multi-phase plan (10 to 15 hops, each 15 to 75 minutes of detection latency when a turn ends idle), on top of the larger structural waits above.

## 6. Ceremony that adds latency without adding safety

1. **The full plan pipeline for one-hunk changes.** Planner session, 126-line plan, footprint, Unattended run section, contract check, admission and a lead session for an 8-line config edit (plan A). The land gate gives the real safety; the plan adds none for a change this size.
2. **Progress commits to main.** Phase-table updates, park and lift notes, and host reassignments each pass the merge slot and gate. Plan D has 93 commits on its plan directory, including park, lift and park again of the same phases within hours (12-11 09:58, 11:01, 15:09, 16:10). The writes-to-main rule itself records that 88 percent of main commits are not code, and that this starves lands.
3. **Parking on advisory overlap.** Plan A parked 2 hours on an overlap that the supervisor skill calls advice, not a hold.
4. **Waiting for an rc and live proofs inside the plan.** Plan B waited 8 hours and then closed the proofs as debt. D-ADR0086 now says live proofs never hold a plan, which fixes the rule; the practice still has to follow it.
5. **Repeated full-suite gates.** The land gate runs, `release check` runs (22 min npm plus up to 30 min cargo), and a land failure means doing both again. Failed land attempts used more time than successful ones.
6. **Confined seats that cannot run the regenerate chain.** Units hand-edit generated files because `npm run build:skills` and `fgos authority render` are refused, and the lead or `lead:SUPERVISOR` reruns those steps. In plan C phase 11, 7 of 9 measurement rows were blocked by seat permissions, not by the work.
7. **Re-review rounds with no cap tied to risk.** Plan D phase 9 needed 5 rounds and phase 12 needed 2. Each round is a unit, a review, a commit and a new wait.
8. **Footprint widen as a ticket.** A unit blocks first, then the lead asks for a widen, then the unit runs again (plan B). Prediction is impossible for code, so this is a guaranteed extra round.

These carry real safety and should stay: worktree isolation, a land gate on the diff, one review pass, and the merge slot.

## 7. Top 5 fixes, with expected gain

1. **A fast lane for small changes.** Scope: one phase, a handful of files, no new contract or trust boundary. The secretary, or one "solo" head, runs worktree, then one unit, then the affected tests, then `fgos land`. It skips the shaper, the planner, plan.md, the contract check, admission, the lead session, phase-table lands and the supervisor close. The backlog row records the outcome.
   **Gain:** a plan-A-class change drops from 4.4 h to about 30 to 45 min (17 min unit plus 9 min land plus review). The real-work fraction goes from 13 percent to about 60 percent. Most backlog rows are this size.

2. **Make the land single-shot and self-healing.** Run `land.regenerate` and the census inside the branch before the land, not as a land-time intent. This removes `wal-record-too-large`, `land-regenerate-failed` and `git-output-limit`. Give each candidate its own cargo target (p-pxkuwxapom). Retry environmental failures (a pruned target, `capacity-held`, a known flake) inside the land door instead of parking on the supervisor. Refuse `main-checkout-dirty-overlap` up front.
   **Gain:** removes 2 to 19 h land parks per plan (plans A, B and D lost 2.2 h, 2.7 h, 16 h and 19 h). It also turns a 39 percent land success rate into something close to one attempt per branch.

3. **Event-driven wakes instead of polling thresholds.** Wake the lead, or its successor, when one of its tickets settles. Raise `lead-turn-ended-with-unfinished-phases` on turn end instead of after 75 idle minutes. Wake the secretary on a new question instead of every 15 minutes. Record a "project stalled" event and send it to the owner when no plan has activity for N minutes while plans are running.
   **Gain:** 1 to 3 h per multi-phase plan of detection latency. It also catches 23-hour stalls like plan C's within minutes.

4. **Owner questions that do not hold work.** Apply the question's stated default at its deadline automatically, and keep going provisionally instead of parking the phase. Cut the questions asked before `ready` (beyond-the-rule) to the true trust-boundary cases. Tag questions and runs with `ref:plan` so the cost can be measured.
   **Gain:** the largest attributed bucket. Owner wait was 62 percent of `261208-1033-full-gate-green-under-load`'s 21.9 h, the median wait is 2.6 h, and there are about 14 questions a day.

5. **Fewer stages and fewer main commits for the stages that remain.** Keep progress (phase tables, parks, lifts, host assignment) in the event store, and land the plan directory once at close. Raise or remove `maxLeads: 2` for plans with disjoint footprints, and drop the ordering holds that kept plan D waiting 86 h and plan C 14 h. Merge planner and lead into one head for single-wave plans.
   **Gain:** admission waits (p75 9.5 h) and merge-slot contention, which today makes every land wait behind non-code commits.

Combined expectation: small changes move from 3 to 8 hours to under 1 hour (fix 1). Multi-phase plans lose roughly half of their non-work time (fixes 2 to 5), because land infrastructure plus admission plus owner holds are the bulk of the span in every plan read here.

## 8. Gaps in the evidence

- Per-plan unit time, review time and land-wait time are not recorded (`ref:plan` is missing on run, phase and question records). Land attempt records exist only from 2026-12-11.
- No record explains plan C's 23-hour project-wide stall (12-06 10:20 to 12-07 about 09:40).
- Splitting lead turns from land waits needs one start/end pair per lead turn and per land wait; this was proposed in plan C phase 11 and has not been built.
