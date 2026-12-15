# Phase 5a: Skills, docs and CI off the Work verbs

Parked: the gate door plan rewrites the same skill and task-spec lines (its phases 2, 9, 10); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (decision record and callers). Size: 1.5 agent session(s). Depends on: 0. Wave 2.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §0, §4 T7A-1
- reports/phase-00-inventory-t7-runner.md §0
- `reports/phase-00-recount.md` §6 D-R2, D-R3, §7 Q-B

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `core/skills/fgos-routing/`
- `core/skills/fgos-clarifying/`
- `core/skills/_shared/write-door.md`
- `core/skills/_shared/catchup-self-recovery.md`
- `core/task-specs/`
- `domains/coding/skills/`
- `domains/coding/task-specs/`
- `docs/how-to/measure-a-real-case.md`
- `scripts/ci-external-consumer.sh`
- `scripts/ci-external-consumer.ps1`
- `scripts/herdr-cockpit-notify.mjs`
- `test/skills/`
- `docs/platform/work-state/spec.md`
- `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`
- `scripts/git/p-release-checks.sh`
- `scripts/test-proof-inventory.mjs`
- `scripts/measure-verify-cost.mjs`
- `core/skills/fgos-run/`
- `core/skills/fgos-secretary/`
- `core/skills/fgos-lock-fence/`
- `core/skills/fgos-cook/`
- `core/skills/_shared/coding-worker-contract.md`
- `core/skills/_shared/owner-communication.md`
- `core/skills/_shared/citation-format.md`
- `scripts/check-decision-codes.baseline.json`
- `scripts/check-decision-citation-drift.baseline.json`

## Steps

1. Mint a decision id; record decision 78 = delete Work (D-R2) and the absorption of set B phase 8–9, set C phase 7 deletions (D-R3) in `docs/platform/work-state/spec.md` decision history. Tell the secretary in the branch hand-off (no supervisor raise).
2. Rewrite every command line in `core/skills` and `domains/coding` skills and task specs that calls a Work verb onto the native door that does the job (`backlog`, `questions`, `workflow`, `land`), per Q-B default (a); retire `fgos-coding-driving` only. Leave `core/skills/fgos-fanout/` (a gate plan file) to 5d.
3. Repoint `docs/how-to/measure-a-real-case.md`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, the CI external-consumer scripts, `scripts/herdr-cockpit-notify.mjs`, `scripts/git/p-release-checks.sh`, `scripts/test-proof-inventory.mjs`, `scripts/measure-verify-cost.mjs`; `core/skills/{fgos-run,fgos-secretary,fgos-lock-fence,fgos-cook}` and `core/skills/_shared/{coding-worker-contract,owner-communication,citation-format}.md`. `.githooks/pre-commit` is 5o's. Regenerate `scripts/check-decision-*.baseline.json` if their check asks.
4. Retire skill tests that pinned removed text (behaviour removed).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm run build:skills`
- run-one the `test/skills/` files touched
- `rg -n "fgos (add|submit|discover|plan|move|edit|ask|answer|handoff|handoff-return|decision|report|list|show|ready|graph|stale|triage|rollup|schedule|cleanup|conflicts|take|pick|return|approve|merge|sync-root)([[:space:]]|$|`)" core domains docs/how-to` prints only lines in `core/skills/fgos-fanout/` and `core/task-specs/fgos-fanout.md` (5d)

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.

## Hand-written plugin skills (recorded 2026-12-15)

`plugins/fgOS/skills/` holds hand-written wrappers next to the mirrored `fgos-*` dev-skills; the mirror (`npm run
build:skills`) never writes or removes them. Each only wraps Work verbs, so each is deleted by the phase that deletes
its verbs, not here (the phase files and `plan.md` footprints now name them):

| Plugin skills | Verbs they wrap | Deleted in |
|---|---|---|
| `deliver`, `pick`, `return`, `terminal`, `terminal-close` | `pick`, `take`, `return` (and `review`, `reject`, `approve`) | 5d |
| `approve`, `merge-list`, `merge-loop`, `merge-next` | `approve`, `sync-root`, `merge` | 5f |
| `submit`, `discover`, `discover-loop`, `discover-next`, `plan`, `plan-loop`, `plan-next`, `coding-shape-distill` | `submit`, `discover`, `plan` (and `decision`) | 5g |
| `ask`, `answer`, `move`, `cleanup-loop`, `cleanup-next`, `retro-loop`, `retro-next` | `ask`, `answer`, `move`, `cleanup`, `retrospective` | 5h |
| `list`, `show`, `ready`, `graph`, `stale`, `triage`, `rollup`, `conflicts`, `goal` | the read verbs; `fgos goal` is already gone | 5i |

Kept: `coding-shape` (wraps `fgos-coding-shaping`, no Work verb) and `metrics` (`fgos metrics`, native).

## Close (2026-12-15)

Status: done.

- Step 1 and 3: commits `8f21b7efe7`, `c7a056add5`. Step 2 and 4: the closing commit of this phase.
- Remaining lines of the verify grep, all owned by a later phase: `core/skills/fgos-fanout/` and
  `core/task-specs/fgos-fanout.md` (5d); `core/skills/_shared/catchup-self-recovery.md` (`fgos decision`, `fgos move`;
  goes with `catchup`, 5e) and `core/skills/_shared/write-door.md` (`fgos submit`; 5g), kept as session 1 decided;
  `docs/how-to/install-fgos-in-a-project-and-use-doctor.md` rows `work-recorded-conflicts` and `root-drift` (the doctor
  how-to and those rows go in 5i).
- Mapping used for every rewrite: an item has no claim of its own (the claim is `fgos backlog claim plan:<dir>` or
  `discussion:<ds-id>`); a stage skill never moves a stage, it writes its verdict into the artifact it owns
  (`CONTEXT.md`, `plan.md`) and returns it, through `fgos workflow answer <runId> --step <step>` when the item runs as a
  Workflow case; a park is `fgos questions ask` plus `fgos backlog set <id> --status awaiting-human --waiting-on <q-id>`;
  a hand-back is `fgos land <branch> --test ...` then `fgos backlog set <id> --status delivered`; children are
  `fgos backlog add` plus `fgos backlog link --parent`; size, rigor, kind, risk, verify and footprint are written in the
  artifact, no longer item facts; role-graph handoffs are gone (a helper is a subagent or `fgos run`).
- `fgos-coding-driving` retired (its source, the `.agents`, `.claude` and plugin renders); `fgos-routing` and
  `fgos-clarifying` read the domain's workflow and `domains/` instead of `src/state/domain-registry.mjs`.
- Tests: `test/skills/fgos-coding-exploring-root-fix.test.mjs` retired (it pinned the removed `fgos add` example; the
  row input it now shows is owned by `apps/fgos/tests/backlog_add.rs`); `test/setup/skill-wrappers.test.mjs` discovers
  `fgos-coding-implement` as its domain skill instead of the retired one (same behaviour); the clarifying vocabulary
  test in `test/state/domain-registry.test.mjs` checks that both texts name `domains/` instead of the Node function
  (its check that every named domain is in the vocabulary is unchanged).
- Outside the listed footprint, each a direct consequence of the retirement: `core/agents/fgos-placeholder.yaml`, its
  render `.claude/agents/fgos-placeholder.md` and golden `packages/agent-start-context/goldens/agent-file/fgos-placeholder.md`
  drop the retired skill; `domains/coding/observe/README.md` says `fgos.plan.scope.checked` has no producer now;
  `test/setup/skill-wrappers.test.mjs`, `test/state/domain-registry.test.mjs` and `test/suite-baseline.json` as above.
- Not 5a's red, left as found: `node scripts/doc-health.mjs` has 12 dead-reference findings in `docs/platform/`
  (distillery, event-store, workflow, runner contract, session-host specs) from the earlier branch commits
  `9322342ad6`, `b06caf4938` and `39e0dc3db9`; `test/e2e/fixture-marketing-domain.test.mjs` fails on the already-deleted
  `compound` verb.
