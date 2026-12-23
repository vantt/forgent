---
contract: plan-v1
title: "Heads stop asking to run read verbs, and the keeper does the cleanup no agent should have to request"
status: draft
blockedBy: []
footprint:
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/git/contracts/mutation-census.v1.json
  - packages/run-supervisor/**
  - core/instructions/**
  - core/skills/**
  - docs/platform/session-host/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/agent-confinement/spec.md
  - changelog.d/261223-0703-heads-ask-less-and-the-machine-tidies.md
  - plans/261223-0703-heads-ask-less-and-the-machine-tidies/**
source:
  - p-3attbwpqby
created: 2026-12-23
---

# Heads stop asking to run read verbs, and the keeper does the cleanup no agent should have to request

The owner reviewed and approved this outline on 2026-12-23. The planner completes it to `ready` (authority map, phase
table and files, unattended run) without widening the scope. The footprint above is a first guess to be narrowed.

## Outcome

Reading asks nobody. Cleanup with no judgement in it happens without anyone requesting it. The git path does not change:
only the host writes git, and the head sandbox stays as it is.

## Acceptance criteria

1. [core] Every read-only verb is marked as a read and runs for every head, so it never files an owner question. Private
   stores (transcripts, private data) stay closed as today; the plan lists them before anything is opened.
2. [core] A write verb that no row allows is still asked, as today.
3. [core] The keeper run, through the existing doors only and with no new mechanism: catches main up when origin is ahead
   and it fast-forwards (taking no merge slot when there is nothing new); closes the cases of `done` plans; removes
   delivered worktrees, leaving a dirty or undelivered one and saying so; rebuilds the git addon when it is missing or
   stale.
4. [core] Each cleanup step is harmless when run twice, and one failing step does not stop the others.
5. [core] No head asks anyone for one of these cleanups: not the owner, not the supervisor, not another head. The skills say
   the machine does it. What the keeper leaves alone (a dirty or undelivered worktree) it records where it can be read.
6. [debt-ok] `~/.ssh` and `~/.config/gh` are hidden from heads if no head uses them; if one does, the use is recorded and
   nothing is hidden.
7. [core][live-proof: lead:SUPERVISOR] One week after release the permission window has filed under 5 questions (43 before)
   and no mail has asked for one of these cleanups.

## What the owner approved with this outline

Reads open to every head, and the machine closing the cases of `done` plans by itself (the standing grant that
`q-q2u77u7leb` asked about; its one-off close of three cases is still that question's).

## Non-goals

A network wall, macOS, Windows, replacing the sandbox. The open network is a known risk, recorded in
`plans/reports/research-261223-0641-head-sandbox-and-permission-rethink.md`.

## Facts

- `metrics query` has a row only for `supervisor` and is not marked as a read, so another head's call becomes a question
  (read from `decide` in `packages/session-host/rust/src/permissions.rs`; prove it with a test).
- The keeper already runs a cleanup pass (`tend_disk` in `apps/fgos/src/wiring/supervision.rs`) that owns no deletion and
  calls the door of each leftover; extend that shape.
- `catch_up` in `packages/land/rust/src/land.rs` takes the merge slot before it knows whether there is anything to pull.
- `workflow close` has no row for the supervisor, so it is asked.
