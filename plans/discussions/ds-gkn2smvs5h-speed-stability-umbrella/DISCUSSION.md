---
id: ds-gkn2smvs5h
title: "One umbrella plan for speed, bottleneck removal and stability"
status: settled
source:
  - p-2rrz76g6lv
created: 2026-12-07
domain: coding
planner: head:planner-ds-gkn2smvs5h
host: fg-server2-jdp2bv
---

# One umbrella plan for speed, bottleneck removal and stability

Owner order via Miu, 2026-12-07: gather every related backlog row, discussion and plan into one large plan and put the most important items first. Source row: p-2rrz76g6lv (its notes list the candidates Miu found). Running plans 261205-1653-stabilize-unit-runs-release-and-heads and 261205-1653-stabilize-speed-resources-and-flaky-tests keep running; reference them and settle overlaps, do not absorb or restart them.

## Hand-off to the planner

discussion: settled

- **Outcome.** One umbrella plan, `speed-stability-umbrella`, for the rows no other plan holds, cut into three release
  milestones (§6): M0 (the next rc can be built, stalled leads can be nudged, the time report), M1 (a land is not
  refused, stranded or starved), M2 (heads and tickets recover). Each milestone ends with one rc built by
  lead:SUPERVISOR by the manual route, so heads run the fixes before the next milestone. 1357 runs beside it in slot 2.
- **Constraints.** Cap of two running plans; the two running plans close first and are never edited by the umbrella;
  no new mechanism, every phase corrects an existing door with one owning proof (RUL104, design principle 8); no new
  Node file; `.fgos/config.yaml` and `head_request.rs` items (M1.3) start only after the speed plan has closed; M1.2
  starts after 1357 phase 1 (`packages/git/rust/src/land.rs`); the rc steps follow standing orders 2026-12-06 07:22
  and 2026-12-07 10:40.
- **Non-goals.** p-r3qqgwtcai (merge queue with review), p-vyzy7isj3z (build once), 2218 phases 4-9, 1709 phase 2,
  the eval engine, any change to the running plans, to the cap or to a protected config key beyond the speed plan's
  answered ones.
- **Acceptance criteria** (marks proposed by the shaper inside the owner's answer D2; unmarked = core):
  1. [core] `fgos doctor --json` exits 0 under a 4 GB memory cap on fg-server2 and `fgctl upgrade` completes its last
     step; the identity row reads the state root and one doctor run's `ssh-keygen` count falls accordingly; the
     closing report names what used the memory.
  2. [core] A `fgos-git` test: a floor probe failing on an I/O error leaves no stored verdict.
  3. [core] The first Linux CI run on main after M0 passes shell-lint, cargo workspace and herdr-dashboard `--locked`.
  4. [core] `session type` submits on claude 2.1.337 in its owning proof; an untested version answers a named refusal.
  5. [core] A read-only report names the largest non-unit cause of the last five plans from existing records (D1).
  6. [core] A plan's last phase lands code, row closes and plan-done in one land, proved in `portfolio_check.rs`.
  7. [debt-ok] p-6rrwwlke77's widen half is reproduced and fixed, or recorded as not reproducible with the attempt.
  8. [core] `fgos git recover` waits for a held slot up to the ceiling (owning `fgos-git` test).
  9. [core] A release check of a skill-editing tip is green; a land with an unregenerated `.fgos/config.yaml` is refused.
  10. [core] Finished remote-transfer chains leave the git journal; `fgos git status` on this repository well under 60 s.
  11. [core] A ticket whose unit is gone or whose write hit ENOSPC settles; a wake whose head lost its socket is
      closed or replaced; one owning proof each.
  12. [debt-ok] Doctor's remaining wall time measured against the 12 s target with the rest of p-eiwz6yypdg.
  13. [core] rc1, rc2, rc3 each built and staged after M0, M1, M2 (supervisor host steps, digest in the closing report).
  14. [core] Every row in §7's inventory shows its disposition on main; p-du3gbevrs5 (with its 24 h count, debt-ok)
      and p-b74au44z64 closed with their fixing commits; p-izacbgl3ou closed by the umbrella.
- **Open points that block only some parts.** M1.3 waits for the speed plan to close; M1.2 for 1357 phase 1.
- **Applied elsewhere, not by the umbrella planner** (owner answer D2; the supervisor routes them): 1709 trimmed
  (phase 2 deferred, phase 1 widened to a timer whose release is gone, p-mkhfs6wwbx), after rc2; 2218 phases 1-3
  recorded shipped, phases 4-9 deferred until after rc3 and the machine split, phase 7's footprint gains the five
  `rankImpact` callers; the secretary closes the stale `open` markers of ds-pr6dpmhutx and ds-dprl34qtmj.
- **Source ids.** p-2rrz76g6lv; rows in §7; D1, D2.


## 1. Trạng thái hiện tại

Round 3 (owner in chat, 2026-12-07): **Q3 = A**. Settled: milestones M0-M2, 1357 kept in slot 2, 1709 trimmed, 2218
phases 4-9 deferred (D2); Q2 = A held from round 2 (D1). `q-lytjlk2pvl` cancelled as answered in chat. Handed to the
planner (block above). No open owner question.

Round 1 (2026-12-07, shaper head ds-gkn2smvs5h). Scouted every candidate in p-2rrz76g6lv, the two running plans, the
three ready plans, the two open discussions, the standing orders and the phase-11 measurements on main at `8ab72dc228`.
Draft inventory with a disposition per item is in §7; draft tiers in §6.

What the evidence says (details in §3):

- **A plan's time is not spent in its units.** Over the last five done plans, unit runs were 15.4 of 110.7 hours
  (2-26% per plan); the rest is lead and supervisor turns, lands, gates and owner waits
  (`plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/phase-11-measurements.md`, "Measured by the
  lead"). So the umbrella targets the loop around units, not the units.
- **A fix is not a fix until it is released.** Heads run the activated release, not main. Today the release path is
  the narrowest point: release checks failed before tests until `cce846b6af` (TMPDIR), a cached negative git-floor
  verdict refused every release run (p-nncz5kvdtl), and `fgctl upgrade` dies at its last step because doctor uses
  about 16 GB (p-724nd5ouro).
- **Both running plans are at their last phase** (integration), so both slots of the cap of two free soon.

Round 2 (owner in chat, same day): **Q2 = A** (read-only report from records already kept). Q1 is withdrawn:
the owner asked first for a per-item evaluation and said the ready plans may be reorganized, and that the umbrella
itself needs an internal order with **release milestones**. Both question-store entries are cancelled with that
reason (`q-y7ud7obagy`, `q-w5fytc5rlx`). Round 2 evaluation done (three read-only scouts; the shaper re-checked the key
claims, §3 rows 14-26): two rows are already fixed on main (p-du3gbevrs5 `e5833f6a2e`, p-b74au44z64 `dd43f091f2`);
doctor's 10 578 `ssh-keygen` spawns have a found cause (`doctor/identity.rs:342` passes the clone root where every
sibling row passes the state root); 1357 has zero drift; 2218 phases 1-3 are already on main. §6 now carries three
release milestones (M0, M1, M2) and the reorganization of the ready plans; §7 the per-item table.

Q3 `q-lytjlk2pvl` asked; answered A in round 3.

Round-1 point "the umbrella never absorbs the ready plans" (§3 row 6) is reopened by the owner's direction: ready
plans (not the two running ones) may be merged, trimmed or split into the milestones.

## 2. Mục tiêu & đề bài

The owner sees delivery get slower and less stable with each plan aimed at that very goal, while the related work
is spread over dozens of backlog rows, two running plans, three ready plans and two old discussions, so nothing shows
what matters most or what overlaps. The outcome is one settled discussion and one ready plan that list every related
row, discussion and plan with a disposition (in the umbrella plan, left to a running or ready plan, or out of scope
with a reason), ordered so that what blocks landing and releasing comes first, each item naming the evidence that it
helps. The standing order of 2026-12-07 10:40 frames it: blockage first, then one rc release built on fg-server2 and
staged to fg-server, then the plans split across the two machines; priority stays blockage, stability, speed;
features wait; the cap of two running plans stays. The running plans keep running and are only referenced.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|---|---|---|
| 1 | Where a plan's time goes | clear in part | Unit runs 2-26% of span, 15.4 of 110.7 h, last five plans (phase-11 report). The non-unit split (lands, gates, owner waits, lead turns) is unmeasured: the stores keep no per-step timestamps. Remainder: owner answered Q2 = A in chat round 2 (read-only report from existing records; a new record asked for only if over 30% stays unexplained). |
| 2 | The narrowest point today | clear | The release path. `cce846b6af` fixed the check TMPDIR (q-p3fvptalvo cancelled as moot). p-nncz5kvdtl: a negative floor verdict cached during ENOSPC refused every release run; the entry was cleared by hand, the defect (caching a verdict from an I/O error) remains. p-724nd5ouro: doctor about 16 GB, OOM, `fgctl upgrade` fails at `doctor --json`. |
| 3 | Doctor's cost has a named suspect | clear | `fgos doctor` 56.4 s, 13 441 spawns, 10 578 of them `ssh-keygen` (phase-11 report, p-eiwz6yypdg). Likely the same cause as p-724nd5ouro's memory; the plan proves or refutes it first. |
| 4 | Running plans' state | clear | unit-runs: phases 1-11 done, 12 (integrate) ready. speed: 15 of 17 done; 9 (cargo test land gate) and 12 (integrate) parked. Both end with `fgos release check`. |
| 5 | Ready plans | settled D2 (round 3) | 261207-1357 (branch land gates outside the merge slot; source ds-aj3jnoasai settled; 4 phases ready). 261205-1709 (install on other projects; 6 phases). 261205-2218 (work pull; phases 1-3 done, 4-9 ready, has a lead). No explicit hold is recorded on any of them; they wait for a slot under the cap of two. Their order: Q1 `q-y7ud7obagy` withdrawn round 2; owner may reorganize them; per-phase evaluation in progress. |
| 6 | Umbrella shape | settled D2 (round 3) | Round 1: one new plan, ready plans only referenced. Round 2, owner: ready plans may be reorganized (merged, trimmed, split); running plans stay untouched. Cost to weigh: re-cutting 1357 discards its settled discussion and validation. |
| 7 | p-izacbgl3ou (the "small blockage plan") | decided in frame (round 1) | No plan was written for it. Its six rows go into the umbrella's tier 1-2 (or to their owner, §7); the umbrella closes it. |
| 8 | p-yiowsownsw overlap with speed phase 17 | clear | Phase 17 (done) makes `backlog add` and a second land wait for the slot. Left: `fgos git recover` and a planner/shaper discussion claim still refuse `merge-slot-busy`. 1357 shortens the slot hold; it does not make these doors wait. |
| 9 | p-mkhfs6wwbx overlap with 261205-1709 | corrected round 2 (row 25) | Round 1 said same cause as p-g3btj3bpqc (a scratch or bench project arms real systemd timers), which 1709 phase 1 owns. Left to 1709; its planner adds the row to that phase's source. |
| 10 | The two open August discussions | clear | ds-pr6dpmhutx (merge conductor) and ds-dprl34qtmj (capability capacity) were delivered as tsk-51m and tsk-34n (retrospectives `6ad8b5585b`, `2307f103b2`); their Node code has since been replaced by the Rust land door and `bind()`. Only their `status: open` marker is stale. Out of scope; the secretary closes the markers. |
| 11 | The rc release | clear | Not a plan phase. Step 2 of the 10:40 order, done by lead:SUPERVISOR by the manual route (standing order 2026-12-06 07:22) once tier 0 has landed. |
| 13 | Order inside the umbrella and release milestones | settled D2 (round 3) | Owner: the umbrella's items need an order, with release milestones. Shaper's first sketch: M0 release path (rc), M1 lands (with 1357), M2 heads and watcher; each milestone lands, then one rc so heads run the fixes. Final cut after the evaluation. |
| 14 | p-724nd5ouro + p-eiwz6yypdg doctor | clear (spawn cause), open (memory) | `apps/fgos/src/wiring/doctor/identity.rs:342` calls `shared_directory_row(root)` with the clone root; sibling rows pass `state_root`. The fold then cannot tell this machine's own events, never caches them as verified, and re-verifies each with two `ssh-keygen` calls every run (about 5 289 ids × 2). The untracked `identity/` and `tmp/signing-*` in the main checkout are what it wrote. The 16 GB is not proven by this: the first step measures doctor's memory under a 4 GB cap with and without that row (other suspect: the full event-store read, `identity_log.rs:167-193`). |
| 15 | p-nncz5kvdtl | clear | `packages/git/rust/src/driver.rs:1641-1671`, `:1763-1768`, `:1820-1833`: only EACCES/EROFS mark a probe non-persistent; an ENOSPC failure is stored as unsupported and `require_floor` refuses every later run. Size S. |
| 16 | p-b74au44z64 | fixed | `dd43f091f2` (2026-11-29, in rc.13): `--from` keeps the committed pin; main's pin is clean. Close only. |
| 17 | p-du3gbevrs5 | fixed | `e5833f6a2e` (2026-12-04), `watcher.rs:605-612`, test in `tests/watcher.rs:408`. Close with the 24 h count only. |
| 18 | p-nr4c6h5oz2 + p-6rrwwlke77 | clear | `apps/fgos/src/wiring/portfolio.rs:1290-1301` refuses a done row while its plan runs; `head-plan.mjs:18` and `wiring/supervision.rs:3974` answer plan-not-found once the plan is done. Every closing phase meets it (speed 12, unit-runs 12, 1709 p6); workaround: rows, changelog and plan-done in one branch. The widen half of p-6rrwwlke77 is not found in code; reproduce first. |
| 19 | p-yiowsownsw remainder | clear | Left: `git recover` waits 0 (`git/land.rs:2251`), discussion claim 3 s (`wiring/supervision.rs:1036`), head `backlog add` 5 s by design (`5d4c67a117`). 1357 shortens the hold, which helps the last two more than longer waits under the 60 s socket limit. Keep only recover-waits, after 1357 phase 1 (same file). |
| 20 | p-hegep72cd2 | clear | `packages/agent-protocol/rust/src/terminal/claude.rs:8-9` pins 2.1.334 (also 2.1.332); installed 2.1.337, so `pane_io.rs:102` answers unknown. Recurs at every CLI bump. Size S-M. The supervisor cannot nudge a stalled lead today. |
| 21 | p-3rqqbow2zp | partly fixed | A dead runner's ticket settles on read (`afdae23439`); left: a runner unjudged after its unit is gone, a ticket write lost to ENOSPC, a wake whose pane lives with a dead socket (`supervision/wake.rs:399` acts on Idle only). Size L, split in two. |
| 22 | p-33ekaafjer, p-hp7nru5cwz | clear | Both touch `.fgos/config.yaml` (speed phase 9's protected `land` key) or `head_request.rs` (speed phase 12). p-hp7nru5cwz's line was regenerated by `4fee16a74e`; no guard yet. Workaround for p-33ekaafjer: land first, gate after. Move to M1, after the speed plan closes. |
| 23 | p-sr2f5prpnl | clear | Main run 47786565196 (2026-12-07 09:06) still red: shell-lint, cargo workspace, herdr-dashboard `--locked` (its lock last changed 11-24 while its git crate's deps moved; inferred, logs unread). Size M. |
| 24 | p-52fegurlvx | clear | `packages/git/rust/src/wal.rs:3326-3335`, `:3376-3378` exclude transfer chains; `git status` 36-59 s against 60 s; grows daily. Size M, no overlap. |
| 25 | p-mkhfs6wwbx vs p-g3btj3bpqc | corrected | Related, not the same: the bench timers failed because their release was cleaned up while the project lived (`timer.rs:898`). 1709 phase 1 covers only a gone project; it must also catch a gone release. |
| 26 | Ready plans | clear | 1357: base `da3d13b`, 0 commits since on its four land files; precondition (speed p9 code `74d0aece41`) met. 1709: real stability fixes with incidents, except phase 2 (P3 rows, no recent incident); shares `doctor/**` with M0. 2218: phases 1-3 landed (`2f11a8d377`, `febabdb3f3`, `e30b0cb5cd`, `8796167308`); 4-9 are features with no incident evidence, blocked by 2137 (0/17) and 1429 (draft); phase 7's footprint misses five `rankImpact` callers. |
| 12 | New component or door | clear | None. Every tier-0 to tier-2 item corrects an existing door (RUL104). The only possible addition is Q2 option B (a wait record), asked, not assumed. `authority locate` is run by the planner per touched door. |

## 4. Quyết định đã chốt

| D-ID | Decision | Why | Round |
|---|---|---|---|
| D1 | p-mqxnwwhnf4's remainder is measured by a read-only report from records already kept (land and release tickets, question asked/answered times, unit summaries); a new wait record is asked for only if more than 30% stays unexplained. | Owner answer A (round 2), unchanged in round 3; no new mechanism during stabilization (RUL104). | 2-3 |
| D2 | The umbrella is cut into release milestones M0, M1, M2 (§6), each ending in one rc; slot 1 umbrella, slot 2 1357 unchanged; 1709 trimmed (phase 2 deferred, phase 1 widened) and run after rc2; 2218 phases 4-9 deferred until after rc3 and the machine split; the running plans close first and are untouched. | Owner direction round 2 (evaluate each item, reorganize ready plans, milestones), proposal round 2, owner answer A (Q3) round 3. Evidence §3 rows 14-26. | 2-3 |

## 5. Q&A log

- **2026-12-07 round 1 (shaper).** Opened from the seed `8ab72dc228`. Scouted: p-2rrz76g6lv and its eleven named
  rows; plan.md of 261205-1653 (both), 261207-1357, 261205-1709, 261205-2218; ds-pr6dpmhutx, ds-dprl34qtmj §1/§4;
  `plans/standing-orders.md` (2026-12-07 10:40 and earlier); the phase-11 measurements report; q-p3fvptalvo
  (cancelled, moot after `cce846b6af`); unplanned proposed rows on main. Decided in frame and reported: umbrella
  shape (§3 row 6), p-izacbgl3ou absorbed (§3 row 7). Asked the owner Q1 `q-y7ud7obagy` (order and holds, default A) and Q2 `q-w5fytc5rlx` (measurement, default A), both
  parked in the question store.

- **2026-12-07 round 2 (owner in chat).** Owner: "Câu 2 A; Câu 1: em có thể đi qua từng hạng mục và đánh giá được
  không, chúng ta có thể tổ chức lại plan mà đúng không", then "thậm chí trong plan tổng có các hạng mục nào cũng cần
  sắp xếp trình tự, thậm chí có các milestone để release không". Recorded: Q2 = A; Q1 withdrawn pending a per-item
  evaluation; ready plans may be reorganized; the umbrella gets an internal order with release milestones. Cancelled
  `q-w5fytc5rlx` (answered in chat) and `q-y7ud7obagy` (replaced after the evaluation). Started three read-only
  evaluations: release-path rows, land and head rows, the three ready plans phase by phase.

- **2026-12-07 round 2, evaluation (shaper).** Three read-only scouts evaluated the release-path rows, the land and
  head rows, and the three ready plans phase by phase; the shaper re-checked: `e5833f6a2e` and the watcher fallback
  code, the claude pin 2.1.334 in `terminal/claude.rs`, the `drift-done-item-plan-running` check in `portfolio.rs`,
  `shared_directory_row(root)` at `doctor/identity.rs:342` against its siblings' `state_root`, `dd43f091f2`, zero
  drift on 1357's land files since `da3d13b`, 2218 phases 1 and 3 on main. Results in §3 rows 14-26. §6 regenerated
  with milestones M0-M2 and the ready-plan reorganization; §7 rewritten. Asked Q3 `q-lytjlk2pvl` (supersedes
  `q-y7ud7obagy`).

- **2026-12-07 round 3 (owner in chat).** Owner: "A" to Q3. Recorded D1 (Q2 = A, held since round 2) and D2 (Q3 = A).
  Cancelled `q-lytjlk2pvl` as answered in chat. Acceptance marks proposed inside D2 (debt-ok: criteria 7, 12 and the
  24 h count in 14). Discussion settled; hand-off block written for the planner.

## 6. Thiết kế đã chốt {#design}

Settled round 3 (D2). Regenerated in full after the per-item evaluation (round 2); unchanged by the answer.

**Shape.** One umbrella plan, `speed-stability-umbrella`, holds only rows no other plan holds. It is cut into three
release milestones. A milestone lands its phases, then lead:SUPERVISOR builds one rc on fg-server2 and stages it to
fg-server by the manual route (standing orders 2026-12-06 07:22 and 2026-12-07 10:40), so the heads run the fixes
before the next milestone starts. Inside a milestone, phases with no shared file run in parallel. Nothing adds a
mechanism: every phase corrects an existing door and brings one owning proof (RUL104).

**Slots (cap of two, unchanged).** The two running plans close first; both are at their integration phase and the
release check works again since `cce846b6af`. Their closing land carries rows, changelog and plan-done in one branch
(the workaround for p-nr4c6h5oz2). Then slot 1 = the umbrella, slot 2 = 1357, unchanged.

**M0 — the next rc can be built, and stalled leads can be nudged** (smallest, first):

1. Doctor's identity row reads the state root, not the clone root, and doctor finishes inside 4 GB: measure memory
   under a 4 GB cap with and without the row first, then fix (p-724nd5ouro, spawn part of p-eiwz6yypdg).
2. A git-floor probe that fails on an I/O error stores no verdict (p-nncz5kvdtl).
3. Main CI is green on Linux (p-sr2f5prpnl).
4. `session type` works on the installed claude CLI, and an untested version answers a named refusal, not unknown
   (p-hegep72cd2).
5. Read-only report: where the last five plans' non-unit time went, from records already kept (p-mqxnwwhnf4, owner
   answer A); it feeds M1's order.

Exit M0: rc1. Why first: it unblocks `fgctl upgrade` (every release), protects the release run from a full disk,
restores the CI signal, and lets the supervisor move stalled leads without losing their context.

**M1 — a land is not refused, stranded or starved.** Slot 2 runs 1357 (gates outside the merge slot) beside it.

1. A last phase lands its code, row closes and plan close together; a lead's land carries the paths widen added
   (p-nr4c6h5oz2, p-6rrwwlke77; reproduce the widen half first).
2. `fgos git recover` waits for the slot up to the ceiling (p-yiowsownsw remainder); after 1357 phase 1 (same file).
3. A release check of a skill-editing tip is green (p-33ekaafjer); the committed `.fgos/config.yaml` matches its
   render, checked at land (p-hp7nru5cwz). Both after the speed plan has closed (same config and `head_request.rs`).
4. Finished remote-transfer chains leave the git journal (p-52fegurlvx).

Exit M1: rc2 (carries 1357 too). Then the owner's machine split (10:40 step 3).

**M2 — heads and tickets recover by themselves.**

1. A ticket whose unit is gone, or whose write was lost to a full disk, settles (p-3rqqbow2zp part 1).
2. A wake whose head lost its socket is closed or replaced (p-3rqqbow2zp part 2).
3. Doctor's remaining time (seat-binding host spawns, `lock-status`, `getMainFgosDir`; rest of p-eiwz6yypdg).

Exit M2: rc3.

**Ready plans, reorganized** (each change is applied by its planner or the supervisor, not here):

- 261207-1357: unchanged; runs in slot 2 from M1's start.
- 261205-1709: trimmed to phases 1, 3, 4, 5, 6; phase 2 (P3 rows, no recent incident) deferred; phase 1 widened so a
  timer whose release is gone is also found or disarmed (p-mkhfs6wwbx). Runs after rc2, on the host the split gives
  it; it shares `doctor/**` with M0, so after M0 in any case.
- 261205-2218: phases 1-3 recorded as shipped; phases 4-9 (features, blocked by 2137 and 1429) deferred until after
  rc3 and the split; before they resume, phase 7's footprint gets the five missing `rankImpact` callers.

```mermaid
flowchart LR
  RUN[running: unit-runs p12, speed p9+p12] --> FREE{two slots free}
  FREE --> M0[umbrella M0: doctor, git floor, CI, session type, time report]
  FREE --> L1357[1357: gates outside slot]
  M0 --> RC1[rc1]
  RC1 --> M1[umbrella M1: close-land, recover wait, config/skill checks, git journal]
  L1357 --> RC2
  M1 --> RC2[rc2]
  RC2 --> SPLIT[machine split]
  RC2 --> M2[umbrella M2: orphan tickets, dead-socket wakes, doctor rest]
  M2 --> RC3[rc3]
  SPLIT --> P1709[1709 trimmed]
  RC3 --> P2218[2218 phases 4-9]
```

## 7. Danh mục hạng mục / task {#tasks}

### Inventory and dispositions {#task-inventory}

| Item | State on main (round 2) | Disposition | Where | Evidence it helps |
|---|---|---|---|---|
| p-724nd5ouro doctor 16 GB OOM | open | umbrella | M0.1 | blocks every `fgctl upgrade`; cause of spawns found (§3 row 14) |
| p-eiwz6yypdg doctor time | open | umbrella (spawn part M0.1, rest M2.3); the speed plan hands it over, not closes it | M0.1, M2.3 | 56.4 s, 10 578 `ssh-keygen` |
| p-nncz5kvdtl cached negative floor | open | umbrella | M0.2 | release ticket c-2791254 refused; one full disk repeats it |
| p-sr2f5prpnl CI red | open | umbrella | M0.3 | main run 47786565196 red today |
| p-hegep72cd2 session type | open | umbrella | M0.4 | pinned 2.1.334, installed 2.1.337; stalled leads only restartable |
| p-mqxnwwhnf4 time split | open | umbrella, read-only (owner A) | M0.5 | unit time 2-26% of span |
| p-nr4c6h5oz2 close-land | open | umbrella | M1.1 | every closing phase meets it |
| p-6rrwwlke77 widened paths | open (widen half not found in code) | umbrella | M1.1 | 11 rows re-landed by hand |
| p-yiowsownsw remainder | partly fixed (speed p17) | umbrella: recover waits only | M1.2 | 25-minute retry loop |
| p-33ekaafjer skill-edit release check | open | umbrella | M1.3 | c-298558 red, c-302821 green after landing |
| p-hp7nru5cwz config lag | partly fixed (`4fee16a74e`) | umbrella: the guard | M1.3 | refused land, main-checkout-dirty-overlap |
| p-52fegurlvx git journal | open | umbrella | M1.4 | `git status` 36-59 s against 60 s |
| p-3rqqbow2zp orphan ticket, dead socket | partly fixed (`afdae23439`) | umbrella, split | M2.1, M2.2 | c-80027; a lead polled 1.5 h |
| p-du3gbevrs5 false wakes | fixed `e5833f6a2e` | close with the 24 h count | closing | was 146 wakes a day |
| p-b74au44z64 dirty pin | fixed `dd43f091f2` | close | closing | pin clean on main |
| p-izacbgl3ou small blockage plan | no plan written | closed by the umbrella | - | its rows are above or in 1709 |
| p-mkhfs6wwbx bench timers | open | 1709 phase 1, widened to a gone release | 1709 | 166 failed timer runs |
| p-522xoxmaqm slot hold | open | 1357, unchanged | slot 2 | p50 301 s hold, n=263 |
| p-kocmvdgak7 two lands refused | done (speed p17) | - | - | |
| p-sejldapfcy cargo test land gate | code landed `74d0aece41`; config write pending | speed phase 9 | running | |
| other source rows of the two running plans | - | their phase 12 | running | |
| 261205-1653 unit-runs, speed | running, at phase 12 | referenced; close first | - | |
| 261207-1357 | ready, 0 drift | unchanged, slot 2 from M1 | - | |
| 261205-1709 | ready | trimmed (phase 2 deferred), phase 1 widened, after rc2 | - | |
| 261205-2218 | phases 1-3 on main | 4-9 deferred until after rc3 and the split | - | no incident evidence; blocked by 2137, 1429 |
| p-52uy2agwoq | standing order | served; stays open until the owner lifts it | - | |
| p-r3qqgwtcai merge queue + review | open | out of scope: a new mechanism; 1357 covers throughput | - | |
| p-vyzy7isj3z build once | open, ds-e6j4mqobei paused | out of scope: needs design and numbers | - | warm 0.14 s vs cold 107 s |
| ds-pr6dpmhutx, ds-dprl34qtmj | delivered as tsk-51m, tsk-34n | out of scope; the secretary closes the stale markers | - | `6ad8b5585b`, `2307f103b2` |
| 261201-2353, p-qlvkwmdpql | - | out of scope: harness, after unit-runs and speed per 10:40 | - | |

### M0: rc can be built, leads can be nudged {#task-m0}

Goal: §6 M0. Draft verify: `systemd-run --user --scope -p MemoryMax=4G fgos doctor --json` exits 0 and the spawn count
of one run falls by the identity row's share; a `fgos-git` test where a probe fails with ENOSPC leaves no stored
verdict; the first Linux CI run on main green; the owning session-type proof on 2.1.337 and a named refusal for an
untested version; `reports/plan-time-split.md` names the largest non-unit cause for the last five plans.

### M1: lands not refused, stranded or starved {#task-m1}

Goal: §6 M1. Sibling: 1357. Draft verify: `apps/fgos/tests/portfolio_check.rs` lands rows, close and plan-done
together; a request-route test carries widened paths; a `fgos-git` test where recover waits for a held slot; a
release check of a skill-editing tip green; a land refused for an unregenerated `.fgos/config.yaml`; `fgos git status`
under 10 s on this repository after compaction.

### M2: heads and tickets recover {#task-m2}

Goal: §6 M2. Draft verify: owning tests in `packages/run-supervisor/rust/tests/head_request.rs` (unit gone, ENOSPC)
and `packages/supervision/rust/tests/wake.rs` (dead socket); doctor wall time recorded against the 12 s target.
