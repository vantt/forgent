# Phase 4: The mailbox takes head facts from Identity

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-5igcekysul`.

## Inputs

- `plan.md` Outcome 4, criterion 4; the row (Done when).
- Already through Identity: `claude_head.rs:33,55` (`fgos_identity::cli_dirs::claude_session`),
  `hook/resolve.rs:19,133` (`claude_config_dir`), `resolve.rs:20` (`env_identity`/`HeadRef`),
  `claude_head.rs:95` (`os_process_tree`).
- The mailbox's own rules, kept: head position `head.rs:122-157` (topology from `adapters.v1.json` `hookFacts`) and
  `head.rs:164` `caller_is_head` (pid-reuse guard for the hook drain). Identity's `terminal_head` and
  `caller_under_head` answer other questions; say so in the report.
- Duplicates to remove: `claude_head.rs:102` `read_session_file` (Identity has `read_claude_session`,
  `packages/identity/rust/src/cli_dirs.rs:73`); `version.rs:111` `claude_session_version` parses `<pid>.json` itself
  because Identity's `ClaudeSession` has no `version`; the own-suffix rule twice (`claude_head.rs:67-71` and
  `apps/fgos/src/wiring/mailbox_identity.rs:306` `own_suffix_of`).
- Tests: `store/tests/head_finder.rs`, `store/tests/head.rs`, `store/tests/verbs.rs`; Identity's in-file tests in
  `cli_dirs.rs`.

## Files it may write

`packages/mailbox/rust/store/src/adapters/claude_head.rs`, `packages/mailbox/rust/store/src/adapters/version.rs`,
`packages/mailbox/rust/store/src/head.rs`, `packages/mailbox/rust/store/src/hook/resolve.rs`,
`packages/mailbox/rust/store/tests/head_finder.rs`, `packages/mailbox/rust/store/tests/head.rs`,
`packages/mailbox/rust/store/tests/verbs.rs`, `apps/fgos/src/wiring/mailbox_identity.rs`,
`packages/identity/rust/src/cli_dirs.rs`, and its report. Not `packages/identity/rust/tests/**` (tier 2 holds it).

## Steps

1. Add `version: Option<String>` (serde default) to Identity's `ClaudeSession`; one in-file test reads it.
2. Delete `read_session_file` and `claude_session_version`; the mailbox reads the session and its version through
   Identity.
3. Keep one own-suffix rule (in the mailbox store, which owns the name) and make `mailbox_identity.rs` call it.
4. The existing mailbox tests stay green and assert what they assert today.

## Verify

`cargo test -p fgos-mailbox -p fgos-identity -p fgos`. Pass condition: criterion 4.

## Rollback

Revert the phase's merge commit.
