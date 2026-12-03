# Phase 6: Agent-protocol follows the CLI versions in use

Decided 2026-12-03 (owner, q-zd64mhteqa, option A: named debt if the screen cannot be captured). The supervisor then staged
and captured a real unsent multi-line draft, so the debt was not needed: the vector
`draft-multiline-truncated-2.1.334.txt` and the classifier fix that reads a draft cut off by the `↑ N more` marker landed
at 3bb09c1328. Step 3 is done; criterion 6 is met. Step 5 live proofs (criterion 7, debt-ok) stay named debt.

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-ljatpf2sfr`, `p-lbmjxsrhaq`, `p-zvc3iilh5w`,
`p-s3wbwcczts` (live pass only), `p-fgnwt6jtns` (capture only; phase 10 writes the spec line).

## Inputs

- `plan.md` Outcome 6, criteria 6 and 7; the five rows (Done when).
- Version pins: `packages/agent-protocol/rust/src/terminal/claude.rs:8` (`"2.1.332"`); `session type` refuses at
  `packages/session-host/rust/src/pane_io.rs:102` when the version is not pinned; mailbox wake refuses
  `version-not-tested` from `packages/mailbox/contracts/adapters.v1.json:41` (read at
  `packages/mailbox/rust/store/src/verbs.rs:232`). That the version pin is the cause is inferred, not proven.
- Fixtures: `packages/agent-protocol/contracts/fixtures/terminal/claude/` (`draft-in-composer.{txt,insp.json}` is
  v2.1.302) and `vectors.json`; `packages/agent-protocol/rust/tests/terminal_vectors.rs`.
- Not-ready: `packages/agent-protocol/rust/src/terminal/mod.rs:81,116`; `packages/agent-protocol/contracts/terminal-outcomes.v1.json:8,18`.
- Codex hook trust: code landed in `280abf6842`; only the live pass remains.
- herdr `send-text` over a draft: the open question in `plans/261128-0942-session-type-submits-enter/reports/closing.md`
  (debt item 5), with that plan's capture method.

## Files it may write

`packages/agent-protocol/**`, `packages/mailbox/contracts/adapters.v1.json`,
`packages/mailbox/rust/store/tests/nudge_typed.rs`, `packages/session-host/rust/tests/typed_wake.rs`, and its report
(captures under `reports/captures/`).

## Steps

1. Ask the supervisor for the captures (`fgos supervisor raise --kind coordination-help`, the plan's host step
   `fgos session read <head-name>`): an idle Claude 2.1.333 head; a head with a multi-line draft cut off with an
   ellipsis; and, if a throwaway head is available, a draft with herdr `send-text` sent over it. Record each capture
   and its version in the report.
2. Add the 2.1.333 fixtures and vectors next to 2.1.332's (keep both), and name 2.1.333 in `claude.rs` and
   `adapters.v1.json`; prove `session type` and wake accept it in `typed_wake.rs` and `nudge_typed.rs`.
3. Add the multi-line ellipsis vector from the capture and make the composer-state test read it.
4. Add the `terminal:delivery-unknown:not-ready` reason in `mod.rs` and `terminal-outcomes.v1.json`, with a vector.
5. Live proofs, each when the machine offers it (criterion 7): `session type` into an idle 2.1.333 head, `mailbox
   --wake` nudging it, and a codex `fgos run --provider openai` through `codex-herdr-bwrap` and `codex-cli-bwrap`.
   Record the result or what blocked it.

## Verify

`cargo test -p fgos-agent-protocol -p fgos-session-host -p fgos-mailbox-store` (use the crate names in each
`Cargo.toml`). Pass condition: criterion 6; criterion 7 recorded.

## Rollback

Revert the phase's merge commit; the 2.1.332 fixtures stay, so older panes keep working.
