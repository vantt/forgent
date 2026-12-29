# Standing owner orders (portfolio)

Read by the secretary and the supervisor before ordering plans, discussions and backlog. Newest order first. Recorded by the secretary at the owner's order, relayed by lead:SUPERVISOR.

The strategic themes that rank every goal (the six themes and their order) are not orders: they live in `plans/strategic-themes.md` (`docs/platform/project-direction/spec.md`). This file keeps only operating orders.

## 2026-12-29 23:1x: run 261229-2303-faster-verify-by-better-test-selection on fg-server as soon as it is ready

Owner order, in chat to the secretary. Owner's words: "canh khi plan plans/261229-2303-faster-verify-by-better-test-selection xong thì bật làm ở máy fg-server luôn".

**Order.** When the plan is finished and `ready`, start its execution on fg-server (`host: fg-server-sqs7es`) without asking again. The secretary watches it. This does not stand in for the plan approval question, if the plan raises one.

**Done with this entry.** Delete it once the plan is `running` on fg-server.

## 2026-12-24 15:34: p-mvzxcjqlj2 is delivered with priority

Owner order, given in chat to a plain Claude Code session and recorded by it at the owner's order.

**Order.** Deliver `p-mvzxcjqlj2` (the mutation census makes every two Rust branches conflict) with priority. The plain Claude Code session that recorded this entry delivers it itself, right after it lands `p-nobk65t4lx`; open no other planner or lead for it.

**To undo.** Delete this entry.

## 2026-12-07 10:40: clear the merge-slot, landing and release blockages first, then one rc, then split the plans across the two machines

Owner order, relayed by lead:SUPERVISOR (mail 8ef4d0b5, fccd5ca7, c30ad644) and confirmed to the secretary by the owner in chat (option A). Owner's words, 09:47: "cứ một cái làm xong là thêm một thứ về tắt nghẽn được giải tỏa, sự ổn định và tốc độ được tăng thêm, tính năng có thể đợi sau." Reason: the host lost every head at 2026-12-06 about 10:27 and both running plans made no commit for about 23 hours.

**Order.**
1. Tier 1 first, so the merge slot, landing and release stop blocking: speed phase 17, unit-runs phase 10, and one small plan for `p-6rrwwlke77`, `p-nr4c6h5oz2`, `p-3rqqbow2zp`, `p-b74au44z64`, `p-mkhfs6wwbx` and the rest of `p-yiowsownsw` (check its overlap with speed phase 17).
2. Then one rc release built on fg-server2 (`fgos release check` green on a clean worktree first, pin file restored), staged to the other machine with fgctl, same digest.
3. Then plans are split across the two machines and each machine's share is planned. The priority order stays blockage, then stability, then speed. Stability means (a) gathering the scattered small faults and finishing them for good, and (b) the harness: `261205-2102-component-authority-active-gate` early, plus `261201-2353-verification-eval-engine`; other harness plans only when evidence says so. Features wait. The cap of two running plans stays.

**Machine split now (owner, about 10:30).** fg-server2 (`host: fg-server2-jdp2bv`): land, release, unit-runs, speed and the small blockage plan. fg-server (`host: fg-server-sqs7es`): `261205-2102-component-authority-active-gate`, then `harden-next-round` or `confinement-to-rust` when they become ready. `261201-2353` gets no host and waits behind unit-runs and speed, never in parallel with them. Final per-plan hosts are set after the rc exists.

**Done with this entry.** Plan 2102 got `host: fg-server-sqs7es`, lost its `blockedBy` on the speed plan, and phases 2 and 7 are parked (they share `land.rs` and `.fgos/config.yaml` with speed phases 8 and 9; lifts: the speed plan reaching done). Phases 1, 3, 4, 5 and 6 can run at once.

**Added 2026-12-07 15:2x (owner, in chat: fg-server is working on it).** `261124-1853-confinement-to-rust` belongs to fg-server (`host: fg-server-sqs7es`), set while it is still a draft. `harden-next-round` is not moved (it overlaps `component-authority/model`). Plan `261205-2102-component-authority-active-gate` is closed (done, landed at `fec1020de7`).

**Caveat.** fg-server is unverified: no recent proof it runs fgOS or which release. If its supervisor has not admitted 2102 within about 30 minutes of this land, flip 2102's host back to fg-server2 and tell lead:SUPERVISOR.

**To undo.** Delete this entry and set 2102's host back to `fg-server2-jdp2bv`; the earlier orders apply again.

## 2026-12-06 07:27: reduce blockage, stabilize and speed up first; plan A2 no longer waits for A1

Owner order, relayed by lead:SUPERVISOR and recorded here by the secretary. Owner's words: "ưu tiên giảm nghẽn, ổn định và cải thiện tốc độ trước, cả đêm mà 1 plan chạy không xong thì đúng là vấn đề."

**Order.** Reducing blockage, stability and speed come first. Inside that frame the supervisor decided: plan `261205-1653-stabilize-speed-resources-and-flaky-tests` (A2) does not wait for `261205-1653-stabilize-unit-runs-release-and-heads` (A1). It drops its `blockedBy` on A1 when its footprint does not overlap A1's, and takes a slot as soon as plan `261205-2203-planner-binds-to-backlog-row` lands. Inside A2 the disk, RAM, release-addon and B' lines go first.

**Changes.** This replaces only the A1-then-A2 part of the plan order in the 2026-12-05 21:16 entry; the rest of that order stands. Where the footprints do overlap, A2 keeps waiting for the overlapping A1 phases.

**To undo.** Delete this entry; the 2026-12-05 21:16 order applies again.

## 2026-12-06 07:22: no wake runs `fgos release run` until p-qejablaj6w lands and releases

Owner order 2026-12-05 ("release by the fastest manual route"), and the answer q-k3mfipgecd = A, whose fix is not done yet. Relayed by lead:SUPERVISOR and recorded here by the secretary.

**Order.** No wake runs `fgos release run` until the fix for `p-qejablaj6w` (a release run installs the tree it checked) has landed and been released. When a release is needed, raise coordination-help to lead:SUPERVISOR, who releases by the manual route.

**Why.** Wakes do not remember each other: last night a release run was started three times (c-2731034, c-3349162, c-80027), and the last was just stopped.

**To undo.** Delete this entry.

## 2026-12-05 21:16: plan order confirmed, and a small plan for p-7voq66pfrn runs before the head-permission group

Owner answers, relayed by lead:SUPERVISOR and recorded here by the secretary.

**Order.** The plan order is: `261205-0611`, then `261205-1653-stabilize-unit-runs-release-and-heads`, then `261205-1653-stabilize-speed-resources-and-flaky-tests`, then the component-authority gate plan, then the small plan for `p-gyn72duyeg`. `261205-1709` runs in parallel only when no file overlaps. The gate plan's land-door phase waits for the land-door phases of `261205-0611`; that is a technical constraint, not the order.

**Order.** `p-7voq66pfrn` (no head can create a discussion) gets one small separate plan that runs before the head-permission group (`p-6ock5utzfd` and its group).

**To undo.** Delete this entry.

## 2026-12-05 18:50: component authority becomes an active architecture gate, early in the stability work

Owner order, given to the secretary in chat.

**Order.** Component authority is the check and quality assessment of the system's foundation architecture. In the stability plan it must be present early and must actively act as gatekeeper, helping to assess and to design a structure that gets better over time. It is not a drafted refactor to run later.

**What the secretary did.** Opened backlog row p-dcht2cwhlm (P1), which lists the open component-authority rows it gathers. Opens a shaper for one discussion on what the gate checks, when it runs, what it blocks, and how quality is rated over time. Asks the supervisor to hold component-authority rows out of the Refactor group of the open backlog sweep and to place the plan that follows early in the stability order, right after the plans already approved (261205-0611, then A1 and A2). That placement is the secretary's ordering; the owner can change it.

**To undo.** Mark p-dcht2cwhlm dropped and delete this entry.

## 2026-12-05 10:06: when 1134 closes, admit 1306 before 0611

Order of the secretary, within the owner's approved list, at the supervisor's relay. It changes only the admission order of two plans already approved.

**Order.** When `261204-1134` closes, admit `261204-1306` BEFORE `261205-0611`. Why: phases 7 and 8 of `261204-2320` are parked on phases 3 and 2 of `261204-1306`; if `261205-0611` took the slot first, `261204-2320` would sit half done until it finished.

## 2026-12-05 06:10: one more small stabilization plan for five new rows, after 261204-2320, then stop

Owner order, given to lead:SUPERVISOR in chat (his words: "gom các dòng ổn định mới vào một plan nhỏ luôn") and recorded here by the secretary at the supervisor's relay. It adds one plan to the 23:2x order below and changes nothing else in it.

**Order.** Run ONE more SMALL stabilization plan after `261204-2320`, holding exactly these new unplanned rows:

- **P1:** `p-v5ee3ud76g` (the land-door footprint check skips `.fgos/` paths, so a lead cannot land a listed `.fgos/config.yaml` edit), `p-q3vwjxfg6o` (stale workspace crates in the shared land target make doc-tests fail with E0463), `p-ynyv25kr3d` (the release gate's `fgctl-init-download-sources` test does a real network download and timed out at 600 s).
- **P2:** `p-ah335xpqcj` (`activated_host_bin` reads `releasePath` without the launcher's digest and absolute-root rule), `p-q5zrq4pisc` (operation choice reads stored `run.json` and `result.json` with no size cap).

**Not in it.** `p-ldv3buicjb` (work-item restructuring, not stability; it waits for the next-plans discussion) and `p-ym7iigm6yp` (the owner still has to pick A or B). `p-fkx5mdmt42` is closed as a duplicate of `p-vnqtytfaes`, which plan `261204-2320` already holds.

**Then.** Stop and wait for the owner's next-plans discussion (the 17:5x order).

## 2026-12-04 23:2x: after plans 1134 and 1306, one or two small stabilization plans for nine named rows, then stop

Owner order, given to lead:SUPERVISOR in chat (his words: "rồi làm theo những gì em liệt kê") and recorded here by the secretary at the supervisor's relay. It fills the stop of the 17:5x order below with exactly the rows listed here.

**Order.** After plans `261204-1134` and `261204-1306` close, run ONE or TWO small stabilization plans holding exactly these unplanned backlog rows and no others, in this priority:

- **P1:** `p-afcct2wcum` (main keeps pre-land content staged), `p-5l2evsjdew` (land gate tests run against a stale release fgctl), `p-6haw7lnd3t` (request socket reply-size limit breaks plan-contract-check in heads; reopen the row or open a new one), `p-owuhoifa2p` (19 dead land candidates, 17G, and a 70G land cache never trimmed), `p-j4tqea7c6h` (`fgos questions` takes 6-12 s per call), `p-vnqtytfaes` (a unit resumed over an earlier attempt's edits), `p-jiiyn2oteu` (macOS and Windows CI as a separate non-blocking stage).
- **P2:** `p-grigol6jzj` (CI clippy is red), `p-siwamt2owf` (a renamed head cannot ack its questions).

**Not in it.** `p-ym7iigm6yp` (catch-up through the socket): the owner still has to pick A or B. The draft plans `261201-2353` and `261201-1234`, and the rewrite of `261125-2137` from the settled work-item-record set A, stay `draft` and are never admitted.

**Then.** Stop and wait for the owner's next-plans discussion (the 17:5x order).

## 2026-12-04 17:5x: after the stabilizer plans close, stop and discuss; admit only stability and speed items

Owner order, given to lead:SUPERVISOR in its chat (his words: "sau khi xong stablize plan thì nên dừng lại để thảo luận tiếp theo nên làm gì các kế hoạch gì tiếp theo, đừng bật các plan lớn, nếu anh chưa có động thái gì, em chỉ đưa vào làm các item liên quan đến sự ổn định và tăng tốc hệ thống."), relayed by the supervisor and recorded here by the secretary.

**Order.** When the stabilizer plans of `ds-mqxkeqf44j` close (tiers and late-rows plans 1134 and 1306), the machine stops opening new work and the owner discusses what plans come next. Until the owner opens that next-plans discussion or says otherwise, admission starts only items about the stability and the speed of the system. No large plan is admitted.

**Replaces.** The supervisor's relay says this supersedes the 2026-11-27 order (drafts by impact, then the November backlog). This file holds no entry dated 2026-11-27; the nearest is "finish November first" (2026-11-30 10:05). Both are read as lifted for admission after the stabilizer plans close; their text stays below unchanged as history.

**Relation to the 12:20 order.** The three stages of that order (owner batch, step-5 cleanup, back to other projects) are not started by themselves after the stabilizer plans close. The owner decides in the next-plans discussion which of them to open and when.

**Not decided.** What counts as a "large plan" and as a "stability or speed item": the supervisor judges each candidate and reports it when unsure. The owner has not opened the next-plans discussion yet.

## 2026-12-04 12:20: after the stabilizer, three stages in order: owner batch, step-5 cleanup, back to other projects

Owner order, given to the secretary in chat (his answer: "A") and recorded here by her. It extends step 5 of D4 (ds-mqxkeqf44j) and changes no earlier order.

**Order.** When the stabilizer plans (tiers 0-9 and their late-row plans) are done, in this sequence, each stage after the one before:

1. **One owner batch.** The secretary gathers every owner pick that waits (the decision-citation gate entry of p-gfdhojihyf, the three owner rows reopened by plan 261203-1922: p-ban7xykmtf, p-ychq22hffn, p-4cwsrjwf5f, the release recipe and `cargo test` in the land gate, the frozen Work store, Windows p-ffz65fjo6u, the gateway cluster ds-64l3h22msc, and the "left out: owner pick" tables of the tier plans) into one five-part batch.
2. **Step-5 cleanup, in this order:** close or cut the old `draft` plans; rewrite the architecture docs to match main; retire the decision kinds; component-authority for other projects. GitNexus stays later.
3. **Back to other projects.** fgOS exists to build other projects and run business workflows (D-ADR0035). At most one lane at a time works on fgOS itself; the rest serve what other projects need, ranked by the product priority (Ship Faster, then Release con nguoi).

**Not decided.** Which old drafts are worth keeping: the secretary has not read them; the planner of ds-mqxkeqf44j checks each before stage 2.

## 2026-12-02 17:45: "narrow B", one small ops-blockers plan before tier 1

Owner order, given to lead:SUPERVISOR in its session (his words: "làm B hẹp", after A, B and narrow B were laid out) and recorded here by the secretary at the supervisor's relay. It replaces that afternoon's A order for the five rows below only.

**Order.** One small stabilization plan holds only the five faults that stall the machine. It runs in the slot plan `261201-1206` frees, ahead of tier-1 plan `261202-1059`. The plan is `261202-1740-ops-blockers-the-five-faults-that-stall-the-machine`, written by the planner of `ds-mqxkeqf44j`.

1. `p-5bcerxiz6e`: a head's request socket dies when its scope is stopped for memory.
2. `p-7ug5z2ekpr`: a stale supervisor head blocks the wake.
3. `p-4gmuyocd76`: admission enforces the two-plan cap.
4. `p-2pv5c5o25g` and `p-copmhjykio`: the gate reaper misses leftovers, and `fgos-test-run-*` directories fill `/tmp`.
5. `p-sflqb47hog` (with `p-764oahrzmy`): a lead cannot commit in its own unit worktree.

**Stays on the earlier order.** `p-x27xexadzk` and `p-rx55njw5fq` still join their component's tier.

**Why.** Supervisor help tally for 2026-12-01 and 12-02 (`.fgos/runtime/tmp/supervisor-help-tally.tsv`): sockets died with their scope, a stale head blocked a wake for 30 minutes, three plans ran against a cap of two, `/tmp` filled, and tier 0 lost about two hours re-applying unit work by patch.

## 2026-12-01 12:50: at most two plans run at once in total

Owner order, answered A to lead:SUPERVISOR, recorded by the secretary at its request. It tightens item 6 of the evening order below: "at most two lanes" now means **at most two plans in total**, whatever lane they belong to.

**Cause.** Four leads ran at once and the disk filled (18 GB free at 12:50).

**Order.** Step 1b plans `261201-1155-no-new-node-files` and `261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts` finish first (1157 is done). Then lanes 2A (`261127-1247-component-authority-layerings`) and 2B (`261201-1203-git-settles-a-dead-writers-operation-itself`), two at a time. The 2A and 2B leads were told to park and their plans were set to draft.

**Ready plan `261201-1234-outside-tool-instructions-held-and-selected`** stays out of admission until 2A and 2B have run. No owner order places it earlier; if the owner wants it elsewhere in the order, this file says so with its date.

## 2026-11-30 (evening): order of all work D4, with Step 1b before lanes 2A and 2B

Owner order, given in the shaper chat of discussion `ds-mqxkeqf44j` (landed d5a3f271ed) and recorded here by the secretary at the owner's choice. It amends D4 and extends the 11:20 order. The discussion's own hand-off section holds the rest (tier scans, `cleanup-list.md`, D5).

**Step 1b runs before lane 2A (component-authority) and lane 2B (git recovers a dead writer), as soon as a lane is free:**

1. **Rotate heads onto a new release**, so landed fixes reach the heads that are running.
2. **One login per head.** A token renewal never logs out another head (`p-5i2avek4we`).
3. **Machine capacity.** One gate per machine (`q-tsonah3u7m`, answered A), a shared Rust build directory, gate checkouts reaped (discussion `ds-e6j4mqobei` is merged into `ds-sk6z2kthec`).
4. **The request socket keeps every flag** (`--sync`, `--override`) (`p-hrdctochba`, merged with `p-v5on3imj3d`).
5. **A logged-out or finished head never blocks its replacement.** The supervisor ends after one wake, and liveness and rotate treat an expired-login head as not live (`p-7ug5z2ekpr`, owner order 2026-12-01 08:40, P1 with `p-5i2avek4we`).
6. **A freed lane opens the next step's planner by itself.** On a plan-done or lane-free event the supervisor reads the newest standing order and starts the planner for the next unplanned step, at most two lanes, with no human push (`p-x27xexadzk`, owner order 2026-12-01 09:35, P1).

Step 3 of D4 keeps: provider fallback, and land judges only the candidate tree.

**Why.** Supervisor help tally on 2026-11-30 (`.fgos/runtime/tmp/supervisor-help-tally.tsv`): after plan 0840 was done the write-door asks stopped, and the remaining asks are login, disk and socket flags.

**Order after the three running plans:** 1b, then lanes 2A and 2B (at most two at once), then step 3, then tiers bottom-up. No new plan is opened by this order itself; a planner writes the plan for each item when its lane comes.

## 2026-11-30 11:20: no new plans; finish the running ones, two at a time

Owner order, given in the secretary's chat.

1. **Open no new plan and admit no draft plan** until the running plans below are done. Infrastructure that keeps blocking (land, widen, merge-slot, write doors) makes every added lane slower, so more lanes is not faster.
2. **At most 2 plans run at once.** First `261130-0840-confined-heads-use-write-doors`, and beside it `261127-1003-h2-step2-core-write-door` (one phase left, different files). Then, one at a time and in this order: `261117-0833-standardize-invocation-and-account-config`, `261129-0719-stop-wake-never-fire`, `261130-0940-any-agent-row-and-planner-claim`. A later plan starts only when an earlier one is done, or when the supervisor confirms it shares no file or door with the one running.
3. **Done means landed, checked live, and nothing half-done left on main.**
4. **A plan marked `running` with no live lead is set to `draft`** so the running count is true. This includes `261018-0914`, `261020-1757`, `261020-2014`, `261023-1649`, `261106-1216`, `261114-2051`. The program board `261017-1313` is a board, not a plan; the supervisor judges it.

## 2026-11-30: there is no owner hold on any plan, discussion or backlog row

The owner confirmed that no "owner hold" exists. An earlier secretary report (261128-1630, section Wait) wrongly listed one (component authority and its nine rows, plans 261125-1125, 261125-2137, 261124-1026, 261124-1853, 261127-1247) and the supervisor relied on it. That list is void: those plans take their normal place in the order (November first, 261130-0840 first of all). From now on a plan or row is held only when the owner's own order says so in this file, with its date.

## 2026-11-30 11:01: lead:SUPERVISOR helps only on incidents; 0840 first; one human ask per plan

Relayed by lead:SUPERVISOR from the owner.

1. **Plan `261130-0840-confined-heads-use-write-doors` stays first in the queue until it is `done`.** It removes most of the work heads now push to lead:SUPERVISOR (land, widen, merge-slot). Nothing else may be admitted ahead of it or take its lane or its files.
2. **Human-only work is one ask per plan.** Anything only the owner can do (`fgos run --override`, `fgos config ... --global`, logging an account in) is gathered into ONE request for the plan, with every exact argv listed in order, never asked step by step. A lead or head states the whole list in one owner question; the secretary relays it as one batch.
3. **lead:SUPERVISOR helps only on incidents.** Routine work of a head belongs to that head. A head that needs a routine step it cannot do goes to the rule above or to a backlog row, not to lead:SUPERVISOR.

**Measure.** lead:SUPERVISOR counts how often it is asked in `.fgos/runtime/tmp/supervisor-help-tally.tsv` (2026-11-30: 12 asks, 8 of them caused by a missing write door) to compare before and after 0840.

## 2026-11-30 10:05: finish November first, then go back

**Order.** Finish every plan, discussion and backlog row that arose in November 2026 before returning to work that arose in October 2026 or earlier. Origin month is read from the plan directory prefix (`2611`), and from `created` for discussions and backlog rows.

**Allowed exceptions.** A pre-November item that is already running, or that blocks or is a prerequisite of a November item, may continue; say so in the event or the plan note when you rely on this.

**How it is enforced today.** The admission order (`order` in `packages/supervision/rust/src/portfolio.rs`) ranks by priority, then `created` ascending, so at one priority an October plan is admitted before a November one. Until the code ranks by origin month, the order is carried by priority: every pre-November proposed backlog row that was P2 was lowered to P3 on 2026-11-30. Pre-November draft and ready plans (11 at P1 or P2 and `261030-1029-harden-gate-door-two-levels`) could NOT be lowered: the land gate refuses any edit to a plan without the `contract: plan-v1` marker (p-eldzmhlkl5). Until that gate or the admission order is fixed (p-24daj7rjgg), the supervisor must not admit a pre-November plan ahead of a November one, whatever its priority. Plans and rows with no priority already rank last. Running plans were left alone.

**To undo or restore.** The original priority of each lowered item is in the table below; put it back when this order is lifted.

**Follow-up rows.** p-jfa2jsuhil (put this order into the always-loaded product priority rule so every session reads it at start), p-24daj7rjgg (admission order ranks by origin month before priority/created).

| Kind | Item | Original priority |
|---|---|---|
| backlog | backlog/p-09351985-t-ch-core-verb-logic-th-nh-lib-g-i-c-c-l-p-cli.md | P2 |
| backlog | backlog/p-1837c4c7-a-pi-backed-run-keeps-no-transcript-so-a.md | P2 |
| backlog | backlog/p-26c4a4fd-pick-bin-fgos-mjs-case-pick-d-ng-1248-1303-t-o.md | P2 |
| backlog | backlog/p-3c9e7a15-every-third-party-dependency-gets-an-upgrade.md | P2 |
| backlog | backlog/p-3u7ntmlhyz-a-case-of-a-conductor-driven-workflow-cannot-be.md | P2 |
| backlog | backlog/p-4b7dd2ed-fgos-coding-exploring-skill-md-i-commit-context.md | P2 |
| backlog | backlog/p-4bkfiw7d3j-after-a-clean-launch-the-agent-in-a-herdr-pane.md | P2 |
| backlog | backlog/p-4c81ca74-fgos-plan-s-split-work-judgment.md | P2 |
| backlog | backlog/p-51f4eb7e-b-version-token-cho-ctr006-routing-handoff.md | P2 |
| backlog | backlog/p-58f890f3-case-a-phi-n-t-ng-t-c-fgos-pick-enterworktree.md | P2 |
| backlog | backlog/p-5d2e1c9a-18-tests-fail-on-a-clean-main-on-a-machine.md | P2 |
| backlog | backlog/p-68be2ae3-fgos-doctor-fix-is-all-or-nothing-and-can.md | P2 |
| backlog | backlog/p-73d99989-nghi-m-tr-ng-r-i-ro-m-t-d-li-u-th-t.md | P2 |
| backlog | backlog/p-7e41b0d3-the-gateway-s-own-dependency-tree-carries-7.md | P2 |
| backlog | backlog/p-7eb9e65b-fgos-and-agentkit-ak-overwrite-each-other-s.md | P2 |
| backlog | backlog/p-7lbid77g4g-fgctl-init-cannot-activate-a-fresh-clone-of-a.md | P2 |
| backlog | backlog/p-810b034e-t-ng-n-u-ra-l-c-i-u-tra-p-4c81ca74-2026-07-28.md | P2 |
| backlog | backlog/p-99951b9e-yaml-document-and-config-foundation-components.md | P2 |
| backlog | backlog/p-af05e742-fgos-discover-s-context-discovery-judgment.md | P2 |
| backlog | backlog/p-b91d487a-mergerunneritem-src-runner-merge-mjs-293-322-kh.md | P2 |
| backlog | backlog/p-cf1280a6-a-codex-council-seat-in-a-worktree-without.md | P2 |
| backlog | backlog/p-d2dc4f2e-an-agent-seat-started-through-herdr-sometimes.md | P2 |
| backlog | backlog/p-djznnfrbbe-a-milestone-can-be-accepted-by-an-evaluator.md | P2 |
| backlog | backlog/p-e6425aa9-5-follow-up-t-t-n-l-c-ng-track-dispatch-engine.md | P2 |
| backlog | backlog/p-fimvrao5qk-a-confined-session-is-recognised-only-by-an.md | P2 |
| backlog | backlog/p-hxpt42sf2w-migrate-quiesce-counts-any-process-whose.md | P2 |
| backlog | backlog/p-lwdpukgwhd-the-owner-s-chosen-assessor-seat-option-a-one.md | P2 |
| backlog | backlog/p-nykfevjxqf-event-payloads-are-not-masked-for-declared.md | P2 |
| backlog | backlog/p-shtdt7wpfh-the-closed-guard-catalog-has-no-primitive-for-a.md | P2 |
| backlog | backlog/p-tqbcrown4m-consent-for-a-milestone-has-no-defined-writer.md | P2 |
| backlog | backlog/p-uz3hc7gz37-the-coding-workflow-lets-a-plan-be-called.md | P2 |
| backlog | backlog/p-xtwobjzl2i-a-pass-on-one-tree-can-vouch-for-another.md | P2 |
