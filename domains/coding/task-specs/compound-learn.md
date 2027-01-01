# task-spec: compound-learn

domain: coding | stage: retrospective | role: implementer | requires-skill: fgos-coding-knowledge

## Input
- A `done` plan: its directory, its closing report and the frictions logged
  during its life.

## Output
- One to three claims the plan showed (fact, rule, failure mode, decision or
  procedure), each as one evidence line in the knowledge unit that already
  carries it, or a drafted paragraph for an admission request; a claim whose
  carrier the registry does not hold gets its report line instead (table
  below). No document is written per plan.
- For each claim, what the `registration` of its carrier asks for (`create` and
  `no-place` have no carrier and always hand in their slip). A slip is written
  together with the evidence line or the paragraph (`slip.json`, `locate.json`,
  `locate-answer.json`, `material.md`; the shape is in the skill). The writer
  does not commit, attest or hand off: the lead checks the slip, records it
  after the land and writes down the lesson.

  | mark of the page that carries the claim | writer | lead |
  |---|---|---|
  | `registered` | one evidence line and one slip | attests after the land |
  | `unregistered` | edits the section only if the claim changes what it states; no evidence line, no slip; one report line | keeps the line in the report of the run |
  | `unknown` | evidence line and slip, with `"registration": "unknown"` in `slip.json` | before the land, runs the same locate call from the main checkout and reads the mark; on `unregistered`, drops the slip and the evidence line and writes the report line; still `unknown`, keeps the slip and attests after the land, where a refusal for registration becomes the report line and not a send-back |

  The report line, one per claim:
  `outside the registry: plan:<dir> | <path>#<heading> | <reason>`.
  The reason starts with `already stated:` or `section changed:`. An unregistered page is never a reason to choose a registered page that carries the claim less well.
- When the plan showed nothing reusable, one sentence saying so and why.
- A one-line verdict returned to the caller: the claims, the units grown, the
  slip directories and the requests to open, followed by each report line.

## Gates
- None — this stage never asks a person.

## Verify-template
- Each claim has an evidence line (or a drafted paragraph) with a complete slip,
  or its report line.
