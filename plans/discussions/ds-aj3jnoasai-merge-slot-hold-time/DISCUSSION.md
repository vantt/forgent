---
id: ds-aj3jnoasai
title: "Cut the time a land holds the merge slot; portfolio writes stop landing on main one by one"
status: settled
source:
  - p-522xoxmaqm
created: 2026-12-07
domain: coding
planner: head:planner-ds-aj3jnoasai
host: fg-server2-jdp2bv
---

discussion: settled

# Cut the time a land holds the merge slot

## Hand-off {#handoff}

**To:** a planner, two outputs (owner, 2026-12-07): (A) a new plan for D1, the slot; (B) an amendment of the existing
plan `261125-2137-domain-agnostic-item-component` for D2, rewritten by the planner, not a new backlog item or
discussion. Source: this discussion; backlog row p-522xoxmaqm; for (B) also ds-3in4yb5thk D24, D27 (1) and criterion 11.

**Outcome.** (A) A branch land holds the merge slot only for the serial steps (re-read the tip, re-merge, push,
publish), so writers queued behind a code land wait seconds, not minutes (today p50 301 s per delivered branch land,
§3 row 3). (B) A portfolio write (a new backlog row, a backlog fact, a plan's status, claim or phase progress, a
discussion's status) makes no commit on main of its own; it reaches main with the next portfolio checkpoint land.
Main then takes code and settled text (spec, decision, a plan's text, a settled discussion), not one commit per note
(today 2.9% of main's commits carry code, §3 row 19).

**Constraints.**
- (A) Reuse the existing gate-reuse rule (`reusable`, `packages/supervision/rust/src/land.rs`) as the tip-moved policy;
  no new rule. Main stays as safe as today: what lands was gated on the tree it lands as, or on one that differs only
  by paths no gate `when`, no `regenerate.when` and no regenerated file names. Land merges, never rebases (PS-3).
- (A) Fallback after `MAX_RETRIES` (3) lost races: gate under the slot as today, so a land always finishes.
- (B) Through the one `fgos backlog` door (D27, L10); no second door. Prose stays markdown (D24): a new row's file
  is carried into the next portfolio land the way a footprint widen already is (`packages/supervision/rust/src/
  pending.rs`: "A widen no longer lands a plan commit of its own"), reuse or extend that mechanism, never a copy.
- (B) Plan and discussion status are store facts written directly (D27 (1)), replacing the plan's narrower
  "imported at land from the files" (plan.md "Artifact status facts").
- (B) An exclusive plan claim across machines keeps a compare-and-swap: the Event Store has no online coordinator
  and treats claims and leases as runtime state (`docs/platform/event-store/spec.md` §2); today the exclusion is the
  land push under the slot (D-ADR0082 item 7). The planner designs the replacement and says what it reused.
- (B) D-ADR0082 items 1, 5, 6 and 7 are superseded by a new record (never edited in place), in the plan's docs phase.
- Order: D1, phase 9 of `261205-1653` and phase 9 of `261125-2137` all edit `packages/supervision/rust/src/land.rs`;
  they never run in parallel on it.

**Non-goals.** Paths lands, catch-up and the other slot users' own flow (they only wait less); waiters that wait
instead of refusing (phase 17 of 261205-1653, p-yiowsownsw); cheaper gates (ds-sk6z2kthec, p-vyzy7isj3z); the merge
queue (p-r3qqgwtcai, which will call the same land door); speculative parallel gating of several queued lands
(revisit only if lands still queue after D1, research §5); load-induced git timeouts (p-7ww4jlg745).

**Acceptance criteria** (proposed marks; an unmarked criterion counts as core):

1. **[core]** (A) A branch land takes the merge slot only after its gates and regeneration passed; a test shows the
   slot free while the gates run, and another writer taking and releasing it in that time. (`#task-gate-outside-slot`, D1)
2. **[core]** (A) When the tip moved between gating and the slot: moved only outside every gate `when`,
   `regenerate.when` and regenerated file, the land re-merges and publishes without rerunning gates; moved in a
   gate-covered path, it releases the slot and gates again on the new tip. One owning test each. (D1)
3. **[core]** (A) After 3 lost races the land gates under the slot and lands. (D1)
4. **[core]** (A) The supervision spec "Lead to land" states the new order. (D1)
5. **[debt-ok]** (A) Measured from head tickets over one week after release: the slot hold of a delivered branch land
   at p50 under 30 s. (D1)
6. **[core]** (B) `fgos backlog add` makes no commit on main; the new row is visible to every session on the machine
   at once and its file reaches main with the next portfolio land. (`#task-portfolio-off-main`, D2)
7. **[core]** (B) A plan's status, claim and phase progress and a discussion's status are written as store facts
   with no commit on main per change; frontmatter is rendered at the checkpoint land. (D2)
8. **[core]** (B) Two concurrent claims of one plan, from two machines, end with one holder; a test proves it. (D2)
9. **[debt-ok]** (B) Counted over one week after release: commits on main that carry only `plans/` paths fall
   below 10% of today's (§3 row 19). (D2)

**Open points.** None block the planner. How (B)'s cross-machine claim is built is the planner's design (constraint above).

## 1. Trạng thái hiện tại

Round 1 (2026-12-07). Facts are scouted and measured (§3, §5). The main finding changes the question the backlog
row asked: doc, plan and backlog lands **already** skip the heavy gates (every heavy `land.gates` entry and
`land.regenerate` carry `when` globs over code paths). A small land waits because **another code land** holds the
slot through its own fetch, prepare, regenerate, gates, push and publish, about 5 minutes at the median. So the lever
is option 1: run the heavy work outside the slot and take the slot only to check the tip and publish. The existing
gate-reuse rule (a retry reuses passed gates when the trunk moved only outside every gate's `when`) is the
tip-moved policy already, so option 1 can reuse it instead of inventing one.

Open: q-ya5glgibkl asks the owner to confirm the direction (option 1 plus the reuse rule, a progress fallback, and the
split with p-yiowsownsw, phase 17 and p-vyzy7isj3z). Default if unanswered by 2026-12-08 12:00: settle on the
recommendation and hand to a planner.

Round 2 (2026-12-07, owner in chat): the owner asked for a sweep of every backlog row, plan and discussion about
writes that load or dirty main, to see whether any item already handles this problem. Result (§3 rows 14-17): **none
moves the gates out of the slot or shortens how long a land holds it.** The family splits into three groups: fewer
commits to main (done), waiters that wait instead of refusing (in flight), cheaper gates (in flight). The closest item is
the settled merge-queue design (ds-4pnwlztwq7 SR-D2/SR-D3, row p-r3qqgwtcai, proposed): it says code runs each merge
through `fgos land`, so shortening the slot inside the land door is what that queue would reuse, not a second door
beside it (L10).

Round 3 (2026-12-07, owner in chat): the owner asked for deep research on best practice and restated the pain: one
backlog line lands, one discussion line lands, every land waits, and a landing branch holds the gate while it tests.
Research in [research-merge-queue-practice.md](research-merge-queue-practice.md). Two findings:
(1) no merge-queue system (bors, GitHub, GitLab trains, Zuul, Tide, Uber SubmitQueue, Google TAP) holds the trunk
while testing; the serial step is only "main is still T, move it to C". Option A matches that, and fgOS's reuse rule
is the "retest only when the move can affect this change" policy Uber and others use.
(2) Teams keep project data (issues, backlog, reviews) **off the code trunk**: a tracker, git notes or per-item refs.
On fgOS main since 2026-12-01, 483 first-parent commits touched only `plans/backlog`, 445 only other `plans/` files,
8 discussions, 9 docs, against 28 that carried code (§3 row 19). For backlog facts this is already decided:
ds-3in4yb5thk criterion 11 `[core]` (owner Q5 A, 2026-12-04) says a `fgos backlog` write makes no commit on main and
reaches main only at a checkpoint render; its plan `261125-2137-domain-agnostic-item-component` is `ready`, not started.
Open in chat: whether plan-status and discussion writes should also leave main, and whether that belongs here.

Round 8 (2026-12-07): owner ordered that plan 261125-2137 takes the rest (no new item). Scouted: ds-3in4yb5thk
D27 (1) already makes plan and discussion status store facts, the plan narrowed it; the pending-widen mechanism is the
prior art for a new row riding the next land. D2 minted; hand-off written; **settled**.

Round 7 (2026-12-07): owner chose **A** for the slot (D1). Found while explaining plan 261125-2137: even after it,
`fgos backlog add` still lands the new row's file on main (prose is markdown truth, D24), and plan and discussion
status stay files on main imported into the store at land (plan.md "Artifact status facts"). Only fact changes
(status, priority, links) of backlog rows stop committing. §3 row 25.

## 2. Mục tiêu & đề bài

The owner asked (2026-12-07) why a small doc or config land gets stuck behind the merge slot, and whether the time the
landing door holds that slot can be cut to the minimum, for example by syncing and testing on the branch first and
holding the slot only for the final move of main. Today `fgos land` takes the target's merge slot at prepare and holds
it across the candidate merge, regeneration, gates, push and publish (`docs/platform/supervision/spec.md`, "Lead to
land"; `packages/supervision/rust/src/land.rs` `branch_attempt` and `drive`). Every other writer of main (paths lands,
`backlog add`, `--catch-up`, `git recover`, a discussion claim) queues behind it or refuses `merge-slot-busy`. The
outcome sought: the slot is held only for the steps that must be serial (check the tip, push, fast-forward), so
non-code writes to main wait seconds, not minutes, while main stays as safe as today: what lands was gated on the
exact tree it lands as, or on a tree that differs from it only by paths no gate covers.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|-------|-------|-----------------|
| 1 | What the slot covers today | clear | Branch land: `prepare_land` takes the slot (rank 20, waits `slot_wait_ms`), then regenerate, `run_gates`, `push_candidate`, `publish_land` all run under it (`land.rs` :1546-1900). Paths land: slot held across sync, gates, commit, push (spec "Lead to land"; `catch_up` :596). |
| 2 | Do doc-only lands already skip heavy gates? | clear: yes | `.fgos/config.yaml` `land.gates`: `run-tests.mjs`, `cargo fmt`, `export-command-selectors` and `land.regenerate` all carry `when` over `src/ apps/ packages/ bin/ scripts/ test/` (regenerate also `core/ domains/`). A backlog or docs land runs only `check-decision-citation-drift.mjs`; a plan land only `plan-contract-check.mjs`; both take seconds. Option 2 of the row is therefore already in place; what is left is waiting behind someone else's code land. |
| 3 | How long a land holds the slot | measured | Head tickets 2026-12-01..07 (`.fgos/runtime/head-tickets/*`, verb `land`): branch land delivered n=263, p50 301 s, p90 454 s; branch land refused n=294, p50 175 s, p90 397 s; paths land delivered n=340, p50 36 s, p90 126 s, max 463 s. Ticket time includes slot wait, so the paths tail is mostly queueing. Branch lands alone account for about 36 h of wall time in 6.5 days. |
| 4 | Tip-moved policy (rebase and rerun all, or rerun only on overlap) | clear direction, to confirm | The reuse rule already exists (`reusable`, `land.rs` :1994): gates passed on trunk T are reused on T' when T..T' touches no gate `when`, no `regenerate.when` and no regenerated file. Rerunning on every move would starve code lands, since most commits to main are non-code (`writes-to-main` rule: 88% non-code on 2026-11-25). |
| 5 | "Two green changes that break together" | clear | Covered by the reuse rule: if the trunk moved by a code path a gate covers, the gate reruns on the new merge. The candidate is always re-merged onto the new tip under the slot; only the gate result is reused. |
| 6 | Progress under contention | open, default proposed | With gates outside the slot, a code land can lose the race repeatedly when other code lands keep moving the trunk in gate-covered paths. Proposed: after N lost races (N = today's `MAX_RETRIES` 3) the attempt takes the slot first and gates under it, as today, so it always finishes. |
| 7 | What runs outside the slot | proposed | fetch, merge onto the current tip in a candidate worktree, regenerate, gates. Under the slot: re-read the tip; same tip, or moved only outside gate and regenerate globs: re-merge (cheap, `merge_tree`), check the regenerated files are unchanged, push, publish. Otherwise release and redo outside. |
| 8 | Paths lands | open | A paths land commits in the main checkout and its gates read the main checkout. Its gates are seconds already; moving them out of the slot gains little. Proposed: leave paths lands as they are. |
| 9 | Relation to p-yiowsownsw (recover, claim, backlog add wait for the slot) and phase 17 of plan 261205-1653 | clear | Complementary, not this topic: they make waiting doors wait up to `BUSY_CEILING_MS` instead of refusing within 5 s, and stop the holder refusing a live waiter (`land-abandoned-writer-mismatch`, 30 refused tickets this week). This topic shortens how long they wait. Phase 17 step 3 already covers `backlog add`; p-yiowsownsw keeps `git recover` and the discussion claim. |
| 10 | Relation to p-vyzy7isj3z (build once) and phase 9 (cargo test gate) | clear | p-vyzy7isj3z makes each gate cheaper; phase 9 makes code lands' gates longer (`cargo test {crates}`), which raises the value of moving gates out of the slot. Independent, no file overlap with this design beyond `packages/supervision/rust/src/land.rs`, which phase 9 edits: a planner must order after phase 9. |
| 11 | Option 3 (batch writes to main) | clear: out of scope | Already a standing rule (`writes-to-main`): land records once per checkpoint. No mechanism to build. |
| 12 | `git-timeout` at the backlog index step under load | out of scope | Load-induced git timeouts are p-7ww4jlg745; shorter slot holds lower the cost of one but do not fix it. |
| 14 | Sweep: already done, same family (fewer or safer writes to main) | clear | p-rjzck3f7mg (wake reports and progress notes stop landing one by one, done); p-huydgzc2wv (watcher counts notes vs code on main, done); p-qyngb673pm (main checkout fast-forward goes through the slot, done); p-f75u7xnkp5 (backlog add door, done); ds-ikrebviq4h (settled: land leftovers, unknown push, dirty tracked `.fgos/`; its non-goals name commit volume and build-once gates, not slot hold time); ds-7zo4bszuq7 D3 (busy and broken are two refusals, a busy lock waits up to one ceiling). None shortens the slot hold. |
| 15 | Sweep: in flight, complementary (waiters wait instead of refusing) | clear | Phase 17 of 261205-1653 (row p-kocmvdgak7: the holder no longer refuses a live waiter; `backlog add` waits up to `BUSY_CEILING_MS`); p-izacbgl3ou (proposed 2026-12-07, small plan that closes six blockages including p-yiowsownsw: recover and discussion claim wait for the slot); p-a5m3ezs4v4 (proposed: footprint widens cost one main commit each). They cut refusals and commit count; this topic cuts how long each wait lasts. |
| 16 | Sweep: in flight, complementary (cheaper gates) | clear | ds-sk6z2kthec (settled) D2 sets time targets for a land (< 2 min without Rust change, < 5 min with), D3 orders the land track (per-step timing, no rebuild when Rust input is unchanged, "a retry does not redo everything"), D5 one shared land Cargo target; carried by plan 261205-1653 and row p-vyzy7isj3z. Cheaper gates shrink the slot hold too, but do not take the gates out of it; with phase 9's `cargo test` gate a code land stays minutes long. |
| 17 | Sweep: closest overlap, the merge queue | clear | ds-4pnwlztwq7 (settled 2026-11-19) SR-D2: merge is a deterministic queue, code tests trunk + branch before it becomes trunk; SR-D3: code runs each merge through `fgos land`, the supervisor owns the queue; G11: the land door already builds the candidate as tip + branch and gates it. Row p-r3qqgwtcai (proposed, medium) has not started. Neither the discussion nor the row says how long the serial section lasts. This design is a change inside the land door that the queue would call, so it neither duplicates nor blocks the queue. A queue that later batches several branches into one candidate (GitHub `merge_group`) would build on the same "gate outside, publish under the slot" split. |
| 18 | Sweep: method | clear | `git grep -i -E` on origin/main `73d94867f2` over `plans/backlog`, `plans/discussions` and plan and phase files, for merge slot, slot busy, dirty main, writes to main, land queue/contention, catch-up, target-changed, optimistic, outside the slot. 48 rows, 30 discussions and about 60 plan files matched; the rows above are those whose subject is main's write load or the slot; the rest mention the slot in passing (lock crates, git port phases, release gates). |
| 19 | How much of main's traffic is not code | measured | `git log origin/main --since=2026-12-01 --first-parent`, each commit classed by its paths: 483 backlog only, 445 other `plans/` only, 8 discussion, 9 docs, 28 with code (973 total, 2.9% code). Every one passes the land door and the slot. |
| 20 | Industry practice (research, round 3) | clear | [research-merge-queue-practice.md](research-merge-queue-practice.md) §1-§5: tests never run inside the trunk lock; three retest policies (always, speculate, only on affecting moves); project data off the trunk; doc changes through a gate that answers fast; batching small changes. |
| 21 | Backlog facts off main | already decided elsewhere | ds-3in4yb5thk (settled 2026-12-04) criterion 11 `[core]`: a fact write through `fgos backlog` makes no commit on main; frontmatter and `plans/backlog.md` reach main only at a checkpoint render. Plan `261125-2137-domain-agnostic-item-component` (status `ready`); its phase 9 also edits `packages/supervision/rust/src/land.rs`, so it must be ordered with this design and with phase 9 of 261205-1653. |
| 22 | Plan status, plan notes and discussion lands off main | open, owner | Not covered by row 21: plan `status` and phase tables are files on main (445 commits this week); rule writes-to-main limits them to checkpoints but each checkpoint is still one land. Whether they also move to the store, and whether this discussion or another one owns that, is the owner's scope call. |
| 23 | Why the portfolio is on main today | clear (history) | D-ADR0079 (owner 2026-11-17): portfolio, board, backlog and plans are the project's truth, **live in the project repository and travel with it** (clone, branch, machine). D-ADR0082 (owner 2026-11-19, ds-an5r4pyyto): chose the form, **files under `plans/` on the trunk**, git history as change log, Event Store only for "what happens"; item 7 uses the landing merge slot plus Identity roles as the exclusion for a plan claim (`status: running` + `lead:`). The data-model discussion framed the choice as "files vs Event Store"; a grep of it finds no weighing of commit traffic on main or of refs outside the branch (notes, per-item refs, orphan branch). Main's traffic became visible after (21 commits/hour on 2026-11-25, rule writes-to-main). D-ADR0079 asks for "in the repository", not "on main": per-item refs outside `refs/heads/` would also travel with a clone (with a refspec). D-ADR0082's reversal condition names only "the portfolio must live outside the repository". ds-3in4yb5thk D24 (2026-12-04) already moves backlog facts to the Event Store with a checkpoint render to main, which narrows D-ADR0082 for backlog. |
| 24 | The most correct home for portfolio data (owner asked, round 6) | shaper recommendation, not settled | **fgOS already has the industry's "same repo, outside the branches" store:** the Event Store seals events as git objects on `refs/fgos/events/<machine-id>`, touches no work tree, index or HEAD, and machines push their own ref and fetch the others (`docs/platform/event-store/spec.md` §1, decisions Q1, Q2; D-ADR0055). It travels with the repo, satisfying D-ADR0079, and never touches main. ds-3in4yb5thk D24 already puts backlog facts there. Recommendation: split by kind of data, one home each: (1) settled authored text (spec, decision, a plan's text when `ready`, a settled DISCUSSION.md) lands on main once at its checkpoint; (2) live state (backlog facts, plan status, claim, phase progress, queue position) is events through one door, with `plans/backlog.md` and frontmatter rendered at checkpoints, extending D24 from backlog to plans; (3) working drafts (discussion rounds) stay on the discussion's own branch, as today; (4) code lands through the land door with option A. Not a separate tracker (does not travel), not a separate repo (two clones, no atomic "plan done with its code"), not a second ref mechanism (one authority). The hard point: the Event Store has no online coordinator and treats claims and leases as runtime state outside it (spec §2, rows "Claims and leases are runtime state", "Cross-machine success is provisional"), so an exclusive plan claim across machines needs its own compare-and-swap (today: the land push to origin under the slot, D-ADR0082 item 7). |
| 25 | What plan 261125-2137 removes from main, and what it keeps | clear | Plan `261125-2137-domain-agnostic-item-component` (`ready`, P1, 16 phases, `blockedBy` 261205-1709 and 261205-2102, both `ready`): a backlog fact write (status, priority, links, goal) makes no commit; `plans/backlog.md` and frontmatter are rendered into the next portfolio land. Kept on main: `fgos backlog add` lands the new row's file (prose, D24); discussion and plan status stay in their files, imported to the store at land ("Artifact status facts", plan.md ~:178). Its phase 9 edits `packages/supervision/rust/src/land.rs`. |
| 13 | Owning component | noted | `fgos authority locate` gave no strong owner (top match `execution-core`, score 4). By spec the land use case is supervision (`packages/supervision/rust/src/land.rs`) over the git Land port and merge slot (`packages/git/rust/src/land.rs`). No new component. |

## 4. Quyết định đã chốt

| ID | Decision | Rounds held | Source |
|----|----------|-------------|--------|
| D1 | A branch land runs merge, regeneration and gates **outside** the merge slot on the current tip T, then takes the slot only to re-read the tip: unchanged, or moved only by paths no gate `when`, no `regenerate.when` and no regenerated file names (the existing reuse rule), re-merge onto the new tip, push and publish; otherwise release and redo outside. After the retry cap of lost races (`MAX_RETRIES`, 3) the attempt gates under the slot as today, so it always finishes. Paths lands, catch-up and the other slot users are unchanged. | 1-7 (proposed round 1, unrevised) | owner chose A in chat, 2026-12-07 (question q-ya5glgibkl, cancelled as answered in chat) |
| D2 | Portfolio writes stop landing on main one by one, done inside plan `261125-2137` (amended by its planner), not a new item: a new backlog row is carried by the next portfolio land (pending mechanism), plan and discussion status, claim and progress are store facts (D27 (1)), D-ADR0082 superseded by a new record. | 3-8 (scope from round 3; owner order round 8) | owner in chat, 2026-12-07: "261125-2137 lo luôn được không, sao cứng nhắc phải mở item khác chi vậy, fix và thêm vào?" |

## 5. Q&A log

- 2026-12-07 11:30 — Round 1. Scouted `land.rs` (supervision and git), `.fgos/config.yaml` `land`, the supervision
  spec "Lead to land", phases 9 and 17 of plan 261205-1653, rows p-yiowsownsw and p-vyzy7isj3z. Measured land
  ticket durations for 2026-12-01..07. Finding: option 2 already exists through gate `when` globs; the cost is time
  behind other code lands. Asked q-ya5glgibkl (direction).
- 2026-12-07 11:40 — Round 2. Owner (chat): "em hiểu chúng ta đang thảo luận gì không?" Shaper restated the topic in
  plain words. Owner: "cần quét lại một loạt các backlog, plan, discussion khác đã có về việc làm dirty main xem có
  item nào đã xử lý cùng vấn đề không". Sweep done (§3 rows 14-18): no item already moves the gates out of the slot;
  closest is the merge queue (ds-4pnwlztwq7, p-r3qqgwtcai), which this design serves rather than duplicates.
- 2026-12-07 12:05 — Round 3. Owner (chat): "anh cần em research sâu về best practice cho workflow dạng này. thực tế
  mọi người tiếp cận kiểu gì. anh thấy một dòng backlog cũng land, 1 dòng discussion cũng land, land thì lại đợi, mà
  nhánh khác đang land thì cầm cổng ngồi test trong khi bọn khác chờ." Research written to
  research-merge-queue-practice.md; main traffic counted (row 19); ds-3in4yb5thk criterion 11 found (row 21). Asked
  in chat: scope of row 22.
- 2026-12-07 12:20 — Round 4. Owner (chat): "`Không ai để dữ liệu quản lý (backlog, issue, review) trên nhánh code`,
  tại sao chúng ta vẫn có trên main?" Traced D-ADR0079 and D-ADR0082 and the data-model discussion (row 23).
- 2026-12-07 12:30 — Round 5. Owner (chat): "mọi người không để trên main thì để dữ liệu quản lý ở đâu?" Answered from
  research §3a: tracker outside git; a separate proposals repo (KEPs, RFCs, PEPs); per-item refs or notes in the same
  repo; orphan branch; only settled decisions (ADRs, specs, changelog) on the trunk.
- 2026-12-07 12:40 — Round 6. Owner (chat): "đúng đắn nhất thì là approach nào?" Scouted the Event Store spec: it is
  already per-machine git refs outside the branches. Recommendation recorded as §3 row 24 (not settled).
- 2026-12-07 12:55 — Round 7. Owner (chat): "1. A; plan 261125-2137 là gì". D1 minted (held rounds 1-7);
  q-ya5glgibkl cancelled as answered in chat. Read plan 261125-2137 to explain it (§3 row 25).
- 2026-12-07 13:10 — Round 8. Owner asked why work-item appears here, then "chưa hiểu và chưa rõ" (shaper re-explained
  with a one-counter analogy: shorter time at the counter = D1; fewer people in line = portfolio off main), then
  "2. 261125-2137 lo luôn được không, sao cứng nhắc phải mở item khác chi vậy, fix và thêm vào?". D2 minted; settled.

## 6. Thiết kế đã chốt {#design}

Settled for the slot by D1 (owner A, 2026-12-07).

A branch land becomes optimistic. Outside the slot it fetches, merges the branch onto the current tip T in its
candidate worktree, regenerates and runs the gates whose `when` matches, recording T and the gates passed (the
existing `Gated` record). It then takes the merge slot and re-reads the tip T'. If T' = T, or T..T' touches no gate
`when`, no `regenerate.when` and no regenerated file (the existing `reusable` rule), it re-merges onto T', pushes and
publishes under the slot, and releases it: the slot is held for seconds. Otherwise it releases the slot and redoes the
outside work on T'. After the retry cap of lost races it falls back to today's order (slot first, gates under it), so
a land always finishes. Paths lands, catch-up and the other slot users are unchanged; they simply wait less.

```mermaid
sequenceDiagram
    participant L as land (branch)
    participant S as merge slot
    participant M as main / origin
    L->>M: fetch, read tip T
    L->>L: merge onto T, regenerate, gates (no slot)
    L->>S: acquire
    L->>M: read tip T'
    alt T' = T or moved outside gate globs
        L->>M: re-merge onto T', push, fast-forward
        L->>S: release
    else gate-covered move
        L->>S: release
        L->>L: redo on T' (after cap: gate under the slot)
    end
```

## 7. Danh mục hạng mục / task {#tasks}

### Portfolio writes off main, inside plan 261125-2137 {#task-portfolio-off-main}

- Goal: no portfolio write makes its own commit on main (hand-off criteria 6-9).
- §6 excerpt: §3 rows 21-25; D2.
- D-IDs: D2.
- Siblings: amends plan `261125-2137` (its phases 8, 9, 11, 15); ordered with `#task-gate-outside-slot` on `land.rs`.
- Draft verify: `cargo test -p fgos-supervision --test land` (pending row carried by the next portfolio land) and the
  door's own test crate for status and claim facts.


### Gate a branch land outside the merge slot {#task-gate-outside-slot}

- Goal: a branch land holds the merge slot only to check the tip, re-merge, push and publish.
- §6 excerpt: optimistic gating with the existing reuse rule and a fallback after the retry cap.
- D-IDs: D1.
- Siblings: after phase 9 of 261205-1653 (same file); complements phase 17 and p-yiowsownsw.
- Draft verify: `cargo test -p fgos-supervision --test land` with a case where a second land publishes while the first
  runs its gates and the first still lands, and a case showing the slot is free during gates.
