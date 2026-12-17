# Phase 13 — Integration B: switch callers, prove, land

> Re-plan 261217 (step B): regenerate folded into phase 12; doc-health fix in 48e98d0753; release check is the landing session's host step (main's recipe still names the deleted script until B lands). Evidence in the closing report, step B section.

Wave 4. Depends on phase 10 (step A landed, its release activated, A2 landed), phases 11 and 12. Owner: the lead.

## Steps
1. Branch `plan/coding-pack-test-and-verify-b` from `origin/main` (post-A). Merge phases 11 and 12 (rebase first;
   `.fgos/config.yaml` and `components.yaml` re-applied by hand if Plans 1/2 or other work touched them since).
2. Regenerate (`verify.regenerate.run` as main declares it; see phase 10 step 6), commit the changes (skills,
   AGENTS.md, rules.json, census, views). The census (`packages/git/contracts/mutation-census.v1.json`) drops its
   `scripts/test-affected.mjs` and `scripts/lib/test-deps.mjs` entries here; the AC5 sweep runs after this step.
3. Old-path sweep (AC5):
   ```bash
   git grep -nE "test-affected\.mjs|lib/test-deps\.mjs|runAffected" -- . ':!plans' ':!CHANGELOG.md'
   # allowed hits only: docs/platform/git/spec.md (history), docs/platform/run-supervisor/spec.md (history)
   ```
4. Prove on the activated A release (it has the verbs and keys; config values come from this worktree / main after land):
   ```bash
   fgos coding test plan --base <branch point>                   # Node tests selected through verify.tests
   fgos coding test run --base <branch point>                    # AC8 affected tests green (moved proofs included)
   node scripts/run-tests.mjs test/scripts/test-dep-recorder.test.mjs test/scripts/run-tests.test.mjs
   fgos release check --worktree <integration worktree>
   fgos config doctor
   ```
   <!-- Updated: Validation Session 1 - release check reads main's recipe -->
   <!-- Updated: Rebase on harden-next-round 2026-12-15 --> Re-read on the harden end state: unchanged behaviour, lines
   moved (`CheckPorts` impl `head_request.rs:4122-4140`, `ReleasePorts::recipe` `:4142-4145`, check checkout `:4054`).
   `release check --worktree` reads the recipe from the project root (`head_request.rs` `recipe()` →
   `config show --path release` at the main checkout) and runs it in a checkout of this branch's tip. Until B lands,
   main's recipe still names `node scripts/test-affected.mjs`, which B deletes: those two entries are the **one expected
   red** of this gate (same pattern as Plan 2 Q4). Prove their replacement instead in the integration worktree:
   `env -u FGOS_STATE_ROOT fgos coding test run --only node` and `… --only rust` with **no** `--base`, exactly as the
   check door runs them (it passes no `FGOS_RELEASE_BASE`, `head_request.rs:4137-4139` on harden, an empty env list; the base defaults to `main`) <!-- Updated: Red Team 2026-12-15 -->,
   and record both exits in the closing note. Every other recipe entry must be green.
5. Pre-land verification by the new doctrine on this branch: `fgos coding verify --base origin/main` (main holds
   `verify.checks` and `verify.tests` since A2) — must pass and write evidence.
6. Land B (`fgos land plan/coding-pack-test-and-verify-b`). After land: `fgos coding verify --base HEAD~1` on a clean
   checkout of main answers and writes evidence; `fgos release run` passes its two `fgos coding test run` checks
   (AC9 live proof, one follow-up line if not run now). Run `fgos coding verify --base HEAD~1` once from a confined
   write seat as well; if the cage refuses the evidence write, record a follow-up row (plan.md Risks).
7. Cleanup: the land door removes landed worktrees; the lead lists superseded phase worktrees for
   `fgos worktree remove --delivered-to main`. Follow-ups recorded in the closing note: land evidence check (Plan 1
   AC9 + this AC10), trunk verifier `p-ch3ylgdvwj` reads the evidence.

## Owned files
- merge resolutions, regenerated outputs, closing note `reports/closing-<date>.md`

## Done when
- AC5 sweep clean; release check green on the new checks; step B landed.
