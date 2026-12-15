# task-spec: validate-plan

domain: coding | role: reviewer | reason: review | requires-skill: fgos-coding-validating

## Input
- `plan.md`, already shaped and its own gate-free.
- The real repo — every file/pattern/function the plan leans on gets read
  for real, never taken on faith.

## Output
- A reality-gate score (Mode fit / Repo fit / Assumptions / Smaller path /
  Proof surface / Impact-analysis posture), each PASS/FAIL with a
  concrete citation.
- A feasibility matrix for every medium+ risk the plan's own risk map
  named, each row backed by a file actually read, a command actually run,
  or an accepted official-doc confirmation — never "should work".
- A verdict: `READY` / `READY WITH CONSTRAINTS` / `NOT READY — RETURN TO
  PLANNING`.

## Gates
- `validateApprove` — the single gate in stage `planning`, decided by
  the human gate door (`fgos gate check`) from facts: no written path in a
  `riskPaths` class above low, a size the gate-bypass level covers, no
  open items in `plan.md`, and this task's own cost verdict `REVERSIBLE`
  record a policy grant; otherwise the door asks once (`fgos gate ask`),
  presenting the stuck point, the attempt already made, and the specific
  missing input, and a human channel answers it. `fgos plan` refuses to
  write children without the grant.

## Verify-template
- Every child spec's own `verify` (if the plan calls for a split) is
  proven runnable, per `normalizeChild`'s own rejection rule — never
  designed fresh here.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A precondition the reality gate needs cannot be resolved from context in hand (tier A's `fgos-researching` dispatch) | consult (sync) | researcher | consult | finding |
| No trigger matches | — write verdict artifacts (`result-1.json` & `report-1.md`) to the claim path — | | | |

**No `advise` call from this task, even when a trigger (T1/T2/T3) fires.**
The Gate's own "ask a person" branch has no `fgos ask`/`fgos answer`
anywhere in it — its question is the human gate door's (`fgos gate ask`),
and the door records the grant when a person answers through a human
channel.
`role: reviewer` is the roleGraph reviewer role for this operation in stage `planning`, dispatched via Assignment.
When dispatched as a reviewer Assignment, the reviewer MUST ONLY write verdict artifacts (`result-1.json` and `report-1.md`) at the claim path the prompt names. The reviewer MUST NOT call `fgos plan` or fire Work lifecycle edges directly; the driver evaluates the verdict artifacts and executes the lifecycle movement. When executing via the direct compatibility mode (non-Assignment path), the skill fires the planning→executing engine verb directly.
