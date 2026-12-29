---
contract: plan-v1
title: An old mail-body record no longer refuses cross-machine mail for good
status: draft
blockedBy: []
footprint:
  - apps/fgos/src/wiring/mailbox_body.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/src/ref_drain.rs
  - packages/git/rust/src/remote.rs
  - packages/git/rust/src/wal.rs
  - packages/git/rust/tests/ref_families.rs
  - docs/platform/git/spec.md
  - changelog.d/261229-1945-mail-body-blocked-publication.md
  - plans/261229-1945-mail-body-blocked-publication
source:
  - p-xetrmaxtj4
created: 2026-12-29
---

# An old mail-body record no longer refuses cross-machine mail

## Outcome

A record that an earlier release left on a mail-body ref no longer refuses `fgos mailbox send`.

Cause. Before mail bodies took their own lock, their transfers were made through the publication port under
`event-seal`, so their records carry that authority binding. The later release finishes such records before it uses
the ref, but two gaps remain. A record made under an earlier name of the repository (a renumbered disk) matches
neither authority, because both compare it with the journal's present name. And any record that no authority here can
borrow refuses the ref's next local swap, including a fetch, which never writes that ref. A finished record is not in
`pendingOperations` and `fgos git recover` has nothing to recover, so the refusal never ends. Both gaps are
reproduced in `packages/git/rust/tests/ref_families.rs`; which of them holds on the reporting machine is not proven.

## Acceptance criteria

1. [core] A record made under an earlier name of the repository, with or without an outcome, is finished by the
   retired-lock drain: `cargo test -p fgos-git --test all ref_families`.
2. [core] A transfer record of an authority the publication cannot borrow does not refuse a local swap of a remote
   family's ref: the same command.
3. [core] A send refused by a record in the way names that record and the command that finishes it or says why it
   stays: `cargo test -p fgos --bin fgos mailbox_body`.
4. [core][live-proof: supervisor] After the release is activated on the reporting machine, `fgos mailbox send` to
   the other machine is recorded.

## Non-goals

- The Store's own events ref, whose unfinished transfer refuses local appends until the next remote sync.
- A new `git status` or `git recover` row for finished records.
- Turning off `mailbox.remote.bodyRef`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| judging a journal record under the repository name it was made with | git | survivor: git |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Borrow old records and never block on a transfer](phase-01-borrow-old-records.md) | - | apps/fgos/src/wiring/mailbox_body.rs, packages/git/rust, docs/platform/git/spec.md, changelog.d/261229-1945-mail-body-blocked-publication.md | 1 | draft |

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

One phase: one behaviour, in the Git crate and its one mail door.

## Owner questions

None.

## Risks and rollback

A transfer that does write a local branch or remote-family ref would be let past wrongly; no transfer does (a push
sends an immutable commit, a fetch installs mirrors). Rollback is reverting the one change; no on-disk format moves.
