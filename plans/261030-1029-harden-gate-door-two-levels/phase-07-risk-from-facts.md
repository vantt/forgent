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
