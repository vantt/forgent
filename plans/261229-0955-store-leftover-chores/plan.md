---
contract: plan-v1
title: "Leftover code chores of the Store work"
status: running
base: 7d1ac39126303867a7d3d238ef81aec663d352e2
lead: lead:store-leftover-chores
blockedBy: []
source:
  - p-7exrmgg4yg
  - p-t3fma6r6y2
  - p-zyxnj3m3u6
footprint:
  - plans/261229-0955-store-leftover-chores/**
  - plans/261228-2010-store-window-ledger/**
  - apps/fgos/src/wiring/doc_check.rs
  - apps/fgos/src/wiring/execution_routes.rs
  - apps/fgos/tests/message_bus_world/mod.rs
  - changelog.d/261229-1145-watcher-tick-memory-and-windows-build.md
  - packages/documentation/rust/src/writer_door/changes.rs
  - packages/documentation/rust/src/writer_door/commit.rs
  - packages/observe/rust/src/definition/mod.rs
  - packages/observe/rust/src/query/exec.rs
  - packages/semantic-search/rust/tests/external_space.rs
  - packages/store/rust/open/tests/previous_release.rs
  - test/rust-host/fgctl-init-fixture.mjs
created: 2026-12-29
---

# Leftover code chores of the Store work

## Outcome

Main's CI build errors are fixed, tests stop leaving large directories behind, a watcher tick stays under 500 MB, and the rows the Store work delivered carry their proof.

## Acceptance criteria

1. [core] `cargo clippy --workspace --all-targets -- -D warnings` passes and the Windows target type-checks.
2. [core] a watcher tick peaks under 500 MB on a copy of this project's records, with the cause of the memory named.
3. [core] the two previous-release tests that need a release from before the database name it and pass.
4. [core] the pre-land verification of the domain doctrine passes on the branch before its land.
5. [debt-ok] the load-only red of the fgctl store conversion test has a proven cause and a fix.

## Non-goals

- Editing the `release` config key, or the files other leads own.
- Renaming the `events` commands.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fixes to existing code | `observability` | no new component, door, contract or config key |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Fix the chores](phase-01-chores.md) | - | as the frontmatter | 1 | running |

## Risks and rollback

A tick can take longer on a loaded machine, since its definitions no longer run side by side. Each change is its own commit; revert it to roll back. Nothing writes outside the worktree except backlog row p-jgskfk2czl.

## Owner questions

None.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the plan branch after the review and the pre-land verification | fgos land plan/store-leftover-chores | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase; the chores are independent and small.
