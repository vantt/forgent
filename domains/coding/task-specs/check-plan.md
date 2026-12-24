# task-spec: check-plan

domain: coding | role: reviewer | reason: review | requires-skill: fgos-coding-validating

## Input
- A ready plan about to be delivered: `plans/<dir>/plan.md` and its phase files, with the plan's `base`.
- The real repo as it is now, and what landed since `base`.
- A reader who did not write the plan.

## Output
- One short read that answers two questions, each with a concrete citation (an existing repo-relative file,
  a URL, an `evidence:`/`verify:`/`test:` ref or a command):
  - **still needed**: is the outcome still wanted, or did something since `base` already deliver or drop it?
  - **still true**: do the paths, symbols and contracts the plan names still exist and behave as it says?
- The design is not judged again.
- Claim status `done` when the plan holds. Claim status **`blocked`**, naming what no longer holds, when it
  goes back to `plan`; never `done` with findings.
- A `lane: fast` plan was reviewed by nobody before this read, so here it also gets the criteria of
  `validate-plan`, once.
- The case settle refuses `plan-validated` (`receipt-evidence-missing`) unless the claim or `report-1.md`
  carries both answers. In the claim:

```json
{"planCheck": {
  "stillNeeded": "evidence:backlog-row-still-open",
  "stillTrue": "docs/reading-map.md lists every path the plan names"
}}
```
  In `report-1.md`, one line each (`- still needed: yes <citation>`).

## Gates
- None owned here. The owner approved the plan before it became `ready`.

## Verify-template
- N/A — a read of the plan against the repo; it runs no phase's `verify`.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A fact the read needs cannot be resolved from context in hand | consult (sync) | researcher | consult | finding |
| No trigger matches | — write `result-1.json` and `report-1.md` to the claim path — | | | |

As a dispatched reviewer it writes only those two files at the claim path the prompt names; its caller acts on
the verdict.
