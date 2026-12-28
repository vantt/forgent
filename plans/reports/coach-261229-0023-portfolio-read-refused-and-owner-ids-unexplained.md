# Coach run — 2026-12-29 00:23 (+07)

Start ritual: `fgos questions` answers `needsYou: 7`; all seven were asked 2026-12-26T10:34–16:45Z by
`claude-*@fg-server` and none of them is this loop's. `plans/backlog.md` was read for every row named below.

Three problems worked, `coach.maxSignatures` = 3 and `coach.maxProposals` = 3, both spent. Nothing was settled, no
owner question was asked, and no rule, goal, memory or existing row was edited. Two `coordination-help` events go to
the supervisor, and one new backlog row is filed for the one shape no row owned. The row's file is pending in the main
checkout and lands with the next `fgos backlog checkpoint`, not with this report.

The one sentence this run wants the supervisor to read: **the classes the last run settled as noise are not noise, and
the fix its row plans would delete the only signal that the owner cannot tell what an id is.**

## What this run read

- Goal compass and views — `core/skills/fgos-coach/references/goal-compass.md`, `views.md`, `curation.md`, and
  `.agents/skills/fgos-coach/SKILL.md`.
- Goal sources — `core/instructions/product-priority-order.md:21` (Ship Faster), `:22` (Release con người), `:24`
  (DoD); `core/skills/_shared/owner-communication.md:38-46` (Part B, the owner's words).
- Fourteen views through `fgos metrics query --def core/coach/observe/definitions` — all answered, none `unmeasured`:
  `friction-hot`, `friction-returned`, `friction-cases`, `friction-by-ref`, `producer-silence`, `fix-effect`,
  `phase-time`, `plan-lead-time`, `plan-no-progress`, `m2-owner-wait`, `m3-interventions`, `plan-owner-wait`,
  `m7-first-pass`, `plan-failure-rate`.
- Friction — `fgos friction rank --limit 40 --json` (unsettled per signature), `fgos friction list --json`
  (2,138 records, against 1,812 when the last run read it on 2026-12-26), and the private text store beside each
  `unexplained-id` and `misread-goal` record (138 joins, all answered).
- Owner questions — `fgos questions` (7 open), `fgos questions --answered --json` (66 answered).
- Backlog — `fgos backlog query health` (`openRows: 711`, against 675 on 2026-12-26), `fgos backlog show` on
  `p-ygiuqi3y2e`, `p-3zmm5jihmg`, `p-5yh2vvo5r6`, `p-b2gs5epuy2`, `p-3p4v2masrz`, `p-cyozl74xji`, `p-loogae43oi`,
  `p-ek72npfrkg`.
- Live probes, all run in this session: `fgos supervisor plans --json`, `fgos session list --json`,
  `fgos backlog query order --json`, `fgos gate show --json`, `fgos lock-status --json`, and the two cache directories
  the seats read.
- Code — `packages/session-host/rust/src/forwarder.rs`, `packages/run-supervisor/rust/src/head_request.rs`,
  `packages/human-gate/rust/src/ops.rs`, `packages/execution/engine/src/confinement/policy/resolver.rs`,
  `scripts/ort-static.mjs`, `apps/fgos/src/wiring/owner_reaction_hook.rs`,
  `packages/observe/contracts/owner-signals.v1.json`, and the two skills whose steps the refusals block
  (`core/skills/fgos-supervisor/SKILL.md:15`, `core/skills/fgos-coach/SKILL.md`).

## How the problems were picked

Rank = the goal hurt in `core/instructions/product-priority-order.md:21-24`, then the unsettled count; a signature
whose whole behaviour a row already owns is not worked again.

| Choice | Signature(s) | Goal rank | Unsettled | Status after this run |
|---|---|---|---|---|
| Problem 1 | `reply-too-large` 66 + `session-list-reply-too-large` 14 | 1 | 80, live 2026-12-28T15:40Z | two rows own it since 2026-12-22, no lane; escalated |
| Problem 2 | `unexplained-id` 42 + `misread-goal` 21 | 2 | 63, live 2026-12-28T15:16Z | the last run's reading of it is wrong; escalated, not settled |
| Problem 3 | `verb-timeout` 48 + `verb-timeout-confined-checkpoint` 5 | 1 | 53, live 2026-12-28T08:45Z | row owns the timeout half since 2026-12-22; the ticket half is new |
| Read, not worked | 7 families, 96 unsettled | — | every one already named by an open row or fixed | see the table below |
| Filed | the merge-consent answer that records nothing | 2 | 1 record, one owner answering twice | new row |

Nothing was settled this run, on purpose. The last run settled four classes as `filed:<row>` and three of them came
straight back: `unexplained-id` 42 new records since 2026-12-26T07:11Z, `misread-goal` 21, the two ort families 3. That
is the pattern row `p-loogae43oi` names, and settling again while the rows still have no lane would make this report's
own ledger read zero on work still happening. The count is the evidence; it stays.

---

## Problem 1 — A supervisor cannot read the portfolio its own skill tells it to read first

**Signatures:** `reply-too-large` 66 unsettled across 26 refs (2026-12-23T00:11Z → 2026-12-28T15:40Z) and the sibling
`session-list-reply-too-large` 14 across 12 refs (2026-12-22 → 2026-12-27). Producer `supervisor` on 59 of the 66.
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` (a wake spends its first minutes working
around a refusal), and DoD — `:24` (nothing reproducible returns the state the wake is asked to judge).

**Diagnosis.** `core/skills/fgos-supervisor/SKILL.md:15` makes `fgos supervisor plans --json` the wake's first read
and forbids the alternative ("never a chat and never a file's frontmatter"). The verb is refused by the reply cap, so
the wake must read frontmatter anyway.

Measured in this session, and the growth is the point:

| Verb | 2026-12-24 | 2026-12-26 | today | cap | cap lives in |
|---|---|---|---|---|---|
| `fgos supervisor plans` | 63,814 | 65,615 | **75,684** | 60,000 | `packages/session-host/rust/src/forwarder.rs:21` |
| `fgos session list` | — | 74,772 | **81,879** | 60,000 | same |
| `fgos backlog query order` | 696,963 | 743,528 | **780,645** | 262,144 | `packages/run-supervisor/rust/src/head_request.rs:2381-2394` (`4 * STDOUT_LIMIT`) |

Each verb emits every open row or every plan with all of its reasons and nothing pages them
(`packages/work-item/rust/src/query/value.rs:722-735` for the ordering view). Thirty-six rows were added since
2026-12-26 and `query order` grew 37,117 bytes — 1,031 bytes per row — so the two 60,000-byte views pass their cap
faster the healthier the backlog gets: `plans` crossed it around 2026-12-24 and is now 26% over.

**Rows that own it, and have no lane.** `p-ygiuqi3y2e` (2026-12-22, area supervisor) and `p-3zmm5jihmg` (linked
`related:` to it) both sit at `backlog`, claimed:false, no plan, while the class fired 7 times in the last three days.
`p-plowcjzpob` owns the third half (`query order`) since the same day.

**Disposition: escalated, nothing filed.** The class mixes three doors with two different caps, and one `--class`
settle would hide two of them; I also saw this run that the refusal text is the only place the byte count is visible,
so a head learns the size of what it cannot read only by reading the refusal. `coordination-help` raised with the
table above and the two row ids.

## Problem 2 — The owner asking "what is this id" is the standard being broken, not a false alarm

**Signatures:** `unexplained-id` 42 unsettled across 13 refs (2026-12-26T07:11Z → 2026-12-28T15:16Z) and
`misread-goal` 21 across 8 refs (2026-12-26 → 2026-12-28). Both layer `owner-communication`, producer
`owner-reaction-hook`, disposition `advisory`.
**Goal:** Release con người — `core/instructions/product-priority-order.md:22`; the rule it measures is
`core/skills/_shared/owner-communication.md:42-43` — "the first mention of a role, lane, id or term gets one plain
phrase; a pointer to a numbered item names the item; an id is only a secondary handle."

**Diagnosis, and where it disagrees with the last run.** The 2026-12-26 report read these two classes as ~70% noise
and settled them to `p-5yh2vvo5r6`, whose subject is that the hook's phrases are too broad. That reading counted "the
owner asking a question" (39 records) and "an ordinary negative sentence" (10) as false positives — but those are
exactly the two shapes a broken presentation produces: the owner cannot map a token an agent wrote, and the owner
correcting what the agent took the goal to be.

Both classes carry the owner's own text in the private store, so I joined all 138 records (42 + 21 unsettled plus the
95 settled on 2026-12-26) and read them:

| What the matched text is | Records | Reading |
|---|---|---|
| A pasted program frame (`<task-notification>`, `<pasted_content id=…>`) | 27 | true false positive: not the owner's typed words |
| The owner naming an id and asking what it is | 20 | the rule at `:42-43` broken; 6 prove it by naming an id the agent wrote in the message right before |
| The owner restating or narrowing the goal, no id in it | 91 | what `misread-goal` means; several are the owner correcting a plan shape in the same turn |

So 27 of 138 (20%) are noise, not 70%, and the payload frame is the whole of it. Three examples from yesterday, all in
sessions where the agent's previous message carried the id bare: `rnd:b04b3c879cb6bdfd2ca14eed928dcbf6`
(09:39Z, `p-visehu5hoy`), `rnd:897516e78c7e65dd69436eb71f2e9566` (10:52Z, `p-zhrxtog5j2`),
`rnd:6fa7e32860e0cc354a75274937e087b1` (15:16Z, `p-o6lw2ypfia`). The owner had to ask what three different ids were
on the same day; `p-zhrxtog5j2` is the supervision-redesign row, so the agent reporting on it was doing so in a token
the owner does not carry.

**Why this matters more than the count.** `p-5yh2vvo5r6` is titled "stops flagging `unexplained-id` on task
notifications and generic Vietnamese words". Its planned mechanism narrows the phrases, and the phrase is not the
problem: "là gì" fired *correctly* in all 20 of those records. A planner reading that title fixes the 27 payload
records and deletes the 20 that are true, which is worse than today, because the 20 are the only machine-readable
evidence that the owner keeps meeting unexplained ids.

**Disposition: escalated, nothing filed, no owner question.** The row exists and covers the behaviour only if it is
re-scoped to "the payload frame is not the owner's words; an id or a class word an agent wrote with no plain phrase is
what the class is for". A rule change would be the obvious place for that sentence but the coach's own door forbids a
question naming a rule file or code path (`.agents/skills/fgos-coach/SKILL.md:52-57`, the lesson the last run learned
the hard way), so this is the supervisor's to route — `coordination-help` raised, naming the 20 record ids' shape and
the row.

## Problem 3 — A confined head's checkpoint is cut at 60 s, silently, and its wait is not the render

**Signatures:** `verb-timeout` 48 unsettled across 41 refs (2026-12-11T18:47Z → 2026-12-28T08:45Z) and
`verb-timeout-confined-checkpoint` 5 across 4 refs (2026-12-27 → 2026-12-28). 39 of the 48 and all 5 name
`fgos backlog checkpoint`; producers are `supervisor` 34 and `secretary` 9.
**Goal:** Ship Faster — `:21` (every wasted wake), and DoD — `:24`: the render is the step that makes the event record
visible, and when it is cut the trunk keeps showing a state nobody wrote.

**Diagnosis.** Three facts, each checked this run.

1. **The cap.** `VERB_TIMEOUT` is 60 s (`packages/run-supervisor/rust/src/head_request.rs:44`) while a checkpoint has to
   land (`fgos backlog checkpoint --help`: "renders the work-item files and lands them"). Two wakes record the cut at
   60.09 s and at "about 3 minutes"; `p-b2gs5epuy2` (2026-12-22) names exactly that and sits at `backlog`, unclaimed.
2. **The wait, not the render, is what fills the 60 s.** The same verb takes the target's merge slot and then the
   checkpoint mutex before it touches a file (its own help text), and lands take as long as they take: in the
   `merge-consent-missing` records of the last three days the `prepare` step alone ran 2,764 ms to 45,699 ms, and
   `writes-to-main` puts main at about 21 commits an hour. So a checkpoint that is 4 s of rendering loses to whoever
   holds the slot, and the caller cannot tell which happened.
3. **The state cost is real and still on origin.** The 2026-12-28T05:04Z record says origin's plan files "still show
   running for plans recorded done (for example 261226-1418, 261226-1303)". Nothing on the refused path repairs that,
   and a refused checkpoint answers `{refused: verb-timeout}` with an empty detail — no ticket, no id to poll. Compare
   `fgos coding verify`, which answers a ticket (`c-168868-1798436664614` in the 2026-12-28T08:45Z record): the same
   wait exists there, and it is bearable because the caller holds a handle.

**Disposition: escalated, nothing filed** (raised, `08ce4191181146c9`). The timeout half is `p-b2gs5epuy2`'s and I did not measure the checkpoint
myself — the verb is granted to two personas and it lands for real, so a coach head cannot time it without writing to
main. The half no row owns is the answer shape: a cut checkpoint should answer a ticket, as verify already does, so a
later wake can read the outcome and a red is not confused with a stall. `coordination-help` raised naming
`p-b2gs5epuy2` and that half.

---

## Filed: one row

**`q-` answer that records nothing.** `rnd:9516010af384946fb8ad9a3b2e0e0c61` (2026-12-28T10:47Z, plan
`261228-1700-close-heads-and-land-fix-rows`, producer `supervisor-rescue`): "the consent question was asked through the
in-session prompt with translated, lettered option labels, so the click was not recorded (`question-unclear`) and the
owner had to answer twice. The refusal text of land does not say the option labels must be copied exactly."

The refusal is `merge-consent-missing` and its text does name the answer command —
`packages/human-gate/rust/src/ops.rs:364-380` prints `fgos questions answer <ask> --option "<label>"` — but it does not
say the label must be copied verbatim from the ask, so a person translating it for the owner produces an answer the
store cannot match and the merge waits again. Cost: one extra owner round trip on a gate the owner never refuses —
43 of 43 answered gate questions in the store are "approve", 0 declines, over 2026-12-16 → 2026-12-27. Filed as one row,
`p-btoie4ybcx`, area `human-gate`, `workType: bug`, related `p-cyozl74xji` (the hook that drops mismatched session ids on the same
door).

## Read, and not worked (each with what owns it)

- **`merge-consent-missing`** 22 unsettled, live 2026-12-28T16:30Z — mostly the designed ask: `fgos gate show` reads
  189 subjects, 172 of them merges, holding 212 policy grants and 69 answer grants, 2 pending. The gate is not broken;
  the shapes that still ask are the lands outside an admitted plan footprint (28 of 34 refusals name a `fix/`,
  `integrate/`, `land/`, `project/`, `store/` or `safety/` branch, only 6 name a `/plan` branch), and the mechanism that
  would cover them, merge consent by plan footprint (`777fcb15b7`, 2026-12-18), has its live re-measure still open
  (`p-ieorhtfdmv`). Left for that measurement, not re-filed.
- **`review-*` family** 45 records, all on 2026-12-26 and none after 14:05:39Z; `b3abbeb4e9` landed 21:09:52 +07
  the same evening ("the keeper starts no step of a workflow case"). Two and a half days clean: this one is fixed,
  and the class is history rather than a finding.
- **`ort-lib-path-unset-in-seat`** 6 + **`ort-lib-location-unset`** 4, last 2026-12-28T15:26Z. Proven this run: the
  pyke cache holds three target triples (`aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`),
  and `single_ort_lib_dir` answers a library only when exactly one exists
  (`packages/execution/engine/src/confinement/policy/resolver.rs:479-486`), so no seat ever gets `ORT_LIB_PATH` on this
  machine; and the static archive the build entry points fetch (`~/.cache/fgos/ort-static/1.31.1`,
  `scripts/ort-static.mjs`) is mounted by nothing, so `ORT_LIB_LOCATION` is missing too. `p-3p4v2masrz` (2026-12-22)
  names the first mechanism; the second has no row. Not settled, because the row covers half.
- **`land-conflict-aborted`** 23, last 2026-12-26; `p-ek72npfrkg` owns the shaper half and the 2026-12-26 run proved
  the born-behind-its-own-stub mechanism (20 of 23 discussion branches). Nothing new to add.
- **`land-gate-failed`** 31, no record after 2026-12-16; **`git-output-limit`** 18, none after 2026-12-15;
  **`retrospective-door-*`** (64 + 29 + 6) and the old `verify-miss` bulk, none after 2026-09-11. Stale or retired.
- **`worktree-installation-link-counts-as-dirty`** 9 and **`main-checkout-dirty-overlap`** 9, both live
  (2026-12-28); `p-wfpcburno7` and `p-vsjoa5am6p` own that ground and both are unplanned.
- **`m2-owner-wait`**: 582 questions, 3,088.5 h of owner wait, median 0.72 h, 38 over 24 h. The tail is not new work:
  it is the same rows above, plus 216 references to plan directories that no longer exist (`ref:plan` coverage is
  366/582), which is a view that cannot answer rather than an obstacle.

## What goes to the supervisor

Three `coordination-help` events, no rows:

1. **Problem 1** (raised, `9d063347246f9d3e`), with the byte table and `p-ygiuqi3y2e` + `p-3zmm5jihmg` + `p-plowcjzpob`: three views, two caps,
   seven days, no lane, and the growth is per new row so waiting makes it worse.
2. **Problem 2** (raised, `46251a26e92dbf32`), with the 138-record reading and the warning that `p-5yh2vvo5r6`'s stated mechanism ("phrases too
   broad") would delete the 20 true records: either re-scope the row to the payload frame plus "an id or class word an
   agent wrote with no plain phrase", or split it into two rows so the true half survives.
3. **Problem 3** (raised, `08ce4191181146c9`), with `p-b2gs5epuy2` and the half it does not cover: a checkpoint that
   will lose the merge slot should answer a ticket, as `fgos coding verify` already does.

## Judging the coach itself

1. The last run's classification of these two owner classes as ~70% noise was wrong on the same data I read, because
   it judged what the matched phrase is without asking whether the phrase was the *right* reaction to the agent's
   previous message. The join with the private text that makes this visible is cheap; the next run should do it first.
2. It also spent its third slot on nothing, and the report says so plainly — that is not the defect; the defect is that
   the four settles it wrote down read as closes and three of them came back within a day.
3. This run's own limit: it did not measure `fgos backlog checkpoint` (granted to two personas, and it lands), so
   Problem 3 carries a mechanism read from the code and the record set, not from a clock. It says so here rather than
   dressing the inference as a measurement.

## Probes anyone can rerun

```
fgos supervisor plans --json     # reply-too-large, 75684 bytes over 60000
fgos session list --json         # reply-too-large, 81879 bytes over 60000
fgos backlog query order --json  # reply-too-large, 780645 bytes over 262144
fgos backlog query health --json # openRows 711
fgos gate show --json            # 189 subjects: 172 merge, 17 plan; 212 policy + 87 answer grants, 2 pending
ls -d ~/.cache/ort.pyke.io/dfbin/*/*   # three target triples: the reason no seat gets ORT_LIB_PATH
ls -d ~/.cache/fgos/ort-static/*       # present, and mounted by no resource
fgos friction rank --limit 40 --json   # unexplained-id 42, all after the 2026-12-26 settle
```

The coach stops after this report.
