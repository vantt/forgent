# task-spec: fgos-clarifying

domain: core | lifecycle: Init | role: classifier | requires-skill: fgos-clarifying

## Input
- Raw submission text provided at submission time (untrusted string).
- The row's `area` and `priority`, passed by the intake caller.
- Domain vocabulary (the domains under `domains/` in the fgOS payload, each with its `registry.yaml`).

## Output
- Clear intent and known domain: the row, opened with one `fgos backlog add` carrying the `value` block with mission and tier (`core/skills/_shared/value-facts.md`); its `id` and `domain` returned to the caller. A refusal of the door is returned verbatim.
- Domain classification (one name from that vocabulary); when no domain fits, the unsure verdict `domain: null`, `domainUnsure: true` with a one-line question naming the candidate domains.
- Optional restatement/rewrite of vague `title`/`description` reported via one-line change message (`ap thang roi bao lai mot dong`).
- Single concrete question when submission goal/intent is not understood (`chi hoi khi khong hieu`).
- **No row** on an unclear intent or an unsure domain.

## Gates
- Soft: Silent by default (`chi hoi khi khong hieu`) — ask only on a genuine gap in understanding overall goal. Directly rewrite vague text (`ap thang roi bao lai mot dong`).
- Hard: Runs at Init; opens no row until the intent is clear and the domain is known.

## Verify-template
- N/A — Init submission intake, produces no code artifact.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| Submission intent is genuinely missing or ununderstandable | clarify-ask (sync) | user | submit-question | raw intent answer |
| Intent clear & domain classified | row opened (sync) | intake caller | verdict | `{id, domain}` or the door's refusal |
| No trigger matches | — return verdict directly — | | | |
