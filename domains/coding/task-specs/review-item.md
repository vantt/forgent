# task-spec: review-item

domain: coding | role: reviewer | reason: review | requires-skill: fgos-coding-validating

## Input
- A diff and its own `verify` result: of an item at `awaiting-approval` (verified, its branch not yet landed), or
  of an existing branch named to `coding/review`.

## Output
- `result-1.json` containing:
  - `status`: `"done"` | `"blocked"` | `"failed"`
  - `assessment.verdict`: `"pass"` | `"findings"`. Only an open P0 or P1 finding makes the verdict `findings`, which
    blocks the merge; P2 and P3 findings ride a `pass`.
  - `summary`: concise summary of review findings
  - `evidenceRefs`: array containing both a candidate diff reference (`evidence:candidate-diff` or `diff:...`) and a verify result reference (`evidence:verify-...` or `verify:...`).
  - `findings`: the finding table, an array (empty on a clean `pass`) of rows
    `{id, severity, route, evidence, disposition}`:
    - `id`: a short id unique in this review (`F1`, `F2`, ...);
    - `severity`: `P0` | `P1` | `P2` | `P3` (P0 and P1 block, P2 and P3 do not);
    - `route`: `patch` | `decision-needed` | `defer`;
    - `evidence`: one line naming where the finding stands (a file and line, a command and its output);
    - `disposition`: `open` as the reviewer writes it; the driver later sets `accepted` | `rejected` | `deferred`.
      A `rejected` or `deferred` P0/P1 row no longer blocks.
- `report-1.md`: reviewer review findings and evaluation (actionable specifics for every P0/P1 row; on a `pass`, the
  clean code rationale).

The case settle refuses a review whose verdict disagrees with its table, whose table has a malformed row, or that
names no candidate diff and verify result (RUL-WF-43, `docs/platform/workflow/spec.md`).

## Gates
- None owned here — the outer approve/merge gate (CTR005, hard, D5) is a
  separate mechanism this task's verdict feeds into, never replaces.

## Verify-template
- N/A — this task judges an existing verify result, it does not design a
  new one.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A pattern/precedent in the diff needs a fact this reviewer cannot resolve from context in hand | consult (sync) | researcher | consult | finding |
| A finding touches product scope, not implementation correctness | advise (async) | advisor | advise | answer, folded into the review verdict |
| No trigger matches | — render the verdict — | | | |

Multiple executors may claim this task-spec (a human at the merge
consent gate, `/code-review`, or a future reviewer-agent whose `claims` names it)
— the contract above is what all of them owe, regardless of who holds it.
