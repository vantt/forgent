# Phase 05: One tested Claude version list, pinned at the installed CLI

Row: p-7r4yxkqx3e. Capability: `code:implement`.

## Inputs

- `packages/agent-protocol/rust/src/terminal/claude.rs` (`pinned_version` 2.1.339, `also_tested`),
  `terminal/mod.rs` `accepts_version` (exact match).
- Fixtures `packages/agent-protocol/contracts/fixtures/terminal/claude/` (`idle-empty-<v>.txt`, `vectors.json`).
- Prior art: commit `1417d10765` pinned 2.1.339 from a real idle frame recorded with tmux (fixture, vector,
  `claude.rs`, `packages/session-host/rust/tests/typed_wake.rs`). Copy its file set.
- `packages/mailbox/contracts/adapters.v1.json` `typedNudges.claude.versions` (2.1.332, 2.1.334; its `source` names
  the agent-protocol fixtures) and `packages/mailbox/rust/store/src/adapters/mod.rs` `nudge_channels_for`;
  test `packages/mailbox/rust/store/tests/nudge_typed.rs`.
- `claude --version` answers 2.1.353 on 2026-12-20.

## Footprint

`packages/agent-protocol/rust/src/terminal/claude.rs`, `packages/agent-protocol/contracts/fixtures/terminal/claude/**`,
`packages/session-host/rust/tests/typed_wake.rs`, `packages/mailbox/contracts/adapters.v1.json`,
`packages/mailbox/rust/store/src/adapters/mod.rs`, `packages/mailbox/rust/store/tests/nudge_typed.rs`,
`changelog.d/claude-tested-versions.md`.

## Steps

1. Record a real idle, empty composer frame of the installed Claude CLI with tmux, as `1417d10765` did; add
   `idle-empty-<version>.txt` and its vector; make it `pinned_version` and keep 2.1.339 in `also_tested`.
2. Make the mailbox's Claude typed-nudge check ask the agent-protocol terminal (`accepts_version`) instead of its own
   list, and drop `typedNudges.claude.versions` from `adapters.v1.json` (one authority). If the crate layering
   refuses that dependency (`fgos coding authority check`), generate the mailbox list from `claude.rs` with a drift
   test instead, and say which in the commit.
3. Tests: `typed_wake.rs` types into the new frame; `nudge_typed.rs` gives the typed channel for the pinned version
   and refuses an unknown one.
4. Changelog fragment.

## Verify

`cargo test -p fgos-agent-protocol`, `cargo test -p fgos-session-host --test typed_wake`,
`cargo test -p fgos-mailbox-store --test nudge_typed` pass; `fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403` green.

## Rollback

Revert the phase commit; an unknown version is refused by name again.
