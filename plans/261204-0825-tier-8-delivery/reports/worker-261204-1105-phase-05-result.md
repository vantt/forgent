# Phase 5 worker report — runner small defects

Brief: `plans/261204-0825-tier-8-delivery/phase-05-runner-small-defects.md`.
Plan criterion: `plan.md` Outcome 5 / acceptance criterion 6.

## What changed

### `src/runner/work-compat.mjs`

1. **A step with no skill refuses by name.** `buildPrompt` no longer renders
   `.claude/skills/null/SKILL.md`. A new private helper `skillPathForStep(domain, domainObj, step, kind)`
   asks `skillForStep` for the step's skill and throws `RunnerConfigError`
   naming the domain, the step and the kind:

   ```
   buildPrompt: domain "coding" declares no skill for step "assembling" (kind undefined),
   so the worker prompt has no skill to point at.
   ```

   The refusal is the *template's* own need, not a demand every prompt makes: the pointer is resolved
   only when the selected template declares `{skillPath}` (`loadTemplate(templateName).includes(...)`).
   `worker-prompt-skill-pointer.txt` and `worker-prompt-discovery.txt` ask for it;
   `worker-prompt-default.txt` does not, and a domain that lands on the default template still renders.

2. **The coding execute check reads the registry, not a literal.** At the old
   `work-compat.mjs:45`, `stageSkill === 'fgos-coding-implement'` becomes

   ```js
   const executeSkill = skillForStep(domainObj, executeStep, work?.kind);
   const isCodingExecute = domain === DEFAULT_DOMAIN
     && (targetStep === executeStep || (executeSkill !== null && stageSkill === executeSkill));
   ```

   The comparison is null-guarded, so an execute step that declares no skill cannot make two nulls
   compare equal. Coding's result is unchanged (`executing` → `fgos-coding-implement`, `code:implement`),
   and a Workflow that renames its execute skill now carries the capability with it. Reused, not
   re-implemented: the already-imported `skillForStep` / `stepForPhase` / `DEFAULT_DOMAIN` from
   `src/state/domain-registry.mjs`, and the already-exported `loadTemplate` from `./prompt-templates.mjs`.

   `rg -n "'fgos-coding-implement'" src/runner/work-compat.mjs` → no match (exit 1);
   `rg -n "fgos-coding" src/runner/work-compat.mjs` → no match either (the module names no coding skill
   at all now).

### `test/runner/work-unit-for.test.mjs`

Four new tests, in the file that already owns `buildPrompt`:

- `a step whose Workflow declares no skill refuses by name instead of pointing at skills/null` —
  coding + `workflowStep: 'assembling'` (a step the coding Workflow exists for but gives no skill);
  asserts `RunnerConfigError`, `domain "coding"`, `step "assembling"`, `kind undefined`, and
  `doesNotMatch(/skills\/null/)`.
- `a Workflow step that declares no skill still renders the template that asks for none` —
  `domain: 'synthetic'` (default template), renders and names no `skills/null`.
- `the coding execute capability follows the skill its Workflow declares for the execute step` —
  derives `executeStep`/`executeSkill` from the registry and checks `preferred === 'code:implement'`
  both by step id and by the Workflow's execute skill as `executorId`; also checks that the same
  skill named as another step's executor does not reach the capability; and pins the invariant with
  a source read: `doesNotMatch(source, /['"`]fgos-coding-/)`.
- `a non-execute step never claims the coding execute capability` — `planning` + `fgos-coding-planning`,
  and the `synthetic` domain, both stay at `preferred: null`.

The last two reuse the pre-existing guard idea at the same file's `doesNotMatch` for
`['"\`]fgos-coding-` — extended to the newly registry-driven call path rather than duplicated elsewhere.

### `docs/platform/runner/subcomponents/h-2e032393add1/spec.md`

`## Open Gaps` loses the two entries DF5 names as settled:

- the trunk-branch name gap ("không còn hardcode literal `"main"`") — settled by `detectTrunk(repoRoot)`
  at `src/runner/worktree.mjs:198`, which the runner spec already records;
- the struck-through `return` / `branchHeadAtTake` gap for a first `pick` — closed 2026-07-28 in code
  (`src/runner/claim-port.mjs:128-145`) and written as closed in its own text.

Both were already true statements about the code; leaving them listed as open made the gap list lie
about the tree. Nothing was struck through or softened: they are removed, and the remaining gaps are
untouched.

### `docs/platform/runner/spec.md`

Frontmatter `updated: 2026-10-16` → `2026-12-04`, and `coverage: source-unverified` → `coverage: partial`:
"what was checked" is a bounded refresh of this phase's slice, not a full source re-verification.
`source-unverified` was a one-off value used by this file alone; `partial` is the value the other
platform specs already carry for the same meaning. No doc-health rule validates `coverage`
(`scripts/doc-health.mjs`, `docs/platform/governance.md`), so this is a convention choice, stated here.

## Test evidence

All runs are `node scripts/run-tests.mjs <files>` (the working-tree test door in this worktree; a bare
`node --test <files>` cannot stage the native addon/host here and fails at setup).

| Command | Result |
| --- | --- |
| `test/runner/work-unit-for.test.mjs` | 30 pass, 0 fail |
| `test/runner/prompt-templates.test.mjs` | 12 pass, 0 fail |
| `test/runner/dispatch.test.mjs` | 7 pass, 0 fail |
| `test/runner/dispatch-production-call-sites.test.mjs` + `dispatch.test.mjs` | 8 pass, 0 fail |
| `test/runner/work-unit-for.test.mjs` + `prompt-templates` + `dispatch` + `dispatch-production-call-sites` | 50 pass, 0 fail |
| `test/scripts/doc-health.test.mjs` (incl. `live self-check: every repository platform doc passes every doc-health rule`) | 12 pass, 0 fail |
| the brief's pair: `test/runner/work-unit-for.test.mjs` + `test/runner/spawn-worker.test.mjs` | 32 pass, 16 fail — see below |

The four new tests pass individually and in the file; the docs pass the live doc-health self-check.

### The 16 `spawn-worker` failures are the host sandbox, not this phase

Every failure is the same refusal:

```
Error [RunnerConfigError]: required confinement refused: confinement probes failed:
  run-output-writable (failed to write run-output: bwrap: No permissions to create a new namespace,
  likely because the kernel does not allow non-privileged user namespaces ...)
```

This host is Ubuntu 26.04.1, kernel `7.0.0-38-generic`, with
`kernel.apparmor_restrict_unprivileged_userns = 1` and `sudo` blocked by no-new-privileges, so `bwrap`
cannot create the user namespace the confinement probes need. `spawn-worker.test.mjs` spawns real
workers through the Rust host and therefore cannot run here at all.

Proven independent of this phase: restoring `src/runner/work-compat.mjs` to `HEAD`
(`git show HEAD:src/runner/work-compat.mjs`) and re-running the same file gives the identical
2 pass / 16 fail. The prior tier-6 report
(`plans/261204-0149-tier-6-workflow/reports/phase-02-report.md`) records the same `bwrap` limitation.
The two tests that do pass are the two that never start a worker.

Criterion 6's three clauses: the refusal-by-name test and the registry-driven-capability test are in
`test/runner/work-unit-for.test.mjs` and pass; `rg -n "'fgos-coding-implement'" src/runner/work-compat.mjs`
finds nothing (exit 1); the brief's `node --test` pair cannot be green on this host for the sandbox
reason above, and this report records that as the gap rather than claiming a green run.

## Left open (out of this phase's write scope)

- `docs/platform/runner/spec.md` line 94 (Data Dictionary #11) still names `skillForStage`, a function
  the registry no longer exports (`skillForStep` replaced it). Same doc, next holder edit.
- `docs/platform/runner/spec.md:180` still describes `buildPrompt` as building 5 fixed sections and says
  nothing about the skill-pointer refusal added here. The behaviour is proven by the test; the spec line
  is a one-line follow-up.
- `Last reviewed: No current review date recorded; retained source dates are historical` remains in both
  touched specs. That line is repo-wide (199 platform docs carry it) and not this phase's to move.

## Files written

- `src/runner/work-compat.mjs`
- `test/runner/work-unit-for.test.mjs`
- `docs/platform/runner/subcomponents/h-2e032393add1/spec.md`
- `docs/platform/runner/spec.md`
- `plans/261204-0825-tier-8-delivery/reports/worker-261204-1105-phase-05-result.md` (this report)

No `git add`, no `git commit`, no other path touched.
