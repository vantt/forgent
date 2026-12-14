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
