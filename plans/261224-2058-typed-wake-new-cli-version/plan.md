---
contract: plan-v1
title: "Wake an idle agent session on a CLI version no list names"
status: draft
blockedBy: []
footprint:
  - packages/agent-protocol/rust/src/terminal/
  - packages/agent-protocol/rust/tests/terminal_vectors.rs
  - packages/agent-protocol/contracts/fixtures/terminal/
  - packages/session-host/rust/src/pane_io.rs
  - packages/session-host/rust/src/known_versions.rs
  - packages/session-host/rust/src/lib.rs
  - packages/session-host/rust/tests/typed_wake.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/mailbox_verbs/typed_wake.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/mailbox_routes.rs
  - packages/mailbox/contracts/adapters.v1.json
  - packages/mailbox/rust/store/src/adapters/mod.rs
  - packages/mailbox/rust/store/src/verbs.rs
  - packages/mailbox/rust/store/src/nudge.rs
  - packages/mailbox/rust/store/tests/nudge.rs
  - packages/mailbox/rust/store/tests/verbs.rs
  - packages/mailbox/rust/store/tests/nudge_typed.rs
  - docs/platform/agent-mailbox/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261224-2058-typed-wake-new-cli-version.md
  - plans/261224-2058-typed-wake-new-cli-version/
source:
  - p-7r4yxkqx3e
  - plans/discussions/ds-2zp4wajcnj-typed-wake-new-cli-version/DISCUSSION.md
base: ff6340d82bf5f990a620c338ad191c64b0dd68eb
created: 2026-12-24
---

# Wake an idle agent session on a CLI version no list names

## Outcome

`fgos session type` and the mailbox's typed nudge reach an idle session whose CLI has updated, with no version added
to code. The screen decides whether to type; the version only decides how hard the typed line is checked. The design
is §6 of the source discussion (D1, D2, D3).

## Acceptance criteria

- [core] Unknown version, idle empty composer: the line is typed, read back and submitted
  (`cargo test -p fgos-session-host`).
- [core] Unknown version, the composer reads back anything but that line alone: no Enter, a named error carrying the
  version, the text left in place (same command).
- [core] Busy, dialog, text in the composer or an unrecognised screen: nothing is typed, at any version (same command).
- [core] A submitted line records the version, the next one is not read back, and each CLI keeps the 5 most recently
  used; an unreadable or unwritable record never fails a typing (same command).
- [core] No list of version numbers in code or contract decides typing at run time
  (`cargo test -p fgos-agent-protocol -p fgos-mailbox`).
- [core][live-proof: supervisor] On the activated release, `fgos session type` wakes an idle session running the
  installed Claude version.

## Non-goals

The Claude socket and Codex queue push channels, mail hooks, their tested-version lists, the older `unknown`
answers, and the CLIs updating themselves.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Per-machine record of versions a line was submitted at | session-host | at: packages/session-host/rust/src/known_versions.rs; no existing record holds it, the retired tool-status file is not reused |
| Reading the composer back as one line, per CLI | agent-protocol | extends the terminal profiles, which already classify the composer |
| The careful path of the gate | session-host | extends `PaneIo::typed_wake`, the one gate both callers use |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Gate, read-back, record, list removal](phase-01-gate-read-back-record.md) | - | packages/, apps/, docs/, changelog.d/ | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. D1 replaces the 2026-10-20 rule for the typing path with the owner's approval already recorded.

### Split
One phase: the gate, the read-back and the removal of the lists are one change, and a partial one would leave two
rules for the same door.

## Owner questions

None. The approval of this plan and its reality check are still to be taken.

## Reality check

Reader: not read yet.
Worst case: a new dialog that fgOS does not recognise takes typed text; on an unread version the read-back then finds
no composer holding only the line and Enter is not pressed. On a version already recorded as working, a redrawn
screen is judged by the same gates as before.
Not checked: a narrow-screen wrap on Claude 2.1.354 or later (the comparison ignores all whitespace; a layout it
cannot read refuses); read-back layouts of agy, omp and pi beyond their recorded half-typed frames.

None.

## Risks and rollback

- A read-back that does not match leaves the wake line in the composer; later wakes answer `composer-not-empty`
  until someone submits or clears it.
- A sandboxed caller may be unable to write the record: every wake from there is checked carefully again.
- Two writers can lose one entry: one extra careful check.
- Rollback: revert the branch; the record file under the state root is then ignored.
