# task-spec: lock-decisions

domain: coding | stage: exploring | role: implementer | requires-skill: fgos-coding-exploring

## Input
- An item at stage `exploring` (unclear discovery verdict) with `refs`.
- Any prior discovery question already recorded in the item's artifact
  (never re-asked).

## Output
- `docs/history/<feature>/CONTEXT.md`: feature boundary, a D-ID decisions
  table, pinned terms, scout evidence and citations, canonical references.
- The doc MUST end with a literal `## Outstanding questions` heading —
  the human gate door's open-items check (`fgos gate check`) reads this
  exact heading to decide whether the `contextApprove` gate below can auto-approve.
- Each locked decision is written into CONTEXT.md's `## Locked decisions`
  table the moment it stabilizes; CONTEXT.md is the only record.

## Gates
- `contextApprove` — decided by the human gate door (`fgos gate check`)
  from facts: no written path in a `riskPaths` class above low, a size the
  gate-bypass level covers, and `## Outstanding questions` reading `None`
  record a policy grant; otherwise the door asks the person once
  (`fgos gate ask`), batched, showing the locked decisions and the
  specific open question. Without the grant (`fgos gate require`
  answers `consent-missing`) the skill does not hand the item on.

## Verify-template
- N/A — this stage produces a decision doc, not a code artifact.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A named library/API/concept the session cannot resolve from context surfaces mid-Socratic-lock | consult (sync) | researcher | consult | finding + clear/unclear |
| A candidate question passes material/grounded/answerable and cannot wait for the person to return later | advise (async) | advisor | advise | answer, locked as a new D-ID |
| No trigger matches | — pin as an assumption or defer to `shape-plan` — | | | |
