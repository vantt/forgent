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
