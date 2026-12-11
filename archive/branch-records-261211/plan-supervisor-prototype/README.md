# Record of branch `plan-supervisor-prototype`

Verdict: ARCHIVED (code stays reachable through a tag)

- Tip: `0ca1f3856b45e1830605a150aa0cc9fa914d7012`
- Dates: 2026-11-16 to 2026-11-16
- Commits not on main: 8 (8 counting merge commits)

A prototype driver for running plans with short sessions (`tools/plan-supervisor`: plan board, watchdog, runbook, readiness check, lane cap by priority), with its pilot friction review and measured result of running independent phases as parallel cases. The project supervisor (`fgos-supervisor`, `plans/261118-1045-project-supervisor`) replaced the idea. The code is about 1900 lines, so only the documents are copied here; the code lives on the tag.
The tip stays reachable through the annotated tag `archive/plan-supervisor-prototype`.

Files here: `spec.md`, `pilot-friction-review.md`, `driver-for-refactor.md`, `tool-README.md`, `tool-RUNBOOK.md`, `tool-SKILL.md`.

## Commit subjects (oldest first)

- `c7e6832892` 2026-11-16 feat(tools): plan-supervisor prototype for driving plans with short sessions
- `ce776f3703` 2026-11-16 fix(tools): plan-supervisor handles several projects on one machine
- `14f44af439` 2026-11-16 feat(tools): plan-supervisor runbook, readiness check for a fresh project, claude-only setup
- `57bc6c39c0` 2026-11-16 docs(tools): plan-supervisor runbook records the fresh-project run end to end
- `e36759f951` 2026-11-16 docs(tools): plan-supervisor skill also triggers on a request to run one plan
- `1526c036a5` 2026-11-16 fix(tools): plan-supervisor caps concurrent work in lanes, admitted by priority
- `9cf42dfc5b` 2026-11-16 docs(tools): measured result of running independent plan phases as parallel cases
- `0ca1f3856b` 2026-11-16 docs(plans): bring the plan-supervisor spec up to date with the pilot
