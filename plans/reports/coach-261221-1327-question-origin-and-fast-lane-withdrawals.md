# Coach run — 2026-12-21 13:27 (+07), fg-server2

Two problems worked, both unowned before this run; eight friction records settled against rows that already exist;
nothing edited in place: no rule text, no memory, no backlog row, no goal, no plan.

- **Problem 1 (goal 1, Ship Faster)** — 9 of the 22 `lane: fast` plans ever written are `withdrawn` (41%), and in 3 of
  those 9 a *later* full plan delivered the same row within 13, 28 and 38 minutes. The fast lane already refuses a row
  a non-withdrawn plan cites (`row-already-planned`); nothing refuses the opposite direction, and the losing side is
  paid in a render, an admission and (once today) a started lead.
- **Problem 2 (goals 2 and 3)** — every question the coach lane has ever asked refs a discussion anchor that cannot
  exist in the discussion it names, and the door accepts that ref because it validates the ref's *shape* only. So no
  answer the coach receives has a landing place: today's two answers live in commit messages, and the spec that
  documents the value one of them changed still states the old one.

## What this run read

- **Goal compass** — `core/skills/fgos-coach/references/goal-compass.md`. Sources cited below:
  `core/instructions/product-priority-order.md:21` (Ship Faster), `:22` (Release con người), `:24` (DoD),
  `core/instructions/definition-of-done.md:38` (a settled fact goes into the exact area spec).
- **Views** — all nine coach definitions (`fgos metrics query --def core/coach/observe/definitions --json`): 1275 rows
  together, none `insufficient`. Reused: `m2-owner-wait` (334 answered questions, median 80.1 min, 42.8% over 120 min,
  18.6% over 480 min), `m2-worker-time`, `plan-lead-time`, `plan-no-progress`.
- **Friction** — `fgos friction rank --limit 60`, `fgos friction list --json` (1231 unsettled records) and every case of
  the signatures worked below, read in full.
- **Questions** — `fgos questions` (3 open), `fgos questions --answered --json` (35), and the option the owner chose
  for each of the 334 answered questions via `fgos questions show` (see the precedent measure below).
- **Portfolio** — `git log`, `plans/*/plan.md` frontmatter for the 22 `lane: fast` plans, `fgos backlog show` for each
  row they cite, `git worktree list` (42 linked worktrees).

## How the two were picked

| Rank | Signature | Goal it hurts | Count | Owned before this run? |
|---|---|---|---|---|
| 1 | *no signature*: fast-lane plans withdrawn, 3 of them after another plan delivered the row | Ship Faster → 1 | 9 plans / 22 | **no** — problem 1 |
| 2 | `question-origin-cannot-receive-writeback` + the stale spec line it leaves | Release con người → 2, DoD → 3 | 1 record, 2nd and 3rd instance today | **no** — problem 2 |
| — | `checkpoint-row-invalid` (4), `release-window-low-nofile` (2), `backlog-add-priority-contradiction` (2) | 1 and 3 | 8 | **yes** → settled in step 7, not worked |
| — | `wrong-language` (18 since 12-19), `unexplained-id`, `misread-goal` | 2 | 31 | row `p-5yh2vvo5r6` owns it; last run's widen raise has not reached the row's prose | 

## Problem 1 — a fast-lane plan and a full plan plan the same row, and the delivered work goes to whichever lands second

**Nine `lane: fast` plans are `withdrawn` of 22 ever written (13 `done`, 9 `withdrawn`).** Read from each plan's own
frontmatter and the row it cites:

| Fast plan | Created | What happened | Row |
|---|---|---|---|
| `261215-1953-fast-p-5lz7q2w5ub` | 12-15 19:53 | full plan `261215-2006-plan-close-brings-source-row` created 13 min later, landed it | `p-5lz7q2w5ub` done |
| `261216-1435-fast-p-ruv3qjcgpj` | 12-16 14:35 | full plan `261216-1503-rows-duplicate-threshold-mea…` created 28 min later, landed it | `p-ruv3qjcgpj` done |
| `261221-0842-fast-p-y73mdm6bb5` | 12-21 08:42 | full plan `261221-0920-watcher-tune-dir-outside-cage` created 38 min later; its work landed `22447e870c` at 09:21; a lead had already started (`lead: head:lead-forgent-261221-0842-fast-p-9f2a9`) | `p-y73mdm6bb5` done |
| `261220-1407-fast-p-uixkfzbquh` | 12-20 14:07 | row closed `wontfix` — *duplicate of the row reopened with area documentation* | `p-uixkfzbquh` wontfix |
| `261220-1352-fast-p-3y4wu5fmbw`, `261220-1408-fast-p-stne6udwdg`, `261220-1505-fast-p-e3tmgbbeuw`, `261216-1300-fast-p-wh7nw2jfbr` | 12-16…12-20 | the fix did not fit the fast lane's budget; row went back to `backlog` | all four `backlog` |
| `261221-1052-fast-p-wmuvcynyyx` | 12-21 10:52 | a *live-proof* criterion (`[core][live-proof: supervisor]`) was turned into a plan; D-ADR0086 says that is named debt with an owner, not a plan | `p-wmuvcynyyx` backlog |

**Diagnosis.** The fast lane does check this collision in one direction — `packages/supervision/rust/src/fast_lane.rs:82-97`
refuses `row-already-planned` when *any* plan that is not `withdrawn` already cites the row in `source`. Nothing on the
other side does: a full plan may be written and landed for a row a live fast plan already cites, and in all three races
above the second plan was the one that delivered. The withdrawal is designed (the plan's own non-goal says *withdraw the
plan, keep the worktree, raise `fast-lane-escalated`*), and it did keep the work: 8 of the 9 withdrawn fast plans left
no worktree, i.e. nothing was lost — the cost is the attempt itself, a rendered plan, an admitted slot and, once, a lead.
The four "wrong lane" rows are the price of deciding lane fitness from the row's text alone (`fast_lane::check_area`),
and I read them as an accepted cost, not a defect.

**Cost and goal.** Goal: Ship Faster — `core/instructions/product-priority-order.md:21` ("giao nhanh hơn, không đoán
mò, giảm friction/better-dev-ux, ít chờ đợi"), whose compass row counts "frictions that cost a wait or a retry". The
retry landed on the machine that had a lead free.

## Problem 2 — a question whose origin cannot receive its answer, so the answered fact never reaches the spec

**The coach lane has asked exactly three questions, and all three ref an anchor that cannot exist.**

| Question | Ref | Anchor in the discussion |
|---|---|---|
| `q-k7ooonwdzc` (asked 2026-12-19T11:13Z, deadline 2026-12-21T08:00Z) | `discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q1` | none |
| `q-mrbgkg7glw` (defaulted 12-20) | `…#Q2` | none |
| `q-yizygvtirm` (answered 2026-12-21T06:08:06Z, acked 06:12:25Z) | `…#Q3` | none |

`plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md` has `## 1.` … `## 7.` plus explicit
fragments `{#design}`, `{#tasks}`, `{#task-…}`; `Q1` appears only as prose inside `## 5. Q&A log` (lines 55, 77), so
there is no `#Q1`, `#Q2` or `#Q3` to land an answer on. The door admits only that form —
`packages/questions/contracts/questions-input.v1.json:12` allows `^discussion:[A-Za-z0-9._-]+#Q[0-9]+` — and it validated
the ref's shape, not its existence, so all three were accepted. The obstacle is already recorded once
(`question-origin-cannot-receive-writeback`, 2026-12-20T16:11Z, for `q-mrbgkg7glw`); today is its second and third
instance, and it is not the asker being careless three times: there is no ref the coach could have written that would
resolve, because the coach's confinement mounts the project root read-only and only `plans/reports` is writable there.

**What it costs, in three facts from today.**

1. **An answer with no landing place.** `q-yizygvtirm`'s answer (A: raise the default to 480 minutes) landed as
   `aeae81e691` at 06:06Z; its origin is unusable, so the write-back the ritual asks for does not exist. What I did
   instead: acked it (`06:12:25Z`) and brought the fact here.
2. **A spec that now states the opposite of the code.** `core/config-standard/watcher.yaml:47` is
   `questionDefaultAfterMinutes: 480`; `docs/platform/supervision/spec.md:81` still says "(standard 120; 0 turns the
   step off)". One line, one day old, and the DoD line that owns it is `core/instructions/definition-of-done.md:38`.
3. **A commit that claims an owner answer the store does not hold.** `cc9dc9ca3e` (06:02:05Z) carries
   `docs(coding): planner skill lands plan dirs with plans/<dir>/** (q-k7ooonwdzc, owner answer A)`; the store holds
   `q-k7ooonwdzc` `open`, and its own stated default — which the watcher applies at 08:00Z, 95 minutes after this run
   started — is *leave Proposal 1 unapplied*, the opposite of what main now carries. Census over the last 3000 commit
   messages: 56 distinct question ids are cited, and the store knows 55 of them (40 `acked`, 2 `answered` and not yet
   acked, 9 `cancelled`, 3 `defaulted`); exactly one, this one, is `open`.

I cannot repair fact 3 by asking again: the same dead-ref problem would repeat, the coach may not record an owner's
answer (the door refuses an answer whose caller has an agent CLI in its ancestry), and 95.0% of the owner's answers pick
the recommended option (320 answers with a recommendation, 304 of them exactly it), so a further question spends a
round trip to confirm what the commit and `main` already say.

## Read, and not worked (with the reason)

- `checkpoint-row-invalid` (4), `release-window-low-nofile` (2), `backlog-add-priority-contradiction` (2) — rows exist
  and are open (`p-xq3shspjlt`, `p-4p463ojp5j`, `p-vuzxepsncl`); settled, not worked.
- `wrong-language` (18 records since 2026-12-19, the top recent signature), `unexplained-id`, `misread-goal` — one
  producer, the owner-reaction hook, and row `p-5yh2vvo5r6` owns the mechanism. Last run raised a widen of that row at
  2026-12-20T23:15Z; the row's prose still names only the `unexplained-id` case and none of (a) skip frames the owner
  did not write, (b) record the matched phrase and offset, (c) NFC matching. I did not raise it a second time — that is
  the same problem worked twice — but the raise is the one thing that has not moved in 14 hours.
- `capacity-held` (27) — the disk floor; owner question `q-ir47lcapbs` is open and its premise is now stale: the
  filesystem holds 129 GiB free (`df -h /home/vantt`), far above `supervisor.diskFreeFloorGb` (default 2,
  `core/config-standard/supervisor.yaml:15`).
- `keeper-mail-sender-share-full` — settled by last run against `p-5lzbe67n7y`; still open there, no new work.
- `merge-consent-missing` (7) — the trunk boundary asking the owner once for a high-risk diff, by design.
- `retrospective-door-docDeferral` (64), `land-gate-failed` (31), `main-checkout-dirty-overlap` (14),
  `land-checkpoint-unreadable` (11) — rows own them.

## Precedent, measured (step 2's third input)

Of 322 answered questions, 320 carried a recommended option and **304 picked exactly it (95.0%)**. The rule this
supports already exists — `core/instructions/product-priority-order.md:22`: *"Khi phân tích của chính agent đã chọn rõ
một phương án, hãy quyết và báo cáo, không hỏi lại"* — so I propose no new text for it. It is the reason this run asks
the owner nothing and raises instead.

## What answered `unmeasured`

None of the nine coach definitions did. Two gaps that made these numbers expensive, both already on record as
`coach-query-gap` (2 records, last 2026-12-21T02:33Z), extended here rather than recorded twice:
`fgos questions --answered --json` returns the 35 questions in state `answered` (not acked), not the 334 answered
questions the precedent needs; and the metrics store has no per-question option attribute (`--by
fgos.question.option` is refused as undeclared), so the 95.0% above costs 334 `fgos questions show` calls.

## Settled this run (step 7, before → after)

- `checkpoint-row-invalid`: **settled** — `fgos friction resolve --class checkpoint-row-invalid --reason
  filed:p-xq3shspjlt --by coach`; 4 unsettled before, 0 after.
- `release-window-low-nofile`: **settled** — `… --reason filed:p-4p463ojp5j …`; 2 before, 0 after.
- `backlog-add-priority-contradiction`: **settled** — `… --reason filed:p-vuzxepsncl …`; 2 before, 0 after.

## Proposals, in one list

1. **Raised** — `coordination-help`, problem 1: make the row collision visible in both directions. The predicate
   already exists (`packages/supervision/rust/src/fast_lane.rs:82-97`, `row-already-planned`); the plan-land door does
   not consult it, so a full plan may land for a row a live fast plan cites, and 3 of 3 races ended with the fast plan
   withdrawn after a lead started. Evidence: 9 of 22 fast plans withdrawn, the table above. Goal: Ship Faster —
   `core/instructions/product-priority-order.md:21`.
2. **Raised** — `coordination-help`, problem 2, three steps that belong to one owner: (a) the owner records the answer
   for `q-k7ooonwdzc` through the secretary route before its 08:00Z default writes the opposite of `main`;
   (b) `fgos questions ask` verifies that a `#Q<n>` anchor exists in the discussion it names and refuses
   `question-unclear` otherwise — all three coach refs would have been refused, which is the point; (c)
   `docs/platform/supervision/spec.md:81` states 480. Goal: Release con người —
   `core/instructions/product-priority-order.md:22`; DoD — `:24` and `core/instructions/definition-of-done.md:38`.

No owner question is asked this run. No rule text, memory, backlog row or goal was written.

## Unresolved questions

- `q-k7ooonwdzc` — its change is on main and its own default contradicts it; only the owner can settle which stands.
  Named here for the third run in a row, now with a contradiction rather than an omission as the reason.
- `p-5yh2vvo5r6` — the widen raised last night has not reached the row's prose; the hook keeps firing (18 records in
  48 h, the newest at 04:58Z today).
- The coach lane still has no writable origin for a question it asks; until that exists, every coach answer is a commit
  message.

The coach stops after this report.
