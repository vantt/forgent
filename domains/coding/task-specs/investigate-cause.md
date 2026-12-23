# task-spec: investigate-cause

domain: coding | role: researcher | reason: consult | requires-skill: fgos-coding-investigating

## Input
- A row of work type `bug`: its report, and whatever it names (an error, a command, a run).

## Output
- A report holding, in order:
  - the reproduction: the command or steps, and the observed failure;
  - the cause, traced to the point where a fix prevents the failure, each link with its evidence (a file and line, a
    command and its output);
  - one verdict: `rooted`, `refuted` or `inconclusive`;
  - for `rooted`, the fix direction, or the directions and what each trades away.
- The claim is `done` only for `rooted`: a `done` claim is what proves the cause. `refuted` (no defect in this
  repository) and `inconclusive` are claim status **`blocked`**, with the report and a `blocker` that says in one line
  why no cause is proven.
- What follows the verdict: the discussion is `settled` for `rooted` with exactly one evident fix, and `open`, carrying
  the evidence and what is missing, for everything else. No row is closed and no question is asked from this report.
- When the host dispatches it (`fgos workflow start coding/investigate --item <id>`), a read-only worker returns the
  report as the `investigation` field of its result claim and writes nothing:

```json
{"investigation": {
  "verdict": "rooted | refuted | inconclusive",
  "summary": "...",
  "reproduction": "<command or steps, and the observed failure>",
  "cause": "<the point where one fix prevents the failure>",
  "evidence": ["file:line - fact"],
  "fixes": ["<direction - what it trades away>"],
  "missing": "<what is needed to go on>"
}}
```
  `evidence` is always there; `rooted` needs `reproduction`, `cause` and `fixes` (one entry when one fix is evident);
  `inconclusive` needs `missing`. A claim with no verdict is a failed run: nothing is written and the next start of
  the item carries the case on. Research that did not finish is that too: `blocked`, no `investigation` field.
  In a discussion instead of a case, the report is written into it, and only `rooted` counts as a proven cause.

## Gates
- None. Nothing is planned or edited on an unproven cause.

## Verify-template
- N/A. The reproduction is the proof the later fix turns green.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A fact about a library or an outside system the repository cannot answer | consult (sync) | researcher | consult | finding |
| No trigger matches | — report — | | | |

No file of the repository is changed. A reproduction that needs a file writes it outside the tree.
