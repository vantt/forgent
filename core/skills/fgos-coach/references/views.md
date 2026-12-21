# Coach views

Each use case and the view that answers it. Run a view with `fgos metrics query --def <path> --json`, or every coach
view at once with `--def core/coach/observe/definitions`. The goal column matches `goal-compass.md`. A view that
answers `unmeasured` names its missing producer: report it, never guess the number.

| # | Use case | View | Goal it measures |
|---|---|---|---|
| U1 | Pick what to work on | `core/coach/observe/definitions/friction-hot.v1.query.json` | per signature, as the compass ranks frictions: layer `owner-communication` Release con người; kind `bug` or `doc` DoD; a wait or a retry Ship Faster |
| U2 | Diagnose one signature | `core/coach/observe/definitions/friction-cases.v1.query.json` | as U1 |
| U3 | Find a shared cause | `core/coach/observe/definitions/friction-by-ref.v1.query.json` | as U1 |
| U4 | Check a fix worked | `core/coach/observe/definitions/fix-effect.v1.query.json` | as U1 |
| U5 | Catch a regression | `core/coach/observe/definitions/friction-returned.v1.query.json` | DoD |
| U6 | Run health | `domains/coding/observe/definitions/failure-rate-by-{provider,model,account,executor}.query.json`, `plan-failure-rate.query.json`, `m7-first-pass.query.json` | DoD |
| U7 | Waste | `core/coach/observe/definitions/token-waste.v1.query.json`, beside `domains/coding/observe/definitions/plan-tokens.query.json` and `run-tokens.query.json` | Ship Faster |
| U7a | Startup tokens | `core/coach/observe/definitions/startup-tokens.v1.query.json`: input tokens each session held at its first model call, per persona and match kind; per match group, composed bytes ÷ 4 is the estimated fgOS part (*estimated*) and total − estimate is the unattributed remainder; `sum:` of a token part ÷ `count` is its average; `none` has no composed bytes (unknown, not zero) | Ship Faster |
| U8 | Where time goes, what stalls | `domains/coding/observe/definitions/phase-time.query.json`, `plan-lead-time.query.json`, `core/attention/definitions/plan-no-progress.query.json` | Ship Faster |
| U9 | The owner's load | `domains/coding/observe/definitions/m2-owner-wait.query.json`, `m3-interventions.query.json`, `plan-owner-wait.query.json` | Release con người |
| U10 | A producer that went silent | `core/coach/observe/definitions/producer-silence.v1.query.json` | DoD |
| U11 | Judge the coach itself | `core/coach/observe/definitions/coach-outcomes.v1.query.json` | Release con người |

U12 (the instruction surface) is the `instruction-audit` skill, not a view. U13 and U14 (memory and rule curation) read
`core/coach/observe/definitions/rule-evidence.v1.query.json` as `curation.md` says.

## How to read each view, and what the grammar cannot express

The query grammar groups one set of records by one list of keys; a record that lacks a key is left out (counted under
`coverage.missing`). Grouping keys are attributes, `ref:<kind>` and the record fields `subject.kind`, `subject.id`,
`basis` and `origin.*`; a record's id and kind are not keys. A definition run with `--def` takes no caller filter, and
its parameters are numbers. `join` and `without` match records on a ref kind, never on an attribute. Where a view
could not say exactly what its use case asks, it says the closest true thing, and the gap is named below. Each gap is
recorded as friction class `coach-query-gap`.

- **friction-hot.v1.** Unsettled friction per signature, layer and ISO week (`bucket`, Monday 00:00 UTC): `count`,
  `min:ts` (first seen), `max:ts` (last seen). A signature's total is the sum of its weeks; the weeks are its trend.
  Gap: distinct subjects and refs are not an aggregate. Read them from `fgos friction rank --json` (`distinctRefs`).
- **friction-cases.v1.** Unsettled friction per signature, producer and disposition, first and last seen. Gap: no row
  per record (id, subject and refs are not keys) and no signature parameter. Read the cases of one signature from
  `fgos friction list --json` (keep the records whose class is the signature), then `fgos friction show <subject>`.
  A record's private detail pointer is read the same way, not from this view.
- **friction-by-ref.v1.** Unsettled friction per plan (`ref:plan`) and signature. Gap: one ref kind per view; phase,
  run and session refs are not grouped, and a friction with no plan ref is only counted under `coverage.missing`.
- **fix-effect.v1.** Every friction recorded, settled or not, per signature and ISO week. Gap: the before and after
  windows cannot anchor on the signature's resolve (resolves and frictions share no ref kind). Take the resolve instant
  from `coach-outcomes.v1` (subjects settled as filed) or `friction-returned.v1`, and sum the weeks before and after it.
- **friction-returned.v1.** The last resolve per signature (`max:ts`), from resolves made by signature. A signature
  came back when `friction-hot.v1` shows it unsettled with a last seen after that instant. Gap: the comparison is the
  reader's, for the reason of fix-effect; a resolve by subject carries no signature and is not counted.
- **token-waste.v1.** Tokens of run attempts that did not pass or that reran earlier work (`fgos.rerun.kind` set), per
  plan, run and outcome, on the same attributes as `run-tokens` and `plan-failure-rate`.
- **producer-silence.v1.** The newest friction per layer, settled or not, its count and `age:ts` (seconds since it).
  Gap: the newest record per record kind (kind is not a key), the layer's usual rate, and the store's rejects do not
  fit one key list. Read rejects from the `fgos.observe.health` records (`sum:fgos.observe.health.rejected` per
  `subject.id`, one per writer).
- **coach-outcomes.v1.** One row per question the coach asked (`fgos.question.asker.persona` = `coach`): `count` 2
  once answered, `min:ts` asked, `max:ts` answered. One row per subject the coach settled with a `filed:` reason, with
  its resolves. Gap: resolves are grouped per settled subject, not per signature, because both record kinds share one
  key list; the signature and the backlog row are in `fgos friction show <subject>`.
