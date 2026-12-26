# Coach run — 2026-12-26 12:21 (+07), fg-server2

Start ritual: `fgos questions` answers `needsYou: 17`, and the one question this loop owns —
`q-mrbgkg7glw` ("Say in the communication standard that only your own typed words are a reaction signal?"), asked
2026-12-20T13:23Z — is no longer open: it **defaulted** at 15:24Z, and its stated default is "the coach leaves
Proposal 3 unapplied and reports this signature again in its next run". This run resumes there. `plans/backlog.md` was
read for every row named below.

One problem filed as a new backlog row (`p-nalq6tdg6j`, linked `--related` to `p-plowcjzpob` and `p-ma642qgxb6`), one
problem left with its already-filed row, 38 open friction rounds settled across 4 signatures, one environment-level
pattern escalated to the supervisor as two `coordination-help` events, and one owner question attempted, then withdrawn
when I found the coach's own anchor rule forbids its scope (the finding is on the supervisor's queue against
`p-5yh2vvo5r6` instead). No rule, goal, memory or row was edited in place. The new row's file is a pending file under the main
checkout; it lands with the next `fgos backlog checkpoint`, not with this report.

## What this run read

- Goal compass and views — `core/skills/fgos-coach/references/goal-compass.md`, `views.md`, `curation.md`, and
  `.agents/skills/fgos-coach/SKILL.md`.
- Goal sources — `core/instructions/product-priority-order.md:21` (Ship Faster), `:22` (Release con người), `:24`
  (DoD); `core/skills/_shared/owner-communication.md` (T1-T12); `fgos backlog query goals`.
- Ten views through `fgos metrics query` (`coach-outcomes`, `fix-effect`, `friction-by-ref`, `friction-cases`,
  `friction-hot`, `friction-returned`, `producer-silence`, `rule-evidence`, `startup-tokens`, `token-waste`); all ten
  answered, none `unmeasured`.
- Friction — `fgos friction rank --limit 45 --json` (the unsettled count per signature), `fgos friction list --json`
  (1,812 records), and `fgos friction show session:<id>` for the 29 sessions behind the two owner-communication
  signatures.
- Owner questions — `fgos questions` (17 open), `fgos questions show q-mrbgkg7glw`, and the question store.
- Backlog — `fgos backlog query ready|order|order --lens goal|health|top-unblock`, `fgos backlog show` on
  `p-plowcjzpob`, `p-tnzd2tweod`, `p-ek72npfrkg`, `p-3p4v2masrz`, `p-e3arjew7jh`, `p-5yh2vvo5r6`, `p-wfpcburno7`.
- Code — `packages/work-item/rust/src/query/ready.rs`, `packages/work-item/rust/src/query/value.rs`,
  `packages/work-item/rust/src/model/vocabulary.rs`, `packages/work-item/contracts/work-item-vocabulary.v2.json`,
  `packages/run-supervisor/rust/src/head_request.rs`, `packages/session-host/rust/src/forwarder.rs`,
  `apps/fgos/src/wiring/owner_reaction_hook.rs`, `packages/observe/contracts/owner-signals.v1.json`.

## How the problems were picked

Rank = the goal hurt in `core/instructions/product-priority-order.md:21-24`, then the unsettled count, and a signature
already owned by an open row is not worked again (`coach.maxSignatures` = 3).

| Choice | Signature(s) | Goal rank | Unsettled | Status after this run |
|---|---|---|---|---|
| Problem 1 | `unexplained-id` (41) + `misread-goal` (21) | 2 | 62 records, live at 05:04 today | row exists; the text fix asked again (its question defaulted) |
| Problem 2 | `query ready` empty over 675 rows | 1 | no signature yet — measured from the door, not from friction | filed — new row |
| Read, not worked | 5 families, 113 unsettled records | 1 | every one already owned by an open `proposed` row | settled where the row is the whole behaviour, escalated where it is not |
| Escalated | the settle-as-filed act itself | 1 | 21 records after their owning row existed | `coordination-help`, no row |

Slot 3 was not spent: after Problem 2 no live rank-1 signature was left unowned. That fact is this run's escalation.

---

## Problem 1 — The owner-reaction signals fire on the owner asking a question

**Signatures:** `unexplained-id` 41 unsettled (17 sessions, 2026-12-22 → 2026-12-26T05:04Z) and `misread-goal` 21
unsettled (13 sessions, 2026-12-18 → 2026-12-26T04:45Z). Both layer `owner-communication`, producer
`owner-reaction-hook`, disposition `advisory`.
**Goal:** Release con người — `core/instructions/product-priority-order.md:22`; the compass measures that goal as this
layer (`core/skills/fgos-coach/references/goal-compass.md:27`).

**Diagnosis.** `matched()` lowercases the prompt it is handed and substring-matches each phrase with a word-boundary
guard (`apps/fgos/src/wiring/owner_reaction_hook.rs:62-74`); nothing asks who wrote the text, or whether the text is a
question. T3's phrases are `["là gì", "ai", "cái nào", "khoan"]` and T4's are `["không phải", "cần lưu ý", "em có hiểu
ý anh không"]` (`packages/observe/contracts/owner-signals.v1.json`). Three of T3's four are the interrogatives Vietnamese
uses to ask for information, so **every genuine question the owner asks scores as "the agent used an unexplained id"**.

Reading all 70 records behind both signatures across their 29 sessions, by what the matched prompt actually is:

| What the matched text is | Records | Signature it fired |
|---|---|---|
| The owner asking a question (`4 items này là gì:`, `ai sở hữu plan …?`, `ghi cụ thể D1-4 là gì`) | 39 | all `unexplained-id` |
| An ordinary negative sentence (`đồ của dự án, không phải đồ của fgos`) | 10 | all `misread-goal` |
| A program's words — `<task-notification>`, `<pasted_content id="e101">` | 10 | 5 + 5 |
| `khoan` — a real "stop" reaction | 8 | all `unexplained-id` |
| Other | 3 | — |

So 49 of 70 are an ordinary sentence shape and 10 more are a program's words; 8 are plausibly the owner's real
reaction. The layer whose whole job is reading the owner is ~70% noise, and it is the layer the compass ranks Release
con người by.

**This is a defaulted question, not a new one.** The 2026-12-20 run asked exactly this (`q-mrbgkg7glw`, three options,
A recommended: the guard paragraph plus a frame filter) at 13:23:08Z and the store's own two-hour TTL took the default
at 15:24:11Z — 01:24 on 2026-12-21 in the owner's time. The question's prose promising the answer until
"2026-12-22T13:00:00Z" was overridden by that TTL, which is a second small defect: the written default and the enforced
deadline disagreed by two days. It was acked at 16:10Z by another session, never answered by the owner, and Proposal 3
was left unapplied — as the default said. `answerStillAccepted` is still `true`, so the owner can answer it today.
Nothing has changed since except the volume: 12 records of `wrong-language` then, 62 of `unexplained-id` +
`misread-goal` now, and `wrong-language` has fallen to 4.

**Disposition: row already exists — `p-5yh2vvo5r6`** ("the owner-reaction hook stops flagging unexplained-id on task
notifications and generic Vietnamese words"), `proposed` since 2026-12-19, which is one day before the question was
asked. Both signatures settle to it (62 records). Its title covers the behaviour; the mechanism it names ("phrases too
broad") does not cover the *question* shape, which is why the proposal below re-asks with that added.

**Proposal 1 (withdrawn — routed to the supervisor instead; the text stands below for whoever plans `p-5yh2vvo5r6`).** I
asked it as `q-b3525gvgvw`, then cancelled it: `.agents/skills/fgos-coach/SKILL.md:52-57` says a coach question's `ref`
is `case:coach-<yymmdd>-<hhmm>` and its `parts.scope` names only paths under `plans/reports`, never a rule file or a
code path, and this ask named `core/skills/_shared/owner-communication.md:179` and the hook. The skill carries this
rule beside the older bullet that says small instruction text goes in one batched question, and I followed the older
bullet; the newer one is the one the door means, so the fix goes to the supervisor against `p-5yh2vvo5r6` and this
section is its draft. The door also refused `--supersedes q-mrbgkg7glw` (`question-not-open`: an acked question cannot
be superseded through it) before the cancel, which is its own small defect — recorded as a friction, below.

- **A (recommended)** — replace the paragraph at `core/skills/_shared/owner-communication.md:179` with the guard text
  (only the owner's own typed words are a reaction; a program frame is never one of T1-T12; a phrase that sets the
  language or length is an instruction, not T9), and make the hook skip a program frame **and** treat an interrogative
  as a question: a prompt whose matched phrase is part of a question being asked (`… là gì?`, `ai …?`, `cái nào?`) is
  not T3. One paragraph, one filter before `matched(prompt)` (`owner_reaction_hook.rs:161`), one test beside the hook's
  existing one (`apps/fgos/tests/owner_reaction_hook.rs:103`), `npm run build:skills`.
- **B** — the paragraph only, no filter: the standard then says whose words count and the hook keeps firing anyway.
- **C** — do nothing; the coach reports this signature every run (the state since 2026-12-20).

Default if no answer arrives: unimplemented, reported again in the next round — there is no question carrying it now, so
the next round asks the supervisor, not the owner, until a row schedules it.

---

## Problem 2 — `fgos backlog query ready` answers empty while 675 rows wait

**Signature:** none yet. The evidence is the door's own answers, measured this run, plus the three refusals of its twin
view that already have records.
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` (a session cannot be told what to pick up next,
so it reads a 700 KB markdown file or asks a person), and DoD — `:24` (no reproducible selection step exists).

**Diagnosis.** Two halves of one route, and it is the route the secretary's own skill names: `fgos backlog query
ready|order` is her routing read (`.agents/skills/fgos-secretary/SKILL.md:16`).

1. **`order` is refused, and it is owned.** `fgos backlog query order --json` → `reply-too-large: the host verb printed
   743528 bytes, over the 262144 the relay reads`; with `--lens goal` 442,982 bytes. The bound is `4 * STDOUT_LIMIT`
   (`packages/run-supervisor/rust/src/head_request.rs:2381-2394`). The same verb was refused at 666,610 bytes
   (2026-12-23T17:20Z, supervisor), 696,963 bytes (2026-12-24T06:21Z, supervisor) and 719,068 bytes (2026-12-25T05:13Z,
   secretary) — it grows by about 1 KB per open row per day. `owner_lens` emits every open row with all of its reasons
   (`packages/work-item/rust/src/query/value.rs:722-735`) and nothing bounds or pages it. Row `p-plowcjzpob` (area
   session-host, `proposed` since 2026-12-22) owns this and already carries the 720,100-byte sighting, so this run does
   not open another.
2. **`ready` is empty by construction.** `{"ready":[],"items":[]}`, while `fgos backlog query health` answers
   `openRows: 675, rowsWithNoEdge: 549, readyWithOpenNeighbour: 0`. The view filters on the layer-a status `todo`
   (`packages/work-item/rust/src/query/ready.rs:37`), a row created by `fgos backlog add` is layer-a `backlog`
   (`packages/work-item/contracts/work-item-vocabulary.v2.json`, `layerAStatuses`: `backlog` → category `backlog`,
   `todo` → category `todo`), and 670 of the 671 rendered row files read `status: proposed`. Only a `set --status todo`
   moves a row into it, and no door on the routing path does that. Whether the fix is "the view reads the category"
   or "the routing path promotes the row" is a design decision — but today the answer is that the portfolio has no
   selection step at all: 675 open rows, 549 with no edge, one delivered row in the whole store.

**What it costs.** Every session that asks the machine what to do next gets `[]` or a refusal, and falls back to reading
`plans/backlog.md` (670 rows) or to asking a person. A supervisor wake spends its first minutes working around exactly
this (see the 32 `reply-too-large` records naming `supervisor plans` and `session list`).

**Disposition: filed — `p-nalq6tdg6j`, area `work-item`, workType `bug`**, for the `ready` half only, opening with
both readings of the cause
and a Done-when that names one: the view answers the rows a session can pick up next, or names why there are none, on a
store with 675 open rows, and a test covers it. Related: `p-plowcjzpob` (the `order` half), `p-ma642qgxb6` (the
meaning-graph work the ordering rests on).

---

## Read, and not worked (each with the row that owns it)

Every live rank-1 signature this run measured is already owned, which is the finding that shapes the escalation below.

- **`reply-too-large`** 34 unsettled, live today 05:08 — three rows own three halves: `p-plowcjzpob` (`backlog query
  order`), `p-sjjghrvsnu` (`questions`), and the `supervisor plans` + `session list` pair (65,615 / 74,772 bytes at
  12:25 today, both refused, against the 60,000 `ANSWER_MAX_BYTES` at `packages/session-host/rust/src/forwarder.rs:21`).
  Left unsettled: the class
  mixes all three halves, and one `--class` settle would hide two of them.
- **`land-conflict-aborted`** 20 unsettled (last 2026-12-26T03:35Z), 11 of them after `p-ek72npfrkg` was opened
  (2026-12-21, `proposed`). I proved the mechanism: of the 23 `discussion/*` branches, **20 do not contain the commit
  that lands their own `DISCUSSION.md` stub** — the shaper lands the stub on main and keeps committing on a branch
  forked from the tip before it, so its first land is an add/add conflict on the file it just introduced
  (`ds-oeexio66vo`: branch base `0f390640aa` 23:16, stub `891b911f61` 23:43; 714-byte stub vs 57,906-byte branch
  version). Row `p-ek72npfrkg` names only the "branch behind main" symptom and needs a door; the born-behind-stub fact
  is new and belongs to the supervisor, not to a duplicate row. Not settled: the class also carries land conflicts of
  other shapes that no row owns.
- **`plan-check-question-state-null`** 8 unsettled (all after `p-tnzd2tweod` was opened on 2026-12-19; last
  2026-12-26T02:54Z) → settled to that row.
- **`ort-lib-path-unset-in-seat`** 5 unsettled (last 2026-12-26T02:44Z). `single_ort_lib_dir` answers no library when
  the ort cache holds two target triples, which is `p-3p4v2masrz`'s exact subject (2026-12-22) → settled to it. Each
  occurrence costs a whole approved writing run.
- **`generated-file-hidden-by-skip-worktree`** 6 unsettled, 11 refs, live 2026-12-26T04:51Z: only the `--sync` half is
  `p-e3arjew7jh`'s, and the class mixes three shapes → not settled, named here.
- **`untested-cli-version`** 19 unsettled, none after 2026-12-24T05:20Z; its root discussion `ds-2zp4wajcnj` is settled
  and its source row `p-7r4yxkqx3e` is `done` → the mechanism exists, the class is history.
- **`verb-timeout`** 34 unsettled (29 refs): mostly the 60 s `VERB_TIMEOUT`
  (`packages/run-supervisor/rust/src/head_request.rs:44`) against a 3-minute checkpoint, which `p-b2gs5epuy2` owns; the
  rest mix shapes and no row owns them all.
- **`retrospective-door-*`** (64 + 29 + 6) and the old `verify-miss` bulk: no record after 2026-09-11. The retired
  retrospective loop's history, not this quarter's waste.

---

## Signatures settled this run (step 7, before → after)

Only closes written as `filed:<row>`, never a wish:

- `unexplained-id`: 41 records in 17 open rounds → 0, `friction resolve --class unexplained-id --reason filed:p-5yh2vvo5r6`.
- `misread-goal`: 21 records in 13 open rounds → 0, `--reason filed:p-5yh2vvo5r6`.
- `plan-check-question-state-null`: 8 records in 3 open rounds → 0, `--reason filed:p-tnzd2tweod`.
- `ort-lib-path-unset-in-seat`: 5 records in 5 open rounds → 0, `--reason filed:p-3p4v2masrz`.
Executable memory from earlier runs, unchanged: all 15 `read-only-worker × fgos-researching` signatures and
`main-checkout-dirty-overlap` stayed at 0 new records since they were settled.

Left unsettled on purpose, with the reason in the section above: `reply-too-large`, `land-conflict-aborted`,
`generated-file-hidden-by-skip-worktree`, `verb-timeout`, `untested-cli-version`.

---

## What goes to the supervisor — settling as filed is not a fix

One `coordination-help` (`fgos supervisor raise` answered `388c0926af3588e5`), no new row. The pattern, measured this
run: a signature is settled to a row, the count reads zero, and the behaviour keeps firing because the row is
`proposed` and nothing schedules it.

| Row | Opened | Records after the row existed | Last |
|---|---|---|---|
| `p-tnzd2tweod` (plan check cannot read a question state) | 2026-12-19 | 8 of 8 | 2026-12-26T02:54Z |
| `p-ek72npfrkg` (a shaper cannot fast-forward its branch) | 2026-12-21 | 11 of 20 | 2026-12-26T03:35Z |
| `p-3p4v2masrz` (two ort builds break the seat link) | 2026-12-22 | 2 of 5 | 2026-12-26T02:44Z |
| `p-plowcjzpob` (`query order` unreadable) | 2026-12-22 | 3 refusals (12-23, 12-24, 12-25) | 2026-12-26 (this run) |

Four families, 13 days of records after their rows existed, zero of those rows moved off `proposed`. Filing worked in
exactly one case this month — `p-dc7q5ervzp`, 0 records after it was filed — and that is the case whose cause was a
write grant the plan could simply not make.

The ask is not "pick these four up" (the supervisor does not choose): it is to decide whether `filed:<row>` may keep
counting as settled while the row has no lane, or whether the resolve must stay open until the row is scheduled, so the
coach's own ledger stops reading zero on work that is still happening. Until that is decided, this report states its
settles as "settled to a row, still returning" rather than as closes.

**What the supervisor can act on today:** `p-plowcjzpob` and `p-tnzd2tweod` are the two rows whose fix is small and
whose cost is paid on every wake and every confined planner; `p-ek72npfrkg`'s mechanism is now proven in this report
(20 of 23 discussion branches are born behind their own stub commit), which is what a planner needs to size it.

## Judging the coach itself

Three lines, and the third is about this run:

1. The 2026-12-20 run asked its guard question at 13:23Z with a two-hour store TTL, so it defaulted unseen at 15:24Z,
   01:24 in the owner's time, while its own prose said the owner had until 2026-12-22T13:00Z. A question whose written
   deadline and enforced deadline disagree by two days cannot be answered as written; the next ask states one deadline
   and checks it against the store.
2. The 2026-12-25 run left `main-checkout-dirty-overlap` unsettled on purpose to keep the returning refusal visible;
   it now reads 6 unsettled against 32 total, so something else settled it and the intent was lost. Recorded, not
   re-litigated.
3. This run got its own step 6 wrong: it asked the owner a change it is not allowed to ask (a rule file and a code
   path, against `SKILL.md:52-57`), in a question that a two-hour TTL would have defaulted unseen again. The skill's
two bullets disagree about small instruction text and the older one reads as permission; that disagreement is the
   friction filed below, and the withdrawn question is the evidence for it.

## Probes anyone can rerun

```
fgos backlog query ready --json           # {"ready":[],"items":[]} with 675 open rows
fgos backlog query order --json           # reply-too-large, 743528 bytes over 262144
fgos backlog query health --json          # openRows 675, rowsWithNoEdge 549
fgos questions show q-mrbgkg7glw          # defaulted 2026-12-20T15:24Z, acked, never answered
fgos questions show q-b3525gvgvw          # this run's ask, withdrawn the same hour (scope outside the coach's door)
git log -1 --format=%h main -- <disc>/DISCUSSION.md; git merge-base <branch> main   # stub after the branch base
```

One friction recorded while asking: `fgos questions ask --supersedes` refuses an `acked` target with
`question-not-open`, while `fgos questions show` reports the same question as `answerStillAccepted: true` — two doors
disagreeing on whether an acked question is still a live question. A second, mine: `fgos land --paths` answers a ticket
with `state: running` and a head has no way to poll it (`fgos land --status <ticket>` is not a flag the head request
forwards), so a head learns its land landed only by reading `git log origin/main` — ten refused polls before I did.

The coach stops after this report.
