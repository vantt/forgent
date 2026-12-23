# task-spec: judge-ambiguity

domain: coding | stage: discovery | role: implementer | requires-skill: fgos-coding-discovering

## Input
- An item at stage `discovery`, `title`/`refs` already committed
  (`fgos backlog show <id>`).
- Any earlier discovery verdict already written in the item's artifact
  (`docs/history/<feature>/`).

## Output
- A verdict, `clear` or `unclear`, written in the item's artifact and
  returned to the caller (in a Workflow case, `fgos workflow answer
  <runId> --step discovery --answer "<verdict>"`). The skill never moves
  the stage.
- When the host dispatches it (`fgos workflow start coding/discover --item
  <id>`), a read-only worker: the verdict is returned as the `discovery`
  field of the result claim, in the form the prompt states, and the worker
  writes nothing; the host writes the discussion and records the facts.
  Beside `verdict`, a `clear` one carries `decisions`, `verify`, `evidence`,
  `size`, `rigor`, `valueFacts` (the `value-facts:` line) and `footprint`
  (the paths the change touches); an `unclear` one carries `missing` and
  `evidence`. A missing part or an unknown word makes the run unfinished.
- On `clear`: the item's real `verify` command, written in the artifact, and
  the value facts effort and risk: the `value-facts:` line of
  `core/skills/_shared/value-facts.md`, or the write itself when the session
  can write. An `unclear` verdict has neither.
- **Dispatcher's duty:** check the line and write it to the row before doing
  anything else with the verdict. When the subject is a plan and not a row,
  nothing is written.
- On `unclear`: the missing point and its evidence, so `exploring` starts
  from it. `unclear` means every open point was looked into and what could
  be found is not enough to conclude.
- Research that did not finish is returned as unfinished, with what is left
  (a dispatched worker: claim status `blocked`, no `discovery` field),
  never as `unclear`.

## Gates
- None owned at this stage — the verdict itself is the only checkpoint,
  and it is machine-alone (no `contextApprove`/`validateApprove` gate
  fires here).

## Verify-template
- N/A — this stage produces the item's own verify command, it does not
  run one itself.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A named library/API/concept surfaces that cannot be resolved from context already in hand — call as many times as there are independent ambiguous points | consult (sync) | researcher | consult | finding, folded into the `clear`/`unclear` verdict |
| Always, even when nothing is ambiguous: which files and components does this change touch, with file and line anchors | consult (sync) | researcher | consult | footprint, the evidence for the judgment |
| A `clear` verdict with a `value-facts:` line comes back | write (sync), before anything else with the verdict | dispatching session | record | effort and risk on the row (a plan subject: nothing) |
| No trigger matches | — self-judge and apply the verdict — | | | |

**No `advise` at this stage, by the skill's own hard rule.** Discovery is
machine-alone (D6) — it never asks a human directly. A gap needing a
product decision is precisely what an `unclear` verdict routes to
`exploring` for; `advise` belongs to `lock-decisions.md`'s own table, not
here. (Corrected from an earlier draft that wrongly carried an `advise`
row — found wiring `fgos-coding-discovering` for real, tsk-2t9c D14.)
