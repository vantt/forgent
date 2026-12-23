# task-spec: validate-plan

domain: coding | role: reviewer | reason: review | requires-skill: fgos-coding-validating

## Input
- `plans/<dir>/plan.md` and its phase files, already written.
- The real repo — every file/pattern/function the plan leans on gets read
  for real, never taken on faith.

## Output
- A reality-gate score (Mode fit / Repo fit / Assumptions / Smaller path /
  Proof surface / Impact-analysis posture), each PASS/FAIL with a
  concrete citation.
- The case settle (RUL-WF-43) refuses `plan-validated` (`receipt-evidence-missing`) unless
  `result-1.json` or `report-1.md` carries that score in this shape, one entry per dimension, even for a
  one-hunk plan. A citation is an existing repo-relative file (`docs/x.md:12` counts), a URL, an
  `evidence:`/`verify:`/`test:` ref or a command (`fgos dispatch decide ...`); prose such as "looks fine" is none.
  The same lines in `report-1.md` (`- Mode fit: PASS <citation>`) count; every medium+ risk of `plan.md` also
  needs a cited `feasibilityMatrix` row named by the risk (a plan with no medium+ risk needs none).

```json
{"realityGate": {
  "modeFit": "PASS domains/coding/task-specs/validate-plan.md: one phase fits a one-hunk change",
  "repoFit": "PASS docs/reading-map.md lists every path the plan names",
  "assumptions": "PASS evidence:read-the-widened-files",
  "smallerPath": "PASS cargo test --workspace: no smaller path than the one hunk",
  "proofSurface": "PASS verify:the-slice-verify-command",
  "impactAnalysisPosture": "PASS fgos dispatch decide --for impact-analysis --json"
}}
```
- A feasibility matrix for every medium+ risk the plan's own risk map
  named, each row backed by a file actually read, a command actually run,
  or an accepted official-doc confirmation — never "should work".
- A verdict: `READY` / `READY WITH CONSTRAINTS` / `NOT READY — RETURN TO
  PLANNING`.

## Gates
- None owned here. The plan becomes `ready` only on the owner's `Approve`; a `lane: fast` plan's admission to the fast
  lane approved the frame.

## Verify-template
- Every phase's own `verify` is proven runnable, never designed fresh here.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A precondition the reality gate needs cannot be resolved from context in hand | consult (sync) | researcher | consult | finding |
| No trigger matches | — write verdict artifacts (`result-1.json` & `report-1.md`) to the claim path — | | | |

**No `advise` call from this task.** A failed check returns the plan; it does not ask the owner.
`role: reviewer` is the roleGraph reviewer role for this operation in stage `planning`, dispatched via Assignment.
When dispatched as a reviewer Assignment, the reviewer MUST ONLY write verdict artifacts (`result-1.json` and
`report-1.md`) at the claim path the prompt names; its caller (the plan's lead or the Workflow run) acts on the
verdict.
