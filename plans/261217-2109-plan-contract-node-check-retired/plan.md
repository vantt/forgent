---
contract: plan-v1
title: "The Node plan contract check is gone: branch checks, skills and doctrine call the coding-pack verb"
status: draft
priority: P2
blockedBy:
  - 261217-2108-plan-contract-one-coding-verb
base: 073e5d617a2bf144f59cfc2d014b9940e3c87cbe
footprint:
  - plans/261217-2109-plan-contract-node-check-retired/**
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - test/githooks/plan-contract.test.mjs
  - test/e2e/root-file-guard-hook.test.mjs
  - test/suite-baseline.json
  - test/node-files-baseline.txt
  - .githooks/pre-commit
  - core/instructions/head-first-step-planner.md
  - core/instructions/ready-plan-runs-unattended.md
  - core/skills/_shared/plan-contract.md
  - domains/coding/AGENTS.md
  - domains/coding/skills/fgos-coding-planning/SKILL.md
  - packages/agent-start-context/goldens/opening/planner-task.txt
  - packages/component-authority/model/components.yaml
  - packages/supervision/rust/tests/portfolio_verdict.rs
  - apps/fgos/src/wiring/questions.rs
  - domains/coding/rust/src/host.rs
  - docs/platform/supervision/spec.md
  - docs/platform/resource-referee/spec.md
  - docs/platform/component-authority/spec.md
  - docs/platform/write-scope/spec.md
  - docs/platform/run-supervisor/spec.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/README.md
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - changelog.d/261217-2109-node-plan-check-removed.md
source:
  - p-swtkbr2abm
created: 2026-12-17
---

# The Node plan contract check is retired

The first plan, `261217-2108-plan-contract-one-coding-verb`, ships `fgos coding plan check` and the refusal at `ready`.
This one moves the callers and deletes the old script. They are apart because `verify.checks`, the skills and the
doctrine run the **activated** release: naming the verb before a release has it would fail every branch check on that
machine. The facts are in that plan's `reports/planner-261217-2108-facts.md`; the refresh at `073e5d617a` is in
`reports/planner-261218-1454-refresh-node-check-retired.md`.

## Outcome

- The plan contract has one check. `scripts/plan-contract-check.mjs`, its tests and the commit hook's step are deleted.
- `verify.checks` runs the verb first; a branch that changed no plan file pays only for a list of changed paths.
- Skills, doctrine and specs name the verb, so a planner in a head's cage can run it. The Node script cannot run there.

## Acceptance criteria

1. [core] `git grep -n 'plan-contract-check' -- . ':!plans' ':!docs/history' ':!CHANGELOG.md'` prints only dated
   decision-history lines of the specs.
2. [core] The first entry of `verify.checks` on main is `fgos coding plan check --diff {base}`.
   Check: `fgos config show --path verify.checks --json`.
3. [core] `fgos coding verify --base origin/main` records the plan check as passed for this branch, and a scratch branch
   with a broken plan stops at that check. Check: the two evidence files, cited in the closing report.
4. [core] Every behaviour of the two deleted test files is owned by a named Rust test or named as removed.
   Check: the table in the closing report.
5. [core] No new red against the branch point. Check: the closing gate under Host steps.

## Non-goals

- Any change to the rules or to the verb.
- A hook step that calls the verb. It would run on every commit, miss lands, rebases and merges, and repeat what
  `ready` and the branch check already do.
- Any other change to `verify.checks`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| nothing new; the script leaves `supervision` | `coding-pack` | survivor: coding-pack; retired: scripts/plan-contract-check.mjs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Move the callers, delete the script, land](phase-01-move-callers-delete-script.md) | - | `plans/261217-2109-plan-contract-node-check-retired/**`, `scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`, `test/githooks/plan-contract.test.mjs`, `test/e2e/root-file-guard-hook.test.mjs`, `test/suite-baseline.json`, `test/node-files-baseline.txt`, `.githooks/pre-commit`, `core/instructions/head-first-step-planner.md`, `core/instructions/ready-plan-runs-unattended.md`, `core/skills/_shared/plan-contract.md`, `domains/coding/AGENTS.md`, `domains/coding/skills/fgos-coding-planning/SKILL.md`, `packages/agent-start-context/goldens/opening/planner-task.txt`, `packages/component-authority/model/components.yaml`, `packages/supervision/rust/tests/portfolio_verdict.rs`, `apps/fgos/src/wiring/questions.rs`, `domains/coding/rust/src/host.rs`, `docs/platform/supervision/spec.md`, `docs/platform/resource-referee/spec.md`, `docs/platform/component-authority/spec.md`, `docs/platform/write-scope/spec.md`, `docs/platform/run-supervisor/spec.md`, `.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`, `.fgos/instructions/effective/rules.json`, `AGENTS.md`, `packages/git/contracts/mutation-census.v1.json`, `docs/platform/README.md`, `docs/platform/component-boundary.md`, `docs/platform/architecture-map.md`, `docs/platform/governance.md`, `docs/platform/system-overview/spec.md`, `changelog.d/261217-2109-node-plan-check-removed.md` | 1 | draft |

One phase: every edit names the same verb, and L10 wants the callers and the deletion in one change.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| confirm the activated release has the verb, on each machine that checks branches | `fgos coding plan check --all --json` | supervisor |
| add the check to the protected list | `fgos config set verify.checks '[{name: plan-contract, run: [fgos, coding, plan, check, --diff, "{base}"]}, {name: authority, run: [fgos, coding, authority, check, --diff, "{base}"]}, {name: fmt, run: [cargo, fmt, --all, --check]}, {name: citations, run: [node, scripts/check-decision-citation-drift.mjs]}, {name: tests, run: [fgos, coding, test, run, --base, "{base}"]}]' --reason "the plan contract check runs first on every branch that changes a plan"` | owner |
| land the config file | `fgos land --paths .fgos/config.yaml --message "chore(config): the branch checks run the plan contract check first"` | secretary |
| verify the committed branch | `fgos coding verify --base origin/main` | lead |
| closing gate on the plan's own change | `fgos release check --worktree <plan worktree>` | lead |
| land the branch | `fgos land plan-contract-node-check-retired/plan` | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| one new entry in the protected config path `verify` (`verify.checks`) | q-nrnkovedlj |

### Split

One step: callers and deletion land together, after the release that makes the verb available. Reverse path: revert the
land, and the owner removes the one config entry.

## Owner questions

- q-nrnkovedlj: After the next release, will you add the plan check to this repo's pre-land checks?

The plan stays `draft` until it is answered and the release with the verb is active. The secretary sets it `ready`.

## Risks and rollback

- **A machine still runs an older release.** Its branch checks would fail with `pack-verb-unknown`. The first host step
  covers it, and nothing after it starts before it passes on every machine.
- **`verify.checks` changed in the meantime.** The argv above states the whole list as it was on 2026-12-17; re-read it
  with `fgos config show --path verify.checks --json` before running.
- **If the owner chooses B**, drop criteria 2 and 3 and the two config steps; the rest is unchanged.
- **Rollback:** revert the land.
