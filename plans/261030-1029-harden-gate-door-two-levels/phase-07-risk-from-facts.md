# Phase 7: Risk from facts; `riskPaths`; the Iron Law on the same facts; the keyword list leaves every gate

Decision 55 (4a), Q2 (a), Q4 (a). Runs beside phases 5 and 6 (disjoint files). The RUL35 supersede text and its
minted id are written in phase 12; both are on the branch before land.

## Inputs (read first)

- `plan.md` Owner answers (Q2, Q4); `packages/human-gate/rust/src/{decide.rs, risk.rs, subject.rs}` (phases 2-4).
- `src/evolve/iron-law.mjs` (`MODULE_RULES`, the keyword loop, `classifyIronLaw`), `src/runner/iron-law-gate.mjs`
  (`ironLawDiffOpts`, `ironLawForItem`, `ironLawRefusal`), and every reader of `matchedFlags`/`matchedModules`:
  `src/verbs/merge/iron-law-level.mjs`, `src/verbs/merge/approve.mjs` (the refusal text), `src/verbs/merge/sync-root.mjs`
  (the refusal text); `src/verbs/merge/merge.mjs` reads only `.required` (unchanged).
- `src/runner/prompt-templates/worker-prompt-skill-pointer.txt` (a worker runs `classifyIronLaw` with its item's
  description) and `test/runner/prompt-templates.test.mjs`.
- `src/intake/classify.mjs` and `src/intake/risk-keywords.mjs`; `test/intake/classify.test.mjs`.
- Config door: `core/config-standard/<section>.yaml`, `core/config-schema/<section>.schema.yaml`,
  `packages/config/rust/src/bundle.rs` (the two section lists), `packages/config/contracts/fixtures/` (every fixture
  that enumerates sections: `rg -l gateBypass packages/config`), `docs/platform/config/spec.md` sections 3 and 7
  (`$id`, `owner:` comment, descriptions, unknown keys warn `config-unknown-key`, they do not refuse).

## Footprint

Create: `core/config-standard/riskPaths.yaml`, `core/config-schema/riskPaths.schema.yaml`,
`packages/human-gate/rust/tests/facts.rs`.
Modify: `packages/human-gate/rust/src/decide.rs`, `packages/human-gate/rust/tests/decide.rs`,
`packages/human-gate/rust/tests/risk.rs`, `packages/config/rust/src/bundle.rs`, `packages/config/rust/tests/` and
`packages/config/contracts/fixtures/` (the section lists and goldens only), `.fgos/config.yaml`,
`src/runner/iron-law-gate.mjs`, `src/runner/prompt-templates/worker-prompt-skill-pointer.txt`,
`src/verbs/merge/iron-law-level.mjs`, `src/verbs/merge/approve.mjs` and `src/verbs/merge/sync-root.mjs` (the
Iron Law refusal text only), `src/intake/classify.mjs`, `packages/component-authority/model/components.yaml`,
`test/node-files-baseline.txt`, `test/runner/prompt-templates.test.mjs`, `test/intake/classify.test.mjs`,
`test/cli/fgos-iron-law-gate.test.mjs`, `test/direct/fgos-merge.test.mjs`, `test/direct/merge-gate.test.mjs`,
`test/cli/fgos-approve.test.mjs`, `test/e2e/self-improve-loop.test.mjs`.
Delete: `src/evolve/iron-law.mjs`, `test/evolve/iron-law.test.mjs`, `src/intake/risk-keywords.mjs`.

## Requirements

1. **One path-class table.** Config section `riskPaths` (owner: human-gate): `classes: [{name, risk: high|medium,
   ironLaw: bool, patterns: [glob]}]`, project over global through the config door; no second reader. Bundled
   standard per Q4 (a): `migrations` (`**/migrations/**`, `**/*.sql`), `ci` (`.github/workflows/**`), `secrets`
   (`**/.env*`, `**/*secret*`, `**/*.pem`, `**/*.key`), all `high`, `ironLaw: false`. This repository's
   `.fgos/config.yaml` adds fgOS's rows: today's `MODULE_RULES` verbatim (`ironLaw: true`, `high`), the Git, lock and
   Event Store cores (`packages/git/**`, `packages/holder-lock/**`, `packages/event-store/**`), the human-gate
   crate, public contracts (`packages/*/contracts/**`) and the config schema (`core/config-schema/**`), `high`,
   `ironLaw: false` unless `MODULE_RULES` already covered them. `src/evolve/` rows are dropped with the directory.
2. **Facts in `decide`.** Risk class of a subject: `high` when any written or deleted path is in a `high` class, when
   it deletes tracked files (merge facts), or when `outsideReach` is not empty; `medium` when a path is in a `medium`
   class; else `low`. `auto` only when the class is `low`, the size is covered by the bypass level, no open items,
   and the self-reported cost is `REVERSIBLE`. `raise: [reason]` (the agent's own judgment, the plan's blast radius,
   an impact-analysis caller count) can only turn `auto` into `ask`. `deny` only when facts cannot be read, with the
   named cause; never `auto` on missing facts. `decide_v0`'s keyword floor and its keyword table are deleted.
3. **Hint, never a block.** `subject.hint` is copied into the question for the human; no code matches words in it.
4. **Iron Law on the same facts.** `ironLawForItem` calls `gateRisk(filesChanged)` (the Node adapter) and is
   required when any changed path is in a class with `ironLaw: true`. Result fields become `{required,
   matchedClasses, matchedPaths}`; every reader moves in this phase; the description input goes. `ironLaw.level`
   (RUL64) and `--acknowledge-iron-law` are unchanged. The worker prompt runs `fgos gate risk --paths -` on its
   changed files instead of importing `src/evolve/iron-law.mjs`, and says what to do when its sandbox has no `fgos`:
   compare the changed files with the `riskPaths.classes` patterns marked `ironLaw: true` in `.fgos/config.yaml`.
   The runner's own check at the trunk boundary (`ironLawForItem` in `approve`) stays the enforcing one.
5. **Keyword list leaves the gates (Q2 (a)).** `HEAVY_KEYWORDS` and `matchesKeyword` move into
   `src/intake/classify.mjs` as its private size hint; `src/intake/risk-keywords.mjs` is deleted; the model rows and
   baseline lines of the two deleted Node files go.
6. **Config registration** through the existing door only (standard, schema, bundle list); doctor coverage through
   `fgos config check`, no new doctor row.

## Steps

1. Measure the rollback case: with the activated release (`fgos config check` on a scratch project whose config
   holds a `riskPaths` section) record whether it warns or refuses, in `reports/phase-07-config-rollback.md`. A
   refusal makes the rollback step below mandatory and is named in phase 13's report.
2. Schema, standard, bundle, fixtures; this repository's rows.
3. Facts policy in `decide.rs`; delete the floor; `tests/facts.rs`; trim `tests/decide.rs` to what still exists.
4. Iron Law onto `gate risk`; move every reader; worker prompt; delete `src/evolve/iron-law.mjs`.
5. Q2 (a) in `classify.mjs`; delete `risk-keywords.mjs`; model rows and baseline lines;
   `fgos authority check --diff 74d843425c`.

## Tests

| Retired | Now owned by |
|---|---|
| keyword-floor rows of `packages/human-gate/rust/tests/decide.rs` (phase 2) | `tests/facts.rs` (class from paths, deletions, reach, size; raise-only; deny on missing facts) |
| `test/evolve/iron-law.test.mjs` (whole file) | path cases: `packages/human-gate/rust/tests/risk.rs` (classes with `ironLaw`), including one case that reads this repository's `.fgos/config.yaml` and asserts every former `MODULE_RULES` path still matches an `ironLaw: true` class; keyword cases: behaviour removed; the `classify` regression cases move to `test/intake/classify.test.mjs` |
| `matchedFlags` assertions in `test/cli/fgos-iron-law-gate.test.mjs`, `test/direct/fgos-merge.test.mjs`, `test/direct/merge-gate.test.mjs`, `test/cli/fgos-approve.test.mjs`, `test/e2e/self-improve-loop.test.mjs` | the same tests assert `matchedClasses`; the e2e's "keyword in description makes the Iron Law required" case becomes "a change under an `ironLaw` class path"; no case added |

## Verify

```bash
cargo test -p fgos-human-gate
cargo test -p fgos-config
cargo clippy -p fgos-human-gate -p fgos-config -- -D warnings
node scripts/run-tests.mjs test/cli/fgos-iron-law-gate.test.mjs test/direct/fgos-merge.test.mjs test/direct/merge-gate.test.mjs test/cli/fgos-approve.test.mjs test/e2e/self-improve-loop.test.mjs test/runner/prompt-templates.test.mjs test/intake/classify.test.mjs test/config/config-door.test.mjs test/architecture.test.mjs
npm run fgos:dev -- config check
npm run fgos:dev -- config explain riskPaths.classes
rg -n "HEAVY_KEYWORDS|matchesKeyword|risk-keywords|matchedFlags|classifyIronLaw" src bin
```

Pass: green; `config check` reports no problem; the `rg` prints only `src/intake/classify.mjs`.

While the `human-gate` declare is still pending (phase 1 step), the only finding `fgos authority check --diff`
may report is that `packages/human-gate/**` and `apps/fgos/src/wiring/human_gate.rs` have no owner; record it in
the phase commit message. Phase 13 runs the declare first and then requires a clean check.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| A risky change described in words but touching no listed path passes | M x M | Deletions, reach and size still ask; the merge check on the real diff is mandatory (phase 9); the agent can raise |
| Other projects get no path risk until they add rows | M x M | Q4 standard rows; the changelog fragment says how to add rows |
| The Iron Law stops firing on fgOS's own source if this repo's rows are wrong | L x H | Rows are a verbatim move of `MODULE_RULES`; the `risk.rs` case reads the real config |
| The previous release refuses `riskPaths` on rollback | L x H | Step 1 measures it; rollback below |

## Rollback

`git revert` of the phase commit. If step 1 found a refusal, remove `riskPaths` from `.fgos/config.yaml` and from
any project or global config (`fgos config unset riskPaths`) before re-activating the previous release.

## Deviations (implementation, 2026-12-14)

- **Shape of `riskPaths.classes`: a map keyed by class name, not a list.** `classes: {<name>: {risk, ironLaw,
  patterns}}` with `x-fgos-merge: deep`. A config list does not merge across levels (config spec section 3: the
  highest level supplies the whole list), so a project adding its own rows as a list would silently drop the bundled
  Q4 (a) rows. As a map, a project adds or changes one class by name and switches a standard class off with `null`,
  the spec's own rule for catalogs (section 7). `PathClass.name` is filled from the key; the field the phase 4 code
  called `paths` is `patterns`, as this phase names it. `apps/fgos/tests/human_gate_verb.rs` (phase 4's fixture) moves
  to the map form.
- **Step 1 measured: the previous release warns, it does not refuse** (`reports/phase-07-config-rollback.md`). The
  rollback step that removes `riskPaths` first is not mandatory.
- **This repository's rows.** `.fgos/config.yaml` (present and tracked in this linked worktree) adds `iron-law`
  (`MODULE_RULES` verbatim as globs, minus `src/evolve/` and `src/intake/risk-keywords.mjs`, deleted here), `cores`,
  `human-gate`, `contracts` and `config-schema`, all `high`; only `iron-law` has `ironLaw: true`. Doc lines rendered
  by `fgos config refresh-docs`; `fgos config check` reports no `riskPaths` finding.
- **`decide` gains a third verdict, `deny`**, for facts that cannot be read (`work-facts-missing`); before, that case
  asked. `tests/require.rs`'s fixed policy matches the new arm (one line, outside the listed footprint).
- **The plan gate's writes include its children's footprints.** The keyword haystack read child footprints as words;
  they are now facts: `subject::child_footprints` (replaces `ChildSpec`) feeds `facts.writes` in the host's `check`.
  `WorkFacts` loses `title` and `description` (no code reads words), so `subject.hint` carries nothing to copy into a
  question; requirement 3 holds by construction (no word matcher remains in the crate).
- **Merge and Workflow-step subjects still answer `ask` (`kind-always-asks`)** from `decide`; their consent is
  phases 6 and 9.
- **Iron Law result and wording.** `ironLawForItem` answers `{filesChanged, required, matchedClasses, matchedPaths}`;
  a new `ironLawMatches` in `src/runner/iron-law-gate.mjs` words the match once for the refusal, the warn line of
  `approve` and `sync-root`, and both decision records of `iron-law-level.mjs` (before, the same template was copied
  five times). An empty diff answers `required: false` without spawning the host.
- **Iron Law fixtures.** The tests that exercise the law declare `src/runner/**` as an `ironLaw: true` class
  (`declareIronLawPaths` in `test/cli/helpers/fgos-cli-harness.mjs`, called by `makeRunnerProposedItemTouching` and
  the sync-root cases); the e2e declares the worker's output path `fixed.txt`. No case added.
- **Skill prose.** `domains/coding/skills/fgos-coding-implement/references/verify-commit-and-iron-law.md` ran
  `classifyIronLaw` from the deleted file; it now runs `ironLawForItem` (copies regenerated by `npm run build:skills`).
  `core/skills/fgos-fanout/SKILL.md` and `core/task-specs/fgos-fanout.md` still cite `HEAVY_KEYWORDS`: phase 9's
  footprint.
- **Changelog.** The fragment is `changelog.d/261214-human-gate-door.md`, the one file phase 12 names; this phase
  writes its `riskPaths` and Iron Law bullets and phase 12 grows it.
- **Authority check.** `fgos authority check --diff 74d843425c` reports one new finding of this phase:
  `[hexagon/port-wiring] src/runner/iron-law-gate.mjs (use-case) -> src/native/human-gate-door.mjs (infra)`, the
  same shape as phase 6's `src/workflow/case-verbs.mjs -> src/native/human-gate-door.mjs`. Reclassifying
  `iron-law-gate.mjs` as infra moves the finding to its three callers and needs an exception naming a backlog row,
  which this run may not open. Phase 13 resolves both together (a port for the gate door on the Node side, or an
  exception with a backlog row).
- **Mutation census** (`packages/git/contracts/mutation-census.v1.json`) is not regenerated: it was already stale at
  phase 5 (the release build writes it), and regenerating it now would record phase 6's in-progress files.
