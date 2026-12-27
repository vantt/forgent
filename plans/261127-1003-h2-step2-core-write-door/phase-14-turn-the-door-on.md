---
phase: 14
title: "Turn the door on"
status: draft
dependencies: [17]
---

# Phase 14: turn the door on

The second land of the plan. It starts only when the activated release has the verbs.

## Inputs

- `plan.md` acceptance criteria 15 to 24; `.githooks/pre-commit`; `test/e2e/root-file-guard-hook.test.mjs`, which already points
  `FGOS_HOST_BIN` at a built host; `core/skills/_shared/doc-writer-door.md`; the specs of the door, document identity and documentation.
- `test/scripts/doc-health.test.mjs`.

## Footprint

The row of phase 14 in `plan.md`.

## Steps

1. **Live check of the search, before anything refuses** (criteria 15 and 16). On each machine that runs heads, `fgos doc check --help` answers. Then, on the
   activated release: the lead itself, one read-only worker and one writing worker each run `fgos doc locate --json` in a linked worktree. Keep the raw
   answers in the phase report: `state: ready`, candidates, main unchanged, one record per call naming its run or session. If one cannot open the
   index, stop here and raise `coordination-help`; the door stays off.
2. **Hook.** The documentation block calls `fgos doc check --staged` once and prints its findings, under the 20 s the hook gives a host call. A host that
   fails, or does not know the verb (an older release was activated again), refuses a commit that touches documents and names the fix, as the
   hook does for its other host calls: a silent warning would leave documents unchecked.
3. **Move every other caller and delete the script**: `scripts/doc-health.mjs`, `scripts/lib/doc-links.mjs` where nothing else uses it, the shared fragment, the
   specs and the governance text that name it. `test/scripts/doc-health.test.mjs` stays as the home of the proofs that are not about the script: the
   end-user docs index, the decisions index, the id registry, repeated ids and migrated items. Its rule cases go, because phase 11's tests own
   them now; its live check calls the host verb. `rg -n 'doc-health\.mjs'` may return only dated history.
4. **Procedure.** The shared fragment: locate with `--intend`, read, save the ticket, write, run `fgos doc check` before reporting done. Drafts go to
   `.fgos-doc/`, since a head cannot write `.fgos/` in its worktree. Add the `move` decision and what to do with no request. The rule unit names the
   commands in one sentence.
5. **Specs.** Door spec: sections 1, 4, 6.1, 6.2 (a writer may move one section; whole files and other areas go to admission), 8, 12, 13, the known limits
   of `plan.md` (Beyond the rule), and a decision-history entry citing WD-D1 and WD-D3 to WD-D7. Document identity: 8.3 and 14. doc-checks: 2.2, 6, 9
   and 12. Documentation spec: section 3, the row of step 2, and the two places that still name pkm `v0.7.1` as today's pin; they point at the
   semantic-search spec, which holds it. The guide on how a document is written. The example a project that is not fgOS copies: it calls the
   verb from its own hook or CI, and removing that call turns the door off there.
6. **Prove the refusal through the real hook**, in the e2e test, with this branch's hook and a host built from it: a new section with no ticket is
   refused, the same with a ticket passes, an edit under 40 words passes, an edit of 40 words or more passes and is recorded, a section moved without
   its link is refused, a slow search passes.
7. **Land** in two commits, the hook with step 3 in a commit of its own. Then repeat the first two cases of step 6 on a scratch branch with main's hook
   and the activated release, never landed. If they do not behave, revert the hook commit at once.
8. Ask the secretary for the follow-up row of criterion 23, with its date and owner, as `plan.md` says.

## Verify

```bash
node scripts/run-tests.mjs test/e2e/root-file-guard-hook.test.mjs test/scripts/doc-health.test.mjs
npm run build:skills && git diff --exit-code -- .agents/skills .claude/skills plugins/fgOS/skills
npm run fgos:dev -- doc check --all
rg -n 'doc-health\.mjs' .githooks core domains scripts test docs/platform
fgos coding verify --base main --worktree <path>
```

## Rollback

In this order: revert the hook commit, which brings the script back and stops the refusal at once, with no release, because the hook runs from
the checkout; then revert the procedure commit and compile the rules again, so no agent is told to save tickets. The verbs stay and do nothing on
their own. Projects that are not fgOS are not touched: none calls the verb unless it chose to.
