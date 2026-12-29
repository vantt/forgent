---
contract: plan-v1
title: "A release starts only on request and the keeper runs it"
status: draft
blockedBy: []
source:
  - p-ssgqqhpsah
  - p-p5bxw6kxfy
  - p-7ucuarysia
footprint:
  - plans/261226-1700-keeper-release-on-request/**
  - packages/supervision/**
  - packages/session-host/**
  - packages/run-supervisor/**
  - packages/distribution/rust/src/release_rows.rs
  - packages/git/rust/src/inspect.rs
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/config-standard/scheduler.yaml
  - core/skills/fgos-supervisor/**
  - core/skills/fgos-secretary/references/release-rollback.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/supervision/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - changelog.d/261226-1700-release-on-request.md
created: 2026-12-26
---

# A release starts only on request and the keeper runs it

## Outcome

Nobody keeps a session alive for a release. A release starts only when asked, and main moving during it no longer rolls it back.

## Acceptance criteria

1. [core] With an open `release-requested` event the release job releases a new trunk tip, closes the request silently, and does not start for main moving alone. Owning test: `a_requested_release_runs_with_no_head_stays_silent_and_a_failed_commit_is_not_run_again`.
2. [core] A commit that failed is not run again, and one failure raises one `release-failed` event.
3. [core] No supervisor queue, `done` or wake sees a release request.
4. [core] Inside a release run a checkout that moved on is not drift; a payload unlike its staged commit is refused.
5. [core][live-proof: supervisor] One requested release is applied by the job on the activated release.

## Non-goals

- Removing the head's `release run` door: it stays for the rollback and for an irreversible recipe.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| event kinds `release-requested`, `release-failed` | `supervision` | the existing queue and raise door |
| scheduler row `release` and verb `keeper release` | `supervision` | runs the release rule that `session-host` and `run-supervisor` already own |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Release on request](phase-01-release-on-request.md) | - | `packages/**`, `apps/fgos/**` | 1 | draft |

## Owner questions

None.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the plan branch | fgos land project/keeper-release | lead |

### Cleanup
Standing rule.

### Beyond the rule
A new grant: `supervisor raise --kind release-requested` for the head, lead and supervisor personas. A new event kind pair and one scheduler job.

### Split
One step; the reverse path is reverting the single commit and activating the previous release.

## Risks and rollback

- The first activation of this change still needs the old supervisor-run release.
- Rollback: revert the commit.
