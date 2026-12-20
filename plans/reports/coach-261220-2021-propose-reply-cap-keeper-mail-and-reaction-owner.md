# Coach run — 2026-12-20 20:21 (+07), fg-server2

One run of the learning loop. Three problems worked, three proposals (two up, one owner question), the rest named
below and handed back. Nothing was edited in place: no rule text, no memory, no backlog row, no goal.

## What this run read

- **Goal compass** — `core/skills/fgos-coach/references/goal-compass.md`. Goals: 1 Ship Faster
  (`core/instructions/product-priority-order.md:21`), 2 Release con người (`:22`), 3 DoD (`:24`).
- **Friction store** — `fgos friction rank --limit 60 --json`, then every case of the three signatures worked below
  through `fgos friction show <subject> --json`. Ranking window: unsettled records of the ISO week that starts
  2026-12-14, from `core/coach/observe/definitions/friction-hot.v1.query.json`; totals compared against all-time
  counts because the store has long-stale signatures whose numbers are history, not waste.
- **All nine observe definitions** in `core/coach/observe/definitions/` (`--def core/coach/observe/definitions`).
  Gaps that answered partly, reported not guessed: `friction-by-ref.v1` leaves 419 records out for having no
  `ref:plan`; `friction-cases.v1` leaves 140 out for having no producer; `friction-returned.v1` answers one row and
  leaves 617 out for having no class. Every view needs its records to carry the key, so a producer that omits a ref
  or class is invisible to the view that would judge it.
- **The owner's side** — `fgos questions --json` (10 needsYou, 32 answered this session), `fgos mailbox status
  --json`.
- **Prior coach reports and their outcomes** — `plans/reports/coach-261219-1810-learning-loop-land-paths-unexplained-id.md`,
  `coach-261219-1811-batch-question.md`, `coach-261219-1p57-learning-loop-keeper-secretary-cli-question-drop.md`:
  read before choosing, so the same problem is not worked twice.

## How the three were picked

By the compass: goal first, then count, and a signature already owned is not worked again.

| this week | all time | class | layer → goal | worked? |
|---|---|---|---|---|
| 18 | 31 | `land-gate-failed` | git → 1 | no: row `p-ein2j3mkf7` closed 2026-12-19, no record after 12-16 |
| 13 | 14 | `main-checkout-dirty-overlap` | git → 1 | no: rows `p-kz4ijtwdda`, `p-6gir6iutxi` proposed |
| **10** | **12** | **`workflow-propose-output-truncated`** | workflow → 1 | **yes, problem 1** |
| 9 | 18 | `git-output-limit` | git → 1 | no: row `p-w5meuxhkgy` closed 12-15, no record after 12-15 03:06 |
| 8 | 9 | `land-paths-empty` | git → 1 | settled this run (row `p-v7p5np5gsa`) |
| 8 | 8 | `unexplained-id` | owner-communication → 2 | settled this run (row `p-5yh2vvo5r6`) |
| 7 | 7 | `merge-consent-missing` | git → 1 | no: the Iron Law doing its job; its record names no lost work |
| 6 | 6 | `land-checkpoint-unreadable` | git → 1 | no: carried; `q-k7ooonwdzc` open 1d asks for the fix |
| 6 | 6 | `land-conflict-aborted` | git → 1 | no: doctrine already names the repair (`docs/platform/land/spec.md:110`, `docs/platform/supervision/spec.md:266`, `core/skills/fgos-lead/SKILL.md:188`) |
| 5 | 11 | `untested-cli-version` | tool → 1 | no: row `p-7r4yxkqx3e` |
| **4** | **5** | **`keeper-mail-sender-share-full`** | runner → 1, and 3 | **yes, problem 2** |
| **12** | **12** | **`wrong-language`** | owner-communication → 2 | **yes, problem 3** |

One deviation from pure count, stated so it is not hidden: `land-conflict-aborted` (6) and `merge-consent-missing` (7)
out-count the keeper signature (4), but both are the land door refusing correctly on a lead's own branch, costing a
retry of 4–73 s, while the keeper signature drops a finished unit's result (rank 3). Count ranks records; the compass
ranks goals hurt. I followed the hurt.

---

## Problem 1 — `fgos workflow propose` cannot answer a real plan, and the fix that closed the row did not hold

**Signature** `workflow-propose-output-truncated`, layer `workflow`, producer `lead`, disposition `blocked`.
12 records all time, 10 this week; last 2026-12-19T17:11:46Z.
**Goal** Ship Faster (`core/instructions/product-priority-order.md:21`) and DoD
(`core/instructions/product-priority-order.md:24`): a row marked done whose behaviour came back.

**What happens.** A lead opens its phase case with `fgos workflow propose --slices … --plan … --json`. For a plan
whose slices write `apps/fgos`, the answer is 225,464 bytes against a single-reply cap of 60,000
(`packages/session-host/rust/src/forwarder.rs:24`, refusal at `:628`), so the answer is refused `reply-too-large`; on
the newer release the same verb prints nothing the caller can read and answers `host-output-unreadable`, which hides
the refusal itself. Either way no case opens, and the phase cannot run.

**Where it lands.** Four plans have parked on it:

- `261219-0124-macos-holder-lock-driver` (parked, later closed) and `261219-0244-macos-event-store-writes` (parked,
  later closed) — 2026-12-19, records `12:50:40Z`, `17:11:46Z`, commits `726c67c6a6`, `0804a8536f`.
- `261220-1745-fast-p-ttkcd62qbb` and `261220-1821-fast-p-by4qglvlfb` — **parked today**, commits `85a17350f0`,
  `1ce949c44e`, each phase file carrying "workflow propose … answers host-output-unreadable through the lead socket".
  Their slice lists are written and their worktrees exist; only the case cannot open.

**Why it counts as broken rather than unfinished.** Row `p-a3pwwllx27` — "Lead cannot open a workflow case: `fgos
workflow propose` refusal is cut off (host-output-unreadable)" — is `done`, closed by plan
`261219-0304-fast-p-a3pwwllx27`. The next day the class returned, and it is live again today. The delivered work
(`b4ccce0567` widening a test scan into the slice instead of refusing, `0804a8536f` skipping `.claude/worktrees`
copies) shrank what gets scanned; it never bounded what gets *answered*, so the same wall is hit again by any slice
that writes a large file.

**Proposal 1 (raised, not applied).** Reopen with the right shape: the reply is bounded, not the scan.
`fgos workflow propose` should answer a frame plus per-slice summary (kind, name, writes, one line each) and write the
full proposal document beside the plan, naming its path — or stream it. The decision belongs to a planner; the coach
does not design it. Raised as `coordination-help` naming this report and row `p-a3pwwllx27`.

**Already in the owner's hands (not asked again).** `q-psdeoiutkh` (11:34 today, recommended A) asks the owner to run
one slice proposal outside the cage on fg-server for plan 261220-1745 — a workaround for this same wall.

---

## Problem 2 — 28 mails are waiting in a row that never drains, and the sender's share is full

**Signature** `keeper-mail-sender-share-full`, layer `runner`, producer `runner` and `supervisor`, disposition
`advisory`, `frictionKind` `instability`. 5 records all time, 4 this week; last 2026-12-19T22:47:29Z.
**Goal** Ship Faster (`product-priority-order.md:21`) and DoD (`:24`): the record names work that was done and whose
result never reached the record.

**What happens.** Every record is the same refusal, `sender-share-full (per_sender=10)`. A sender may hold 10 unread
messages with one recipient (`packages/mailbox/rust/core/src/policy.rs:564`, limit in
`packages/mailbox/contracts/limits.v1.json:13`, whose own note calls 10 a placeholder, unmeasured). Keeper notices go
out from an identity that is not registered, so they share one sender key
(`packages/mailbox/rust/core/src/counters.rs:15`) — the tenth pending mail blocks the eleventh, whoever sends it.

**What it costs, from the records.** `run:unit-run-1797696144487-d67abc0c` (12-19 16:10): a red-team slice run
published its result beyond the slice writer, so the unit's outcome was not recorded and its slice retried for it.
`run:run-1797703390610-fcdd6880` (18:14): a keeper wake to the secretary lost a plan-done notice with the micro-plan
enclosed.

**Why the class is bigger than five.** The door's own counters say so: `fgos mailbox status --json` (2026-12-20 13:10Z)
reports **28 pending**, oldest 78,835,547 ms (21.9 h), one head undrained for 121,251,920 ms (33.7 h), **23
`sender-share-full` refusals** in the door's own count, and 23 hook outcomes dismissed `record:lock-busy`. The drain
happens on a head's next turn, so an idle owner-facing head holds the queue for hours and every keeper notice to it
fails. Five friction records undercount a refusal that happened 23 times.

**Where it stands.** Row `p-5lzbe67n7y` (filed 2026-12-19 by `supervisor:fgos-qn6v`) carries the answered-question
half: an answered question resumed to an undrained head is dropped. That row's title and reason say nothing about the
undrained-idle-head half (a queue that only drains on a new turn) or the placeholder share of 10.

**Proposal 2 (raised, not applied).** Widen `p-5lzbe67n7y` before it is planned, so one mechanism answers both halves:
either the drain no longer depends on the head's next turn, or a sender's share is measured rather than the placeholder
10, and the refusal names which of the two it hit. Raised as `coordination-help` naming this report and that row. The
choice is a design decision for a planner, not the coach's.

---

## Problem 3 — a reaction signal fires on words that are not the owner's

**Signature** `wrong-language`, layer `owner-communication`, producer `owner-reaction-hook`, disposition `advisory`,
`frictionKind` `awkward`. 12 records all time, 12 this week; last 2026-12-20T12:54Z.
**Goal** Release con người (`core/instructions/product-priority-order.md:22`), which the compass measures as the
frictions of layer `owner-communication` (`core/skills/fgos-coach/references/goal-compass.md:27`).

**What happens.** The hook matches its phrases against the prompt it is handed
(`apps/fgos/src/wiring/owner_reaction_hook.rs:161`, `let signatures = matched(prompt);`) and records one friction per
matched signature. Of the 12 records, 10 were handed a frame a program injected in the prompt's place — a
`<task-notification>` block repeating a scheduled check — one a `<pasted_content>` block, and only 1 the owner's own
first prompt, which was an instruction ("reply in Vietnamese"), not a correction of anything already sent. Two sessions
(`1ae01700-…`, `694222b9-…`) carry 11 of the 12.

**Why the text matters.** The phrase that fires is the bare word for the language
(`packages/observe/contracts/owner-signals.v1.json`, signature `wrong-language`: `nói đơn giản`, `dễ hiểu hơn`,
`tiếng việt`). A phrase naming a language is not T9; T9 is the owner correcting a message already sent
(`core/skills/_shared/owner-communication.md:177`, tables T1–T12). The standard's own paragraph is what admits the
misreading: it says the list is provisional and the coach refines it
(`core/skills/_shared/owner-communication.md:179`), and nothing there says which words count as the owner's. So the
fix has two halves: the standard must say only the owner's own typed words are a reaction, and the hook must skip
injected frames before matching.

**What it costs.** A false reaction is a wrong lesson at the top of the loop: 12 of this week's owner-communication
records are noise, and the coach reading them next run would learn a rule the owner never signalled.

**Proposal 3 (owner question).** One small text version, put to the owner rather than edited. Replace the paragraph at
`core/skills/_shared/owner-communication.md:179` with:

> The owner's reaction is how the reader's side reports a shortfall. The list is provisional: the coach refines it
> from the friction records. Only the owner's own typed words are a reaction: a frame a program puts where the prompt
> would be — a `<task-notification>`, a `<system-reminder>`, a `<pasted_content>` block, a goal check-in that repeats
> an earlier `/goal` text, a brief an agent wrote for itself — is that program's words, never one of T1-T12. A phrase
> that sets the language or the length ("answer in Vietnamese", "keep it short") is an instruction, not T9; T9 applies
> only when the owner corrects a message already sent.

Approving it also widens the hook's own row `p-5yh2vvo5r6` (settled for its `unexplained-id` half this run) from
"phrases too broad" to "which prompts are the owner's" — the two halves are one fix.

---

## Read, and not worked (with the reason)

- **`land-conflict-aborted`** (6, last today 06:32): the land door refuses a stale conflict at
  `packages/land/rust/src/land.rs:1559`; the doctrine already says one still-refuses case keeps the code naming the
  repair, and three specs name it. One branch (`macos-git-wal-port/plan`) was refused twice on 2026-12-18 (07:22,
  16:01) with no `coordination-help` raised between, which the twice-refused rule asks for; a behaviour to watch, not a
  new mechanism.
- **`merge-consent-missing`** (7): the consent the lead must take anyway; no lost work in any record.
- **`land-checkpoint-unreadable`** (11 all time): carried, `q-k7ooonwdzc` open since 2026-12-19 11:13. The fix is
  written in that question and waits on the owner, so the coach does not ask again.
- **`main-checkout-dirty-overlap`** (14, last today 09:35): two proposed rows (`p-kz4ijtwdda`, `p-6gir6iutxi`) own it.
  Row `p-xq3shspjlt` (checkpoint row invalid, P1) is the same family and also filed.
- **`untested-cli-version`** (11): row `p-7r4yxkqx3e` owns it; every record names a tested-version list that follows
  the installed CLI.
- **Retrospective family** (`retrospective-door-docDeferral` 64, `-routing` 29, `-freshness` 6, `verify-miss` 24): no
  record after 2026-09-11 or 2026-09-07. That is the retired retrospective loop's history, not this quarter's waste.
  Named so the next run does not re-rank it as today's top item.

## What is waiting on the owner right now, and what one answer buys

Three fast plans are parked behind machine disk, and the cause has been asked twice in 90 minutes:

- `q-rp3nworbp6` (13:04 today) — free space on **fg-server**, unblocks `261220-1821-fast-p-by4qglvlfb` and
  `261220-1745-fast-p-ttkcd62qbb`.
- `q-3wushcbvzn` (11:43 today) — free space on **fg-server2**, unblocks `261220-1505-fast-p-e3tmgbbeuw` and every
  session start there until 20 GiB are free.

Two questions for one cause on two machines; a single "free space on both" answer would have covered both. Recorded as
an observation for the supervisor, not raised again: asking a third time would spend the owner's attention twice for an
answer already open. Separately, `q-psdeoiutkh` (11:34) still wants one slice proposal run outside the cage by hand —
the same wall as problem 1.

## Judging the coach itself

`coach-outcomes.v1` answered 22 rows: the questions this loop asked, and the subjects it settled as filed. Of the last
run's three proposals, one is open and unanswered (`q-k7ooonwdzc`, 1d) because the question was auto-cancelled twice
before it reached the owner; two became rows (`p-v7p5np5gsa`, `p-5yh2vvo5r6`) and both signatures are now settled
because of it. The pattern worth naming: the loop's questions reach the owner late, and a question asked just before a
plan closes is lost. Nothing changed about it this run.

## Settled this run (step 7, before → after)

Only closes written as `filed:<row>`, never a wish:

- `land-paths-empty`: 9 unsettled → 0, `friction resolve --reason filed:p-v7p5np5gsa`.
- `unexplained-id`: 8 unsettled → 0 (6 records written by this call; 2 were already resolved),
  `--reason filed:p-5yh2vvo5r6`.

`keeper-mail-sender-share-full` stays unsettled on purpose: its row exists but only half the behaviour, and problem 2
asks to widen it first.

## Proposals, in one list

1. **Raised** — `coordination-help` for `workflow-propose-output-truncated`: bound the reply, not the scan; row
   `p-a3pwwllx27` is marked done and the class returned the next day.
2. **Raised** — `coordination-help` for `keeper-mail-sender-share-full`: widen row `p-5lzbe67n7y` to the undrained-idle
   head and the placeholder share, one mechanism for both halves.
3. **Asked** — one owner question, the guard paragraph above for
   `core/skills/_shared/owner-communication.md:179`, with the hook's prompt filter as its implementation.

Nothing else was written: no backlog row, no goal, no rule, no memory.

The coach stops after this report.
