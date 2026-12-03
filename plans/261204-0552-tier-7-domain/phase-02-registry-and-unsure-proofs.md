# Phase 2: The domain registry and the unsure verdict have their proofs

Capability: `code:implement`. Wave 1. Row: `p-pgmxt7n7hx` (remainder: the owning proofs).

## Inputs

- `plan.md` Outcome 3, criterion 4; the row's Done when ("registry and `domains/` name the same domains from one
  source …; `fgos-clarifying` returns an explicit unsure verdict … callers ask; one owning test for each").
- Landed halves: `3b75a94ea0`, `59340f96c1` (`clarifyingDomainVocabulary`, `src/state/domain-registry.mjs:175`; test
  `test/state/domain-registry.test.mjs` near 294); `7282fa8b89`, `6138c9ffb3` (unsure verdict:
  `core/skills/fgos-clarifying/SKILL.md:79-89,129-134`, `core/task-specs/fgos-clarifying.md:10-11`, caller
  `core/skills/fgos-secretary/SKILL.md:53`).

## Files it may write

`test/state/domain-registry.test.mjs`, `core/skills/fgos-clarifying/SKILL.md`, `core/task-specs/fgos-clarifying.md`,
and its report.

## Steps

1. Confirm the existing agreement case at about line 294 proves "registry and `domains/` name the same domains from
   one source" (both sides read the same compiled source, and a domain added to one only fails it). If it does,
   name it the owning proof in the report; if not, extend that case, never add a second one.
2. Add one case: the verdict vocabulary of the task spec includes the unsure verdict that the skill returns, and the
   skill's caller rule says to ask the owner on unsure rather than pick a domain. Read the text through the same
   reader the existing case uses; if the spec and skill disagree, fix the text so one names the verdict and the other
   refers to it.
3. Generated projections (`.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`) are rewritten by the
   land door; do not edit them.

## Verify

`node --test test/state/domain-registry.test.mjs`. Pass condition: criterion 4.

## Rollback

Revert the phase's merge commit.
