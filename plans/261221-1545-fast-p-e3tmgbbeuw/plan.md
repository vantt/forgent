---
contract: plan-v1
title: "Own the standard runner facts in Rust and retire the Node tests that pinned them"
lane: fast
status: done
priority: P3
blockedBy: []
source:
  - p-e3tmgbbeuw
footprint:
  - plans/261221-1545-fast-p-e3tmgbbeuw/**
  - packages/config/rust/tests/golden_standard.rs
  - test/runner/dispatch.test.mjs
  - test/runner/execution/committed-config-login-stores.test.mjs
  - test/runner/herdr-claude-invocations.test.mjs
  - test/runner/herdr-provider-invocations.test.mjs
  - test/setup/capability-catalog-doctrine.test.mjs
created: 2026-12-21
---

# Own the standard runner facts in Rust and retire the Node tests that pinned them

## Outcome

The standard layer's runner facts (the gemini executor, claude's model tiers, the confined claude grant, the retired executors, the capability keys and `serves` sets) have one owning proof, `packages/config/rust/tests/golden_standard.rs`, and the Node tests that pinned the same content are retired.

## Acceptance criteria

1. [core] Every moved assertion has a Rust test that asserts no less, with non-empty guards; the confined claude grant lists the four fgos read verbs and the capability keys include `choice-model`, as main now declares them.
2. [core] `cargo test -p fgos-config --test all golden_standard` passes (24 tests) and `cargo fmt --all -- --check` is clean.
3. [core] Three Node files are deleted and two are trimmed to what the standard does not carry; `test/docs/run-doors-doctrine.test.mjs` stays, since it asserts doctrine text.

## Non-goals

- Citations in `docs/platform/secrets/spec.md` to the deleted herdr test (row `p-vbl3zapcjv`).
- The per-file timing data in `test/suite-baseline.json`, refreshed by the next timing capture.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Move the standard facts to Rust](phase-01-move-standard-facts.md) | - | `packages/config/rust/tests/golden_standard.rs`, five Node test files | 1 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the branch | fgos land retire-config-node-tests | secretary |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase. An earlier fast-lane plan (`261220-1505-fast-p-e3tmgbbeuw`) did the work and was withdrawn when its case frame ran out before the formatting fix and the sync with main; this plan lands that work after carrying it onto current main.

## Owner questions

None.

## Risks and rollback

- Rollback: revert the land commit.
