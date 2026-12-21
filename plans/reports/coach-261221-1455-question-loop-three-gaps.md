# Coach run — 2026-12-21 14:55 (+07), fg-server2

Resumed owner question: **`q-k7ooonwdzc`**, answered by the owner at `2026-12-21T03:08:30Z` (option A) — its answer is written back in
[§ Owner answers](#owner-answers), and it is acknowledged after this report lands.

Three problems worked, all in one loop: **the coach cannot read its own evidence, an answer cannot land or be applied, and a
question whose premise cleared stays open.** Nothing edited in place; one raise, one batched owner question, five friction
records settled, two friction records written, one live-proof follow-up named.

## What this run read

- Goal compass and views — `.agents/skills/fgos-coach/references/goal-compass.md`, `views.md`, `curation.md` (read at run time;
  the generated copies under `.agents/skills/` and `core/skills/` agree).
- Goal sources — `core/instructions/product-priority-order.md:21` (Ship Faster, "không đoán mò"), `:22` (Release con người),
  `core/instructions/definition-of-done.md:39` (a settled fact goes into the exact area spec),
  `core/instructions/mission-boundary.md`.
- Friction — `fgos friction rank --limit 60`, `fgos friction classes --json` (221 declared classes), `fgos friction list --json`
  (1231+ records, every case of a chosen signature read), `fgos friction show`.
- Owner questions — `fgos questions --json` (3 open), `fgos questions show q-k7ooonwdzc`, `q-ir47lcapbs`, `q-5qtqmglrzb`,
  `q-txuwxpfwpp`; `fgos questions --answered --json` for precedent.
- Doors — `packages/session-host/contracts/head-permissions.v1.json`, `packages/run-supervisor/contracts/head-request.v1.json`,
  `packages/questions/contracts/questions-input.v1.json`, `apps/fgos`/`packages/session-host/rust` reading code, the coach,
  supervisor and secretary skills, `packages/supervision/rust/observe-kinds.json`.
- Prior coach reports — `coach-261221-1327-question-origin-and-fast-lane-withdrawals.md`,
  `coach-261221-0928-mail-latency-question-default-hook-frames.md` (so this run does not work the same problem twice).

## Every view answered nothing at all

The nine views are one command: `fgos metrics query --def core/coach/observe/definitions --json`
(`views.md:4`). Inside the coach's own head that call never ran. The head request window answered
`{"ok":false,"code":"asked","detail":"q-w4nirt2yud"}` — a permission-table miss, filed as an owner question — so **U1-U12 are
all `unmeasured`, and their missing producer is the table row, not a metric**. This run ranked by `fgos friction rank` and
`fgos friction list` alone, which is what a view-less run can honestly do, and Problem 1 is that gap.

## How the three were picked

Rank = (goal the problem hurts, its place in `product-priority-order.md:21-24`), then count.

| Choice | Signature(s) | Goal rank | Count | Owed to someone else? |
|---|---|---|---|---|
| Problem 1 | `read-verb-filed-as-owner-question` | 1 and 2 | 3 records, 4 fresh instances today = 7 | no |
| Problem 2 | `question-origin-cannot-receive-writeback` | 2 and 3 | 3 records, third consecutive coach run blocked | previous raise of 2026-12-21 06:33Z, no row yet |
| Problem 3 | (no signature — first record) `q-ir47lcapbs` moot | 2 | 1 of 3 open questions, oldest 4.2 h | no |
| — | `wrong-language` (19), `misread-goal` (6) | 2 | 25 | row `p-5yh2vvo5r6` covers `unexplained-id` only; read, not worked (last run raised its widen) |
| — | `capacity-held` (7), `land-conflict-aborted` (7) | 1 | 14 | `capacity-held` records carry no detail at all, and `land-conflict-aborted` only step+ms: no diagnosis from evidence, deferred |
| — | `workflow-propose-output-truncated` (0 unsettled), `checkpoint-row-invalid`, `release-window-low-nofile`, `backlog-add-priority-contradiction` | 1/3 | — | settled or filed: step 7 |

---

## Problem 1 — a read the coach is built on files an owner question instead of running

**Signature** `read-verb-filed-as-owner-question`. **Count** 3 records before this run (2026-12-13 lead, 2026-12-21 02:33
coach, 2026-12-21 02:33 supervisor helper) and 4 new instances today, all from this run.
**Goal** Ship Faster — `core/instructions/product-priority-order.md:21` ("giao nhanh hơn, không đoán mò"); the same gap then
costs Release con người, `:22` ("chỉ hỏi người khi thật sự cần").

**Diagnosis.** The coach is designed around nine views (`views.md:10-20`) and one door: `fgos metrics query --def … --json`.
The permission table carries `{ "prefix": "metrics query", "decision": "allow" }` for the supervisor persona
(`packages/session-host/contracts/head-permissions.v1.json:140`) but the `head` persona block (starts at line 13) has no metrics
row at all, and `coach` inherits `head` with a rule list of its own that adds only `friction resolve`, `config explain` and
`land`. A call whose words match no row is handed to the owner (`permissions.rs` `decide`: `ask`), so this run's first four
view attempts became four owner questions — `q-4lbsnhabfl`, `q-g37fy6gc7a`, `q-h5ufvz22v6`, `q-w4nirt2yud` — each carrying a
read that changes nothing. All four were cancelled by this run with that reason.

The spec already states the rule the table breaks: **"Read rows ask nobody"** — a read a persona lacks is refused locally
`read-not-granted`, and only a *non-read* unmatched argv asks the owner
(`docs/platform/session-host/spec.md:104`). `metrics query` never writes, so the class is a hole in the table, not a decision
someone made. The second half of the same hole: `packages/run-supervisor/contracts/head-request.v1.json` lists a
`metrics record` socket verb (line 274) and no `metrics query` verb, so a table row alone cannot carry the call either — the
read has to be relayed the way `questions list` is (run in the main checkout, answer printed).

**Precedent that this is the right fix shape**, and that the same class was retired once already by it: the 2026-12-13 record is
a lead whose `fgos backlog show` filed questions one after another; `backlog show` now has
`{ "prefix": "backlog show", "decision": "allow", "read": true }`
(`head-permissions.v1.json:49`) and that instance stopped happening. The still-open row `p-uo7fhtt4lg` (a planner head lacking
`metrics record`, though its skill requires it) is the same family and is evidence the family is not yet closed.

**Proposal 1 — raised, not asked (code).** `coordination-help` event `07999c49df7624f9`: add
`{ "prefix": "metrics query", "decision": "allow", "read": true }` to the `head` persona block and a `metrics query` socket verb
in `head-request.v1.json` relayed like `questions list` (read-only, main checkout). Because it touches the permission table and a
contract, it is the supervisor's to route to the secretary's backlog, not a text the coach may propose.

## Problem 2 — an answer that can neither reach its origin nor be applied by the asker

**Signature** `question-origin-cannot-receive-writeback`. **Count** 3 records (2026-12-20 23:03, 2026-12-21 13:27, and this
run); this is the third consecutive coach run whose start ritual it blocks.
**Goal** Release con người — `product-priority-order.md:22`; and DoD — `core/instructions/definition-of-done.md:39`, a settled
fact goes into the exact area spec, which cannot happen if the answer lands nowhere.

**Diagnosis.** `q-k7ooonwdzc` asked "apply Proposal 1's two glob fixes?" and threatened a default. The owner answered **A** at
`2026-12-21T03:08:30Z` through the secretary, and its own default ("leaves Proposal 1 unapplied for the next coach run") had
already fired. Three separate walls stopped this run from carrying the answer anywhere, in order:

1. The question's `ref` is `discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q1`, and that file has no `#Q1` anchor — the
   origin does not exist, so "write the answer back to its origin" has no target.
2. The discussion file is read-only inside the coach's cage (`test -w` says no, while `plans/reports/` in the same run is
   writable). Even a correct anchor could not be written from here.
3. `parts.scope.allows` edits `domains/coding/skills/fgos-coding-planning/SKILL.md:162` and
   `core/instructions/head-first-step-planner.md:19` and runs `npm run build:skills`; the coach persona's `writes` is exactly
   `["plans/reports"]`. **The coach asked a question whose answer it can never execute**, and the ask door accepted that scope —
   nothing checks `parts.scope` against the asker's grant.

So a correct owner answer is now prose in a report while the store shows `answered`. That is the same failure as the two records
before it, one day later, with a new cause added (the scope). The prior raise (2026-12-21 06:33Z) asked for an ask-time anchor
check; no row exists for it yet.

**The code says why wall 1 cannot be avoided.** `packages/questions/rust/src/refcheck.rs:58-59` validates a discussion ref's
`#Q<n>` for shape only and then **discards the anchor** (`Ok(Target::Discussion { topic: name })`), and `:149` checks only that
the topic directory exists — no anchor line is ever looked up. So the ask door accepted `#Q1` for a file that has no `#Q1`, and
would accept any number. There is also no ref kind a coach can honestly own: `case:<runId>` needs `.fgos/workflow-runs/<runId>`
(`:158`), which a coach never creates — this run proved it, `case:coach-261221-1455` was refused `ref-invalid: not found in the
checkout`. The question this run asked for Problem 2 and 3 therefore had to anchor at
`discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q5`, a number with no line behind it either (see
`q-3qc67rv74i`): the only door available to a coach is the one door that cannot be verified.

**Proposal 2 — owner question, text (batched, drafts in [§ Draft texts](#draft-texts)).** Two lines in
`core/skills/fgos-coach/SKILL.md`: a coach question is anchored to a ref its own grant can reach and its answer is written into
this report file, and a coach never writes a `parts.scope` outside `plans/reports` — such a change is raised instead. This is
text the coach may propose and cannot apply itself (its `writes` is `plans/reports`), so it goes to the owner as a new version,
never an in-place edit.

## Problem 3 — a question whose premise cleared is never withdrawn, so the owner is asked something already moot

**Signature** new; first record written this run (`case:coach-261221-1455`).
**Goal** Release con người — `product-priority-order.md:22` ("chỉ hỏi người khi thật sự cần", and a question must not hold up
work that can go on).

**Diagnosis.** Three questions are open, the oldest 4.2 h. `q-ir47lcapbs` (asked `2026-12-21T03:21:19Z` by the supervisor, ref
`discussion:ds-czb3fvckeo-host-aware-claims#Q90`) says "fg-server2 disk is below its floor: run the build-cache reap and the
discussion rebase?" and `blocks` says "every other land on fg-server2 is held by the same disk floor". Its own default promises
the supervisor "re-measures disk on each wake". At this run: `df -h /` answers **118 GiB available (73% used)** and the last
`capacity-held` friction is `2026-12-21T03:19:37Z` — 102 seconds *before* the question was asked. The premise has been false since
it was written, and nothing withdraws it.

The mechanism is written down and is the reason: supervisor step 2 (`core/skills/fgos-supervisor/SKILL.md:49-54`) cancels a
question only when its `ref` is a `plan:` whose status is `done`, and says outright "Nothing else is cancelled by this step: a
question whose plan is not `done`, or whose `ref` is not a plan, stays open" (`:52-53`). A question whose premise is a machine
condition is therefore nobody's to close, even when the same wake measures the condition as cleared. The precedent for the
extension already exists in that same step; it just needs its condition widened from "plan done" to "the premise this wake
measured".

**Proposal 3 — owner question, text (in the same batched question as Proposal 2).** One sentence added to supervisor step 2: a
question whose premise is a machine condition the wake measures (a disk floor, a capacity, a gate) is cancelled once that
measurement shows it no longer holds, with the measurement in the reason.

---

## Read, and not worked (with the reason)

- **`wrong-language` (19 unsettled, last seen 2026-12-21 06:40Z) and `misread-goal` (6 unsettled)** — goal 2, 25 records. Row
  `p-5yh2vvo5r6` owns `unexplained-id` only (its Why and Done-when name the ID ask-backs), not these two. The previous run
  raised a widen of that row at 06:33Z and no row carries it yet; re-raising is the same problem worked twice, so this run only
  records the count. `misread-goal` is the coach's own error class and stays visible on purpose.
- **`capacity-held` (27 records, 7 unsettled, last `2026-12-21T03:19:37Z`)** — goal 1, but every record carries only
  "land refused at step prepare with capacity-held after N ms": no path, no free space, no floor. There is nothing to diagnose
  from evidence, and this run may not reproduce a land. `deferred`; the record shape is the defect worth a row, once someone
  owns `capacity-held`'s own door (rows `p-koquzbgoiq`, `p-orrtgr5733` are narrower).
- **`land-conflict-aborted` (7 records, 7 unsettled, last `2026-12-21T03:28:34Z`)** — goal 1, but the records are step+ms only
  ("fast-forward … after 6281 ms"). `deferred` for the same reason; row `p-qvudub6mti` covers only the file-mode half of the
  conflict check.
- **`workflow-propose-test-scan-too-wide` (4) and `confined-regenerate-drops-outside-tools-section` (2)** — settled in step 7
  against their rows, not worked.
- **`workflow-propose-output-truncated`** — 12 records, 0 unsettled, last seen 2026-12-19: already filed (`p-xwdn7jbma3`,
  `p-a3pwwllx27`), no new instance in two days. Not worked.
- **`q-5qtqmglrzb` (07:10Z) and `q-txuwxpfwpp` (07:10Z)** — the two other open questions are 45 minutes old and their premises
  are real (a stale render file; whether the keeper may delete merged branches). Neither is the coach's to answer.
- **`friction resolve` on the `p-eo4ez32zuz` family** — the fast-lane withdrawal row filed today covers the previous run's
  Problem 1 from the admission side; its own evidence is 20 plans, so this run adds nothing.

## A contract the prose named and the running release did not carry (found, already fixed, one live-proof follow-up)

`metrics-kind-undeclared` (4 records, 2 personas, last `2026-12-21T06:29:02Z`): the supervisor skill step 4 and
`core/watcher/README.md:84` tell every wake to record `fgos.coordination.wake-judged`, and `fgos metrics record` answered
**"unknown kind"**, so every supervisor wake verdict was lost. The kind *is* declared in source —
`packages/supervision/rust/observe-kinds.json:104`, landed `c7297d785e` (2026-12-20 02:40 +07), with a passing proof at
`apps/fgos/tests/supervision_verbs.rs:3194` — but the release that was activated when the records were written did not carry it.
The activation at `2026-12-21T07:39:50Z` (`.fgos/installation/activation.json`, `activatedAt`) does: this run found
`wake-judged` in the activated binary at `…/releases/sha256:3271769e…/bin/fgos` and in its `share/fgos/core/watcher/README.md`.

So the loss window was about 36 hours (source landed 12-20 02:40 +07, release activated 12-21 14:39 +07), and nothing reported
it while it lasted: the only trace is a friction record the supervisor wrote by hand. No proposal — the defect is not in code, it
is that a skill may depend on a contract the running release does not serve, for as long as a release is not cut.

**Live-proof follow-up (named, never dropped):** on the next real supervisor wake after this activation, one
`fgos.coordination.wake-judged` record per handled event appears in the store instead of "unknown kind". Owner: the supervisor.
This is a `[core][live-proof: supervisor]` item and cannot be proven from here.

## Settled this run (step 7, before → after)

| Signature | Row | Unsettled before | After | Records closed |
|---|---|---|---|---|
| `unexplained-id` | `p-5yh2vvo5r6` | 5 | 0 | 4 |
| `workflow-propose-test-scan-too-wide` | `p-l7tqnmzss3` | 4 | 0 | 2 |
| `confined-regenerate-drops-outside-tools-section` | `p-aho4qjp3fl` | 2 | 0 | 2 |

Each ran `fgos friction resolve --class <signature> --reason filed:<row> --by coach`.

## Draft texts

All three are new versions of instruction text, proposed as one batched question; nothing was edited in place, and the
generated copies under `.agents/skills/` need `npm run build:skills`, which is outside the coach's grant.

**Draft A — `core/skills/fgos-coach/SKILL.md`, step 6, a bullet after line 45:**

```
   - Anchor and scope. A coach question's `ref` is `case:coach-<yymmdd>-<hhmm>`, the same `case:` this run's friction records
     use: the coach owns no plan and no discussion it may write, so a discussion or plan anchor has no writable origin. The
     owner's answer is written into the run's report under `## Owner answers` (a path inside the coach's `writes`), and the
     `questions ack` reason names that section. `parts.scope` names only paths under `plans/reports`; a change that needs any
     other path is raised as `coordination-help`, never asked.
```

**Draft B — `core/skills/fgos-coach/SKILL.md:53`, one word:** the class `coach-misread-goal` is not in the store's declared
classes (`fgos friction classes` answers 221 and `misread-goal` is one of them); step 8 names `misread-goal` instead, so the
record this skill orders can be written.

**Draft C — `core/skills/fgos-supervisor/SKILL.md`, step 2, replacing the sentence at lines 52-53:**

```
   A question whose premise is a machine condition this wake measures — a disk floor, a capacity, a gate — is cancelled the
   same way once the measurement shows it no longer holds, with the measurement in the reason (`fgos questions cancel <id>
   --reason "disk floor cleared: <free> free at <time>"`). A question whose `ref` is not a plan, whose plan is not `done`, or
   whose premise this wake did not measure stays open, and so does a question whose `stage` is `close` ...
```

## Proposals, in one list

1. **Raised** — `coordination-help` `07999c49df7624f9` (Problem 1, code): a `head` row
   `{ "prefix": "metrics query", "decision": "allow", "read": true }` plus a `metrics query` socket verb relayed like
   `questions list`. Goal: Ship Faster — `core/instructions/product-priority-order.md:21`.
2. **Asked** — one batched owner question **`q-3qc67rv74i`**, Drafts A, B and C as a single new version set, default
   `2026-12-22T08:00:00Z` (nothing applied; the next run re-raises). Goal: Release con người —
   `product-priority-order.md:22`; DoD — `definition-of-done.md:39`.

## Unresolved questions

- `q-ir47lcapbs` — moot on the evidence (`118 GiB` free, `capacity-held` last 102 s *before* it was asked) and still open. Draft C
  is what would close it; until then it is a question the owner will read and wonder about.
- `q-k7ooonwdzc` — answered A; applied by nobody and unappliable by its asker (Problem 2, wall 3).
- `p-5yh2vvo5r6` — the widen raised last night and again today has not reached the row's prose; `wrong-language` and
  `misread-goal` stay unowned by any row.
- `q-5qtqmglrzb`, `q-txuwxpfwpp` — open 45 minutes; not the coach's.

## Owner answers

**`q-k7ooonwdzc` — answered by the owner 2026-12-21T03:08:30Z via the secretary: option A, "Apply Proposal 1 glob fix".**

Written back here because its stated origin, `discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q1`, has no such anchor and
the discussion file is read-only in this cage (Problem 2). The answer's scope — `domains/coding/skills/fgos-coding-planning/SKILL.md:162`
and `core/instructions/head-first-step-planner.md:19` to `"plans/<dir>/**"`, then `npm run build:skills` — lies outside the coach's
`writes` (`plans/reports`), so **this run did not apply it and cannot**. Applying it needs one of: the owner's own hand, a
`coordination-help` to the secretary, or a small coding item citing this section. The diff itself is already written out in
`plans/reports/coach-261219-1810-learning-loop-land-paths-unexplained-id.md` § Proposal 1.

Answer recorded; `fgos questions ack q-k7ooonwdzc` follows this report's land, with this section as its reason.

## What the coach itself got wrong

None of this run's proposals was rejected. Two records were written about the run's own obstacles
(`read-verb-filed-as-owner-question`, `question-origin-cannot-receive-writeback`, subject `case:coach-261221-1455`), and no
`coach-query-gap` was recorded: the views did not answer imprecisely, they did not run at all, and that is Problem 1.
