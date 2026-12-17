# Phase 12 — Doctrine, docs, model, changelog B (step B)

> Re-plan 261217 (step B): done in c04c73dfdf. The settled fact and decision went to docs/platform/component-authority/spec.md (the coding-pack row's spec); `fgos doc locate` answered partial with no candidates. scripts/ stays unplaced (owner, debt p-cgsag7jzju).

Prepared in wave 1 on its own branch (text only); rebased onto post-A main and landed with phase 11 in phase 13.
One implementer. Every maintained-doc change goes through the documentation write door (`fgos doc locate`, then grow
the unit that carries the claim; no new document).

## Context links (every current caller, `git grep -n "test-affected"` 2026-12-15; same file set on main and on the harden end state, lines below are harden's)
<!-- Updated: Rebase on harden-next-round 2026-12-15 -->
- `core/instructions/definition-of-done.md:29` (source of AGENTS.md's DoD block and `.fgos/instructions/effective/rules.json`)
- `core/skills/_shared/plan-contract.md:182` (rendered into `.agents/skills/_shared/`, `plugins/fgOS/skills/_shared/`)
- `domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md:57` (harden `f9f14f5709` rewrote the file;
  was `:95`; rendered copies under `.agents/`, `plugins/`)
- `domains/coding/task-specs/implement-item.md:26`, `domains/coding/instructions/coding-verification-discipline.md:19`,
  `domains/coding/AGENTS.md` "Pre-land verification" (Plan 1 phase 5 steps (3)-(4))
- `docs/how-to/use-fast-test-feedback-commands.md` (8 mentions), `docs/reading-map.md:223`
- `packages/component-authority/model/components.yaml` (`test-tooling`, `coding-pack`, both created by Plan 2), `packages/component-authority/model/doors/parse-cli-arguments.yaml:23`
  (harden adds entries `packages/workflow/rust/src/propose/mod.rs` and `packages/git/rust/src/delete_guard.rs` after it;
  they stay)
- History paragraphs that stay as written: `docs/platform/git/spec.md:1503`, `docs/platform/run-supervisor/spec.md:406`

## Requirements
1. DoD (locked-law check): the L5 law text in `docs/platform/platform-foundations.md:221-236` does not name the script,
   so no superseding decision is needed. Edit the instruction source `core/instructions/definition-of-done.md` item 5:
   "its own tests plus the affected tests (`fgos coding test run --base <branch point>`) green". D-ADR0086's narrative
   (`docs/platform/run-supervisor/spec.md:407`) is history and stays; the dated decision entry below records the change.
2. `plan-contract.md:182`: "the project's affected-test command (`fgos coding test run --base <branch point>`, which
   reads the project's `verify.tests`)"; drop "in the fgOS repository".
3. `domains/coding/AGENTS.md` pre-land list: Plan 1's steps (3) code checks and (4) phase verify become one step
   "`fgos coding verify --base <target>` (runs the project's `verify.checks`: authority diff, fmt, citation drift,
   affected tests; writes evidence for the tree)"; keep Plan 1's plan-file step (`plan-contract-check.mjs --plan
   <dir> --base <target>` for a branch carrying `plan.md`), rebase, regenerate and closing-gate steps unchanged; step (6)
   "rerun" references the merged step.
4. `implement-item.md`, `coding-verification-discipline.md`, `verify-sync-and-gap.md`: the command text becomes
   `fgos coding test run`. No `fgos edit … --verify` example: harden (D-ADR0093, `f9f14f5709`) took the coding
   skills and task specs off the Work verbs; edit only the parenthesised command, keep the surrounding sentence.
   <!-- Updated: Validation Session 2 - f9f14f5709 is on the side branch only --> Find each mention by text, not by
   line: if main still carries the pre-`f9f14f5709` text (`:95`, `fgos edit "<item-id>" --verify "node scripts/test-affected.mjs run"`),
   replace the command inside that example instead.
5. How-to: rewrite the `test-affected` section as `fgos coding test plan|run|refresh|report` (same behaviour text, verb
   names, config keys `verify.tests.*`, "a project declares its runner"), add a short `fgos coding verify` section
   (what it runs, where evidence lives, what it refuses). Reading map line: the pack verbs, map path, recorder stays
   in `scripts/lib/test-dep-recorder.mjs`, runner `scripts/run-tests.mjs`.
6. Settled facts (claims) through `fgos doc locate "coding pack test selection and verify evidence"`: the verbs, the
   runner env protocol, evidence format and path, config keys; a decision-history entry (2026-12-15, owner decision
   option (a), this plan): what moved to Rust, what stays with the fgOS runner and why, evidence location (Q1 default).
   Expected holder: the coding-pack / component-authority area spec Plan 2 grew; the door decides.
7. Model: `test-tooling` loses `scripts/test-affected.mjs` and `scripts/lib/test-deps.mjs` from its paths and its
   mustNotOwn note says "test selection belongs to `coding-pack` (`fgos coding test`)"; `coding-pack` owns
   "test selection, verification and evidence" (paths already cover `domains/coding/rust/`);
   `parse-cli-arguments.yaml` drops the `scripts/test-affected.mjs` entry (three lines) if still present (harden phase
   5o, parked, closes the Node entries of this door and may have removed it).
8. `changelog.d/<name B>.md`: Changed: release checks, DoD and coding doctrine use `fgos coding test run` /
   `fgos coding verify`; Removed: `scripts/test-affected.mjs` (use `fgos coding test …`).
9. Regenerated in phase 13 (not here): `npm run build:skills` outputs (`AGENTS.md`, `.agents/skills/**`,
   `.claude/skills/**`, `plugins/fgOS/skills/**`, `.fgos/instructions/effective/rules.json`) and component views.

## Owned files
- Modify: `core/instructions/definition-of-done.md`, `core/skills/_shared/plan-contract.md`, `domains/coding/AGENTS.md`,
  `domains/coding/task-specs/implement-item.md`, `domains/coding/instructions/coding-verification-discipline.md`,
  `domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md`,
  `docs/how-to/use-fast-test-feedback-commands.md`, `docs/reading-map.md`, the spec the doc door names,
  `packages/component-authority/model/components.yaml`, `packages/component-authority/model/doors/parse-cli-arguments.yaml`
- Create: `changelog.d/<name B>.md`

## Verify (in phase 13)
```bash
npm run build:skills
fgos coding authority check --all
node scripts/run-tests.mjs test/architecture.test.mjs test/scripts/doc-health.test.mjs
```

## Done when
- No doctrine or doc outside history paragraphs names the Node selector; DoD names `fgos coding test run`.
