# Coach run — 2026-12-21 18:35 (+07), fg-server2

Resumed owner question: **`q-3qc67rv74i`**, answered by the owner at `2026-12-21T11:28:45Z` (option A) seven minutes
before this run started — its answer is written back in [§ Owner answers](#owner-answers) and acknowledged after this
report lands.

Three problems worked, one loop: **a land refuses a file it would overwrite with identical bytes, an approved answer
has no applier and one of its three drafts cannot work as written, and a read the whole loop stands on still files an
owner question.** Nothing edited in place; three raises, no owner question this run, one signature settled, two friction
records written.

## What this run read

- Goal compass and views — `.agents/skills/fgos-coach/references/goal-compass.md`, `views.md`, `curation.md`.
- Goal sources — `core/instructions/product-priority-order.md:21` (Ship Faster), `:22` (Release con người), `:24` (DoD),
  `core/instructions/definition-of-done.md:38` (a settled fact goes into the exact area spec).
- Friction — `fgos friction rank --limit 40`, `fgos friction classes --json` (every class with 5+ unsettled),
  `fgos friction list --json`, `fgos friction show session:<id>` for every case of the three chosen signatures, and the
  private detail store `.fgos/observe/private/<session>.jsonl` (read, never quoted).
- Owner questions — `fgos questions --json` (4 open), `fgos questions show q-3qc67rv74i` (`answered`, option A),
  `q-ir47lcapbs`, `q-a7igjvxse2`, `q-qebwgzmlxv`, `--answered --json` (36 answered) for precedent.
- Doors and code — `packages/land/rust/src/land.rs` (`refuse_early`, `scan_main_checkout_overlap`),
  `packages/git/rust/src/land.rs:443-530`, `apps/fgos/src/wiring/land/refusal.rs`,
  `apps/fgos/src/wiring/owner_reaction_hook.rs`, `packages/questions/rust/src/refcheck.rs`,
  `packages/observe/contracts/owner-signals.v1.json`, `packages/session-host/contracts/head-permissions.v1.json`,
  `core/skills/fgos-coach/SKILL.md`, `core/skills/fgos-supervisor/SKILL.md`.
- Prior coach report — `coach-261221-1455-question-loop-three-gaps.md` (so this run does not work the same problem twice).

## Every view answered nothing, again

`fgos metrics query --def core/coach/observe/definitions --json` (`views.md:4`) is the one door all nine views go
through. Inside the coach's head it answered `{"ok":false,"code":"asked","detail":"q-g53khxg4gi"}` — no data, a new
owner question — so **U1-U12 are `unmeasured` for the third run running, and the curation step (U13-U14) could not run
at all**. This run cancelled `q-g53khxg4gi` (a read is not a decision) and ranked from `fgos friction rank`, `list` and
`classes` alone. That limit is Problem 3.

## How the three were picked

Rank = (goal the problem hurts, its place in `product-priority-order.md:21-24`), then count. `coach.maxSignatures` = 3.

| Choice | Signature | Goal rank | Count | Owed to someone else? |
|---|---|---|---|---|
| Problem 1 | `main-checkout-dirty-overlap` | 1, then 2 | 16 records, 3 of them in the last 30 h, live at `11:18Z` | row `p-kz4ijtwdda` covers the late-refusal half only |
| Problem 2 | `question-origin-cannot-receive-writeback` | 2 and 3 | 3 records; 4th consecutive coach run; the answer arrived 7 min before this run | no row |
| Problem 3 | `read-verb-filed-as-owner-question` | 1 and 2 | 3 records plus 2 fresh instances today (`q-qebwgzmlxv`, `q-g53khxg4gi`) | raised `07999c49df7624f9` at 06:33Z, still no row |
| — | `wrong-language` (22) | 2 | 21 of 22 are artifacts | row `p-5yh2vvo5r6`; settled in step 7, not worked |
| — | `land-gate-failed` (31), `land-conflict-aborted` (9), `capacity-held` (7) | 1 | 47 | records carry step+code+ms and no path; cannot be diagnosed from evidence, deferred |
| — | `land-checkpoint-unreadable` (11) | 1 | 11 | already fixed by text: `domains/coding/skills/fgos-coding-planning/SKILL.md:161` now forbids a bare directory; no record since 12-16 |

---

## Problem 1 — a land refuses a file it would overwrite with identical bytes

**Signature** `main-checkout-dirty-overlap`. **Count** 16 records (2026-12-13 → 2026-12-21T11:18Z), 14 of them at
`step prepare`, which is the early check the row `p-kz4ijtwdda` asked for — so the "fails late" half of that row is
already delivered and this is a different defect.
**Goal** Ship Faster — `product-priority-order.md:21` ("ít chờ đợi"); it then costs Release con người, `:22`, because the
repair is handed to the owner.

**Diagnosis.** The machine's main checkout is **50 commits behind `origin/main`** (`git rev-list --count main..origin/main`
= 50, up from 45 three hours ago) and holds four dirty tracked files. One of them,
`plans/discussions/ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup/DISCUSSION.md`, is dirty against the local `HEAD`
and **byte-identical to `origin/main`** (`git diff origin/main -- <path>` prints nothing; its `status: settled` line is
what origin already carries, written here at `07:59Z`). The door refuses it anyway: names overlap is the whole test.
`refuse_early` (`packages/land/rust/src/land.rs:1193-1211`) asks `main_checkout_overlap`, and
`scan_main_checkout_overlap` (`packages/git/rust/src/land.rs:468-516`) returns the first status entry whose **path**
overlaps, reading `git status` and never a byte of content.

So a path whose working-tree content is exactly what the land is about to write — no loss possible — is refused, and
every land on this machine since `10:18Z` has stopped behind it: the supervisor's `--catch-up` at `10:18Z`, a run's sync
at `11:18Z`, and it is why the owner was asked `q-a7igjvxse2` at `10:20Z` to hand-restore a file by copying bytes that
origin already has.

**Proposal 1 — raised, not asked (code).** `coordination-help`: before refusing on an overlapping path, compare that
path's working bytes with the blob the incoming ref carries (`git cat-file -e <ref>:<path>` and a content compare, which
the gate already has the object reader for), and when they are equal treat the path as clean. The switch needs the same
half: `read-tree -m -u` will still refuse the path unless it is reset to `HEAD` first, and resetting it to `HEAD` loses
nothing when its bytes equal the incoming blob — so restore that one path under the main-checkout lock and continue. One
owning test proves the false positive stops refusing and a path that *would* lose bytes still refuses. This is the same
function `p-afcct2wcum` (leftover staged content) and `p-kz4ijtwdda` (fail early) already extend — not a second checker
(L10).

**Live proof, this run's own land.** Landing this report at `11:45Z` was refused by exactly this check: ticket
`c-11081-1797853532121`, `main-checkout-dirty-overlap`, message "dirty path
plans/discussions/ds-5o4n4rmclt-…/DISCUSSION.md is written by the land" — for the file whose working bytes equal
`origin/main`'s. The report therefore sits on disk unlanded, and a chore was raised (`5e8c332af4636cac`) to restore that
one path and catch the trunk up.

## Problem 2 — an approved answer has no applier, and one of its three drafts cannot work as written

**Signature** `question-origin-cannot-receive-writeback`. **Count** 3 records; the 4th consecutive coach run whose step
1 or 5 it blocks.
**Goal** Release con người — `product-priority-order.md:22`; and DoD — `definition-of-done.md:38`, a settled decision
goes into the exact holder, which cannot happen while the answer lives only in a report.

**Diagnosis, in three parts.**

1. **The answer exists and nobody applies it.** `q-3qc67rv74i` (asked `07:59:39Z`, `ref`
   `discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q5`) was answered **A, "Apply all three drafts as written"**
   at `11:28:45Z`, with `parts.scope.allows` naming `core/skills/fgos-coach/SKILL.md`,
   `core/skills/fgos-supervisor/SKILL.md` and `npm run build:skills`. The answer says "the owner or the secretary's
   route"; the coach's `writes` is exactly `["plans/reports"]`, so the asker cannot apply its own approved answer, and
   nothing else was asked to. Thirty minutes later the three drafts are unapplied.
2. **Its origin cannot hold the write-back.** That discussion file contains no `Q5` at all (`grep -c Q5` = 0; its
   sections are `## 5. Q&A log` and the only anchors are `{#design}` and `{#tasks}`), and the ask door never looked:
   `packages/questions/rust/src/refcheck.rs:59` parses `#Q<n>` and discards it, and `:149` checks only that the topic
   directory exists. Row `p-msuve5yyy6` carries that half.
3. **Draft A cannot work as written.** It anchors a coach question to `case:coach-<yymmdd>-<hhmm>`, and
   `refcheck.rs:158` requires `case:<runId>` to exist as `.fgos/workflow-runs/<runId>` — which a coach never creates
   (the previous run proved it: `ref-invalid: not found in the checkout`). The only `case:` form accepted without a
   directory is `case:head-window-*` (`refcheck.rs:125`, `:157`). So the owner approved a rule whose anchor the ask door
   refuses: applying it as written would leave every future coach question unaskable. The correction keeps the approved
   intent and changes only the anchor kind; it is spelled out in [§ Owner answers](#owner-answers) and is disclosed, not
   silent. Following `product-priority-order.md:22` ("khi phân tích của chính agent đã chọn rõ một phương án, hãy quyết
   và báo cáo"), this run neither re-asks the owner nor applies anything itself.

Why the drafts matter beyond the coach: `q-ir47lcapbs` has been open for **8 h** on a premise the machine disproves —
`df -h /` answers **85 GiB free** against a floor of **20** (`core/config-schema` entry documented at
`.fgos/config.yaml:449-450`), and the last `capacity-held` record predates the question. Draft C is exactly the line that
would have closed it.

**Proposal 2 — raised (not asked; the owner already answered).** `coordination-help` asking the secretary's route to
apply the three drafts with Draft A anchored as `case:head-window-coach-<run id>`, then `npm run build:skills`. The
corrected Draft A text is in [§ Owner answers](#owner-answers); Drafts B and C apply unchanged from
`coach-261221-1455-question-loop-three-gaps.md` § Draft texts.

## Problem 3 — a read the whole loop stands on still files an owner question

**Signature** `read-verb-filed-as-owner-question`. **Count** 3 records (2026-12-13 lead, 2026-12-21 02:33 coach,
2026-12-21 02:33 supervisor helper) plus **2 instances today**: this run's `metrics query --def` (raised as
`q-g53khxg4gi`, cancelled by this run with "a read is not a decision") and `q-qebwgzmlxv`, open since `10:20Z`, a shaper
asking *"May shaper run: `fgos metrics query --kind fgos.start.context`"*.
**Goal** Ship Faster — `product-priority-order.md:21` ("không đoán mò": without the views the coach ranks blind); then
Release con người, `:22` ("chỉ hỏi người khi thật sự cần"): each instance spends owner attention on a read.

**Diagnosis.** The `head` persona block (`packages/session-host/contracts/head-permissions.v1.json`, from line 13) has
no `metrics query` row, and the `coach` block adds only `friction resolve`, `config explain` and `land`. An argv that
matches no row is handed to the owner (`permissions.rs` `decide` → `ask`), so a read becomes a question. The spec states
the rule the table breaks — **"Read rows ask nobody"**, `docs/platform/session-host/spec.md:104`: a read a persona lacks
is refused locally `read-not-granted`. The second half is that
`packages/run-supervisor/contracts/head-request.v1.json` lists a `metrics record` socket verb and no `metrics query`
verb, so a table row alone cannot carry the call either; it has to be relayed the way `questions list` is.

**Proposal 3 — raised again, on purpose (code).** `coordination-help` carrying the same ask as event
`07999c49df7624f9` (2026-12-21 06:33Z, which produced no backlog row — `plans/backlog.md` has no `metrics query` row):
`{ "prefix": "metrics query", "decision": "allow", "read": true }` in the `head` block plus a `metrics query` socket
verb relayed like `questions list`. Re-raised because the first raise left no row and the gap has since cost a second
persona an open question; this is follow-through of an unfiled finding, not a new problem worked twice.

---

## Read, and not worked (with the reason)

- **`wrong-language` (22 unsettled, last `11:16Z`)** — goal 2, but **21 of 22 records carry a harness message where the
  owner's words belong**: every record in session `1ae01700-…` whose private detail begins with `<task-notification>` or
  is the owner's own `/goal` command text. The hook matches `payload.prompt` with no filter
  (`apps/fgos/src/wiring/owner_reaction_hook.rs:176-196`), and Claude Code re-injects a synthesized user message on every
  goal check-in, so one standing `/goal` line containing T9's phrase `tiếng việt`
  (`packages/observe/contracts/owner-signals.v1.json:11`) produces roughly one record per hour of session life. The other
  signature with the same cause is `misread-goal` (3 of 6 records synthetic). Row `p-5yh2vvo5r6` owns "skips
  task-notification input"; settled in step 7 below. `misread-goal` is left unsettled on purpose — three genuine owner
  re-aims remain in it and it is the coach's own error class.
- **`land-gate-failed` (31), `land-conflict-aborted` (9), `capacity-held` (7 unsettled)** — 47 records whose detail is
  `land refused at step <step> with <code> after <ms> ms (<scope>)` and nothing else
  (`apps/fgos/src/wiring/land/refusal.rs:117-121`); the refusal message holds the path but the record does not, and
  `p-flcz3o5pwo` settled that shape as `wontfix`. Nothing to diagnose from evidence, and this run may not reproduce a
  land. `deferred`.
- **`land-checkpoint-unreadable` (11, last 2026-12-16)** — already closed by text:
  `domains/coding/skills/fgos-coding-planning/SKILL.md:161` now says "never a bare directory `plans/<dir>`". Not worked.
- **`q-a7igjvxse2` (open 1 h)** — a consequence of Problem 1, not a separate problem: it asks the owner to restore the
  one file whose bytes origin already carries.
- **`q-hyvgdzy2gi` (3 min, "Approve this merge step?")** — a run's own gate, not the coach's.
- **`coach-query-gap` (2 unsettled)** — not recorded again this run: the views did not answer imprecisely, they did not
  run at all, and that is Problem 3.

## Settled this run (step 7, before → after)

| Signature | Row | Unsettled before | After | Records closed |
|---|---|---|---|---|
| `wrong-language` | `p-5yh2vvo5r6` | 22 | 0 | 22 |

Ran `fgos friction resolve --class wrong-language --reason filed:p-5yh2vvo5r6 --by coach`. The row's `Done when` names
the ID ask-backs (T3) and the task-notification skip; the second clause is the one that covers all 21 synthetic records
here, and its phrase work should also name T9 (`owner-signals.v1.json:11`) or the standing-`/goal` trigger survives the
fix. That widening belongs to the same row, not a new one.

## Proposals, in one list

1. **Raised** — Problem 1 (code): a content-equal dirty path is not in the way, restored under the lock, with one owning
   test. Goal: Ship Faster — `product-priority-order.md:21`. Had to be raised twice: once for the fix
   (`a700334acf774f07`), once as a chore because the same check refuses this run's own report land
   (`5e8c332af4636cac`).
2. **Raised** — Problem 2 (applying an approved answer): apply `q-3qc67rv74i`'s Drafts A (anchor corrected to
   `case:head-window-*`), B and C, then `npm run build:skills`. Goal: Release con người — `product-priority-order.md:22`.
3. **Raised** — Problem 3 (code): the `head` row and socket verb that make `metrics query` a read instead of a question.
   Goal: Ship Faster — `product-priority-order.md:21`.

No owner question this run: two proposals are code the coach may not write, and the third applies a decision the owner
already made at `11:28:45Z`. Per `coach.maxProposals` (3), cold drafts beyond these went nowhere.

## Unresolved questions

- `q-ir47lcapbs` — open 8 h on a cleared premise (`85 GiB` free, floor `20`); Draft C is what closes it and Draft C is
  unapplied.
- `q-a7igjvxse2` — asks the owner to hand-restore a file whose working copy already equals `origin/main`; Problem 1 is
  why a door cannot do it.
- `q-qebwgzmlxv` — a shaper asking permission to run a read; Problem 3 is why.
- `q-hyvgdzy2gi` — a merge-step approval, not the coach's.
- `p-5yh2vvo5r6` — settled against; its `Done when` still needs T9 named.
- `07999c49df7624f9` — raise of Problem 3's ask with no row after 5 h.

## Owner answers

**`q-3qc67rv74i` — answered by the owner `2026-12-21T11:28:45Z`: option A, "Apply all three drafts as written".**

Written back here because its stated origin, `discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q5`, contains no such
anchor (the file's sections are `## 5. Q&A log`, `{#design}`, `{#tasks}`) and the file is not in the coach's writes. The
answer's own scope lies outside the asker's `writes` (`plans/reports`), so **this run did not apply it and cannot**; the
raise in Proposal 2 asks the secretary's route to.

**Draft A, with the one correction the ask door forces** — new text for `core/skills/fgos-coach/SKILL.md` step 6, a
bullet after line 45:

```
   - Anchor and scope. A coach question's `ref` is `case:head-window-<this run's id>` — the one anchor the ask door
     accepts without a `.fgos/workflow-runs` directory (`packages/questions/rust/src/refcheck.rs:157`); the coach owns no
     plan and no discussion it may write, so a plan or discussion anchor has no writable origin. The owner's answer is
     written into the run's report under `## Owner answers` (a path inside the coach's `writes`), and the `questions ack`
     reason names that section. `parts.scope` names only paths under `plans/reports`; a change that needs any other path
     is raised as `coordination-help`, never asked.
```

**Drafts B and C** apply exactly as written in
`plans/reports/coach-261221-1455-question-loop-three-gaps.md` § Draft texts: B is `core/skills/fgos-coach/SKILL.md:53`,
`coach-misread-goal` → `misread-goal`; C replaces the sentence at `core/skills/fgos-supervisor/SKILL.md:52-53` so a wake
cancels a question whose machine-condition premise it measured as cleared.

Answer recorded; `fgos questions ack q-3qc67rv74i` follows this report's land, with this section as its reason.

## What the coach itself got wrong

Nothing was rejected this run, but the previous run's Draft A was approved in a form the ask door refuses — the coach
wrote an anchor from a `case:` id it had already proven unusable in the same report. That is the coach's own error, and it
is why Proposal 2 carries a correction rather than a verbatim application. Two records were written about this run's
obstacles (`read-verb-filed-as-owner-question` and `question-origin-cannot-receive-writeback`, subject
`case:coach-261221-1835`).
