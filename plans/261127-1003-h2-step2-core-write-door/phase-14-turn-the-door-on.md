---
phase: 14
title: "Turn the door on, integrate and land"
status: draft
dependencies: [8, 9, 10, 11, 12, 13]
---

# Phase 14: turn the door on, integrate and land

## Inputs

- The merged plan branch; `plan.md` acceptance criteria 11 to 25.
- `.githooks/pre-commit`; `core/skills/_shared/doc-writer-door.md`; the specs of the door, document identity and documentation.

## Footprint

The row of phase 14 in `plan.md`.

## Steps

1. **Hook.** The documentation block calls `fgos doc check --staged` once and prints its findings. The refusal says, in at most 20 lines and 2,000
   characters, what to do: the runner returns exactly that much to a worker for its one repair round. An active host that does
   not know the verb warns and lets the commit go; a host that fails refuses.
2. **Procedure.** The shared fragment: locate, read, save the ticket, write, run `fgos doc check` before reporting done. Drafts go to
   `.fgos-doc/`, since a head cannot write `.fgos/` in its worktree. Add the `move` decision. The rule unit names the two commands in one sentence.
3. **Specs.** Door spec: sections 1, 4, 6.1, 6.2 (a writer may move one section; whole files and other areas go to admission), 8, 12, 13 and a
   decision-history entry citing WD-D1 and WD-D3 to WD-D7. Document identity: 8.3 and 14. Documentation spec: section 3 and the row of step 2. The
   guide on how a document is written. The configuration example a non-fgOS project copies.
4. **Prove the refusal for real** on a scratch branch, never landed: a new section with no ticket is refused, the same with a ticket passes, an
   edit under 40 words passes, an edit of 40 words or more passes and is recorded, a section moved without its link is refused. Keep the
   outputs in the phase report.
5. **Integrate.** Merge `main`, regenerate, run the closing gate, land. Ask for a release: phase 6 and the refusals need the activated host.
6. Ask the secretary for the follow-up row of criterion 23, with its date and owner, as `plan.md` says.

## Verify

```bash
node scripts/run-tests.mjs test/e2e/root-file-guard-hook.test.mjs
npm run build:skills && git diff --exit-code -- .agents/skills .claude/skills plugins/fgOS/skills
npm run fgos:dev -- doc check --all
fgos coding verify --base main --worktree <path>
```

## Rollback

Revert the hook commit: the hook then checks links and headers as after phase 11. No release is needed, because the hook runs from the
checkout. The verbs stay and do nothing on their own.
