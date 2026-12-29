---
contract: plan-v1
title: The Store's commands are `fgos store <verb>` and its link channel is `store-sync`
status: running
blockedBy: []
footprint:
  - plans/261229-0955-fgos-store-verbs/**
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/help.rs
  - apps/fgos/src/invocation_doors.rs
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/doctor/git.rs
  - apps/fgos/src/wiring/doctor/mod.rs
  - apps/fgos/src/wiring/doctor/store.rs
  - apps/fgos/src/wiring/identity_log.rs
  - apps/fgos/src/wiring/mailbox_hook.rs
  - apps/fgos/src/wiring/message_bus.rs
  - apps/fgos/src/wiring/message_bus/store_sync.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/store.rs
  - apps/fgos/src/wiring/store_triggers.rs
  - apps/fgos/tests/cli_tests.rs
  - apps/fgos/tests/mailbox_routes.rs
  - apps/fgos/tests/message_bus_world/mod.rs
  - apps/fgos/tests/store_link.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/config-standard/runner.yaml
  - docs/platform/git/spec.md
  - docs/platform/host-invocation-routing/spec.md
  - docs/platform/human-gate/spec.md
  - docs/platform/identity/spec.md
  - docs/platform/message-bus/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/store/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/work-state/spec.md
  - docs/reading-map.md
  - packages/component-authority/model/doors/retired-node-s3-verb-code.yaml
  - packages/component-authority/model/doors/start-a-detached-store-child.yaml
  - packages/config/rust/tests/golden_standard.rs
  - packages/distribution/rust/src/git_gate.rs
  - packages/distribution/rust/src/init.rs
  - packages/distribution/rust/src/store_form.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/identity/rust/src/directory.rs
  - packages/message-bus/contracts/channels.v1.json
  - packages/message-bus/rust/program/src/wire.rs
  - packages/message-bus/rust/program/tests/program.rs
  - packages/message-bus/rust/service/src/decide.rs
  - packages/message-bus/rust/service/tests/decide.rs
  - packages/message-bus/rust/service/tests/outbox.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/forwarder.rs
  - packages/store/rust/git/src/refspec.rs
  - packages/store/rust/open/src/convert/mod.rs
  - packages/store/rust/open/src/export.rs
  - packages/store/rust/open/src/local.rs
  - packages/store/rust/open/src/place_summary.rs
  - packages/store/rust/open/src/report.rs
  - packages/store/rust/open/src/sync/mod.rs
  - packages/store/rust/open/src/sync/report.rs
  - packages/store/rust/open/src/sync/send.rs
  - packages/store/rust/open/src/sync/upgrade.rs
  - packages/store/rust/open/src/sync/wire.rs
  - packages/store/rust/open/src/transfer.rs
  - packages/store/rust/open/tests/sync.rs
  - packages/supervision/rust/src/queue.rs
  - packages/supervision/rust/tests/queue.rs
  - test/helpers/process-tmp-root.mjs
  - test/helpers/process-tmp-root.test.mjs
  - test/rust-host/fgctl-init-fixture.mjs
  - test/rust-host/fgctl-store-conversion.test.mjs
  - test/rust-host/fixtures/store-declaration-vectors.json
  - test/rust-host/vectors/envelope/version.json
  - test/scripts/run-tests.test.mjs
  - test/store/host-fixture.mjs
  - test/store/triggers.test.mjs
  - test/store/verbs.test.mjs
  - test/util/host-bin.test.mjs
  - changelog.d/261229-0955-fgos-store-verbs.md
base: 7d1ac39126303867a7d3d238ef81aec663d352e2
source:
  - p-ox2elvs6kl
created: 2026-12-29
---

# The Store's commands are `fgos store <verb>` and its link channel is `store-sync`

## Outcome

Every verb of the Store is `fgos store <verb>`, `fgos events` is gone, and the message-bus channel that carries the
stores' exchange is `store-sync`. A machine on the release before loses nothing: it exchanges through git.

## Acceptance criteria

- [core] `fgos store <verb>` serves all seven verbs and `events` has no route: `cargo test -p fgos --test all` and
  `fgos coding verify --base main`.
- [core] The channel is `store-sync` in the contract, sender and receiver: `cargo test -p fgos-message-bus
  -p fgos-message-bus-program`.
- [core] With one machine on the release before, the link carries nothing of the store and git carries every event
  both ways: `FGOS_PREVIOUS_RELEASE=<release dir> cargo test -p fgos --test store_link previous_release -- --ignored`.

## Non-goals

The component name Store, ref names, event types, the JSONL format and history files.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| the verb module under its new name | store | rename of an existing module, no new decision |
| the channel under its new name | message-bus/channels.v1 | rename of one channel row |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Rename and prove](phase-01-rename.md) | - | apps/**, packages/**, core/**, docs/**, test/**, changelog.d/261229-0955-fgos-store-verbs.md | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One change, because the old names leave in the same change as the new ones arrive; the reverse path is a revert of the
branch before it lands, and no state outside the worktree is written.

## Owner questions

None.

## Reality check

Reader: none; the author implemented the row directly and no second reader judged this record.
Worst case: an old and a new machine exchange the store through git only until both run one release.
Not checked: a real second machine; Windows.

None.

## Risks and rollback

A script, allowlist or habit that still says `fgos events` gets an unknown-verb refusal. Rollback is a revert of the
branch.
