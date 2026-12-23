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
- What follows the verdict, done by the dispatching session:
  - `rooted` with one evident fix: a settled discussion that carries the report;
  - `rooted` with directions that trade off: an open discussion that carries the report, for shaping;
  - `refuted` (no defect in this repository): the row is closed `wontfix` with the evidence;
  - `inconclusive`: the owner is asked, naming what is missing.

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
