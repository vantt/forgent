# Coding-domain Observe definitions

`definitions/` holds the driving measures as `fgos metrics query` definitions:

```sh
fgos metrics query --def domains/coding/observe/definitions
```

Each file answers one question. Rates are left to the reader: a definition gives counts per outcome, and the rate is
the non-pass (or pass) count divided by the group's total.

## Kinds

`kinds/` holds the kinds the coding domain writes itself, declared here rather than in Observe, which names no measure
(`observe-kinds.v1`, the same shape a payload declaration has). The release payload loads them from any
`domains/**/observe/kinds/*.json`, merged after the built-in declarations and before the project's own
`.fgos/observe/kinds/`.

| kind | subjects | attrs | written by |
|---|---|---|---|
| `fgos.plan.scope.checked` | `plan`, `phase` | `fgos.plan.scope.outcome` (`in-scope`, `out-of-scope`) | none since `fgos-coding-driving` was retired (D-ADR0093); unmeasured until a skill records it once per checked phase, ref'd to the plan |
| `fgos.plan.defect.found` | `plan` | `fgos.plan.defect.class` (open set, kebab-case) | `fgos-coding-validating`, once per defect, ref'd to the plan |

Both are written through the one write door, `fgos metrics record --json -`, which is fail-open: a rejected record
never changes the writing step's own result. A measure whose required kind nothing declares answers `unmeasured` with
`kind-undeclared: <kind>` instead of a number, so an empty answer is a fact about the declaration, not a zero.

## Units

- `span` is in seconds: from the earliest record's start to the latest record's end.
- `fgos.duration` is in milliseconds: the run attempt's or verify command's own duration, so `sum:fgos.duration` is
  milliseconds too.
- Token measures (`fgos.usage.total_tokens`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`) are token
  counts.

## Where time per plan comes from

Each part of a plan's time is read from a record its own writer emitted, with no per-question or per-run lookup:

- `plan-owner-wait`: the owner's wait per plan, summed from `fgos.question.answered` records that carry the plan ref.
  `m2-owner-wait` is the same wait per question.
- `phase-time`: the wall span of each phase, from its first `running` fact to its last `done` fact. The facts are the
  phase status events the work-item door records (`fgos backlog set plan:<dir>#phase-<id> --status ...`), at their own
  instant, projected as `fgos.plan.status` with `fgos.plan.change: phase-status` and refs `plan` and `phase`. The lead
  records both (`fgos-workflow`, leading a plan, recording progress), so a phase run inline in the lead's session counts. A phase with only one of the
  two facts is `insufficient`, never 0; a phase parked and run again counts its whole wall time.
- `m2-worker-time`: the run time of passing unit attempts per plan (`fgos.run.attempt`). A plan whose phases ran
  inline has no row there; read `phase-time`. A unit's own run time per phase is an ad-hoc query over
  `fgos.run.attempt` by `ref:plan, ref:phase`.
