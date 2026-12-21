---
contract: plan-v1
title: "Config standard content checks: judge six Node tests that read core/config-standard through the host and give each a content test beside golden_standard.rs"
lane: fast
status: withdrawn
priority: P3
blockedBy: []
base: 0be9e00aba4b14729a06352db644c5cbf7b999c5
host: fg-server2-jdp2bv
lead: head:lead-forgent-261220-1505-fast-p-37ef6
source:
  - p-e3tmgbbeuw
footprint:
  - plans/261220-1505-fast-p-e3tmgbbeuw/**
  - packages/config/rust/tests/golden_standard.rs
  - test/runner/dispatch.test.mjs
  - test/runner/herdr-claude-invocations.test.mjs
  - test/runner/herdr-provider-invocations.test.mjs
  - test/runner/execution/committed-config-login-stores.test.mjs
  - test/setup/capability-catalog-doctrine.test.mjs
created: 2026-12-20
---

# Config standard content checks: judge six Node tests that read core/config-standard through the host and give each a content test beside golden_standard.rs

## Outcome

The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 5) found that test/runner/dispatch.test.mjs, herdr-claude-invocations, herdr-provider-invocations, committed-config-login-stores, test/setup/capability-catalog-doctrine.test.mjs and test/docs/run-doors-doctrine.test.mjs use the host only as a reader (config show, composed start context). What they check is content of core/config-standard/runner.yaml and the composed doctrine, not a host behaviour, so a port of host behaviour does not fit them.

## Acceptance criteria

1. [core] Each of the six files is either kept with a stated reason or replaced by a content test next to golden_standard.rs, and the commit says which. run-doors-doctrine is judged together with the other five although the table marks it NODE-ONLY.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-e3tmgbbeuw` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Impact analysis

impact-analysis: full (`fgos dispatch decide --for impact-analysis --json` answers `in-process`, executor `gitnexus`, `tool.present`, not stale, on 2026-12-20). The change touches test files only: `packages/config/rust/tests/golden_standard.rs` gains tests and five Node test files are trimmed or deleted. No production function, class or method changes, so no symbol has upstream callers to report; the blast radius is the test suites themselves (`cargo test -p fgos-config --test all golden_standard`, and `node --test` on any Node file kept).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-e3tmgbbeuw | `config` | fast lane: test-only change; `fgos coding authority locate` names `config` as owner of packages/config/rust/tests/golden_standard.rs (the row's area `packaging-distribution` is the backlog area, not the code owner) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-e3tmgbbeuw](phase-01-fast-lane.md) | - | `plans/261220-1505-fast-p-e3tmgbbeuw/**`, `packages/config/rust/tests/golden_standard.rs`, `test/runner/dispatch.test.mjs`, `test/runner/herdr-claude-invocations.test.mjs`, `test/runner/herdr-provider-invocations.test.mjs`, `test/runner/execution/committed-config-login-stores.test.mjs`, `test/setup/capability-catalog-doctrine.test.mjs` | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
