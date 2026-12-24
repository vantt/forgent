# Phase 01: Code, contracts and printed text

Capability: `code:implement`. Serves criteria 1 to 5 and 7.

## Inputs

- `plan.md` of this directory: "Names that stay" and Approach.
- `packages/mailbox/rust/core/src/` (`envelope.rs`, `ids.rs`, `state.rs`, `delivery.rs`, `frame.rs`, `report.rs`, `sweep.rs`),
  `packages/mailbox/contracts/`, `apps/fgos/src/wiring/mailbox_remote.rs`, `mailbox_ingest.rs`.

## Files it may write

The footprint of phase 1 in `plan.md`. `packages/mailbox/contracts/fixtures/**` and `event-streams.v1.json` type names stay unchanged.

## Steps

1. Pin first, before any rename, and see both pass on the old code: in `core/tests/snapshot.rs`,
   `a_snapshot_without_ack_fields_loads_and_writes_back_unchanged` also asserts that the written text holds the literal key
   `"messages":[`; in `apps/fgos/tests/mailbox_routes.rs`,
   `a_send_to_a_session_on_another_machine_appends_one_signed_event_and_reports_recorded_not_delivered` also asserts
   `payload["kind"] == "message"`.
2. Rename in the core, store and wiring: `MessageId` to `MailId`, `MessageState` to `MailState`, `MessageView` to `MailView`,
   `Kind::Message` to `Kind::Mail`, `Pick::Message` to `Pick::Mail`, `message()` to `mail()`, `messages()` to `mails()`, private
   functions and locals likewise, `MESSAGE_SENT` and `MESSAGE_SETTLED` to `MAIL_SENT` and `MAIL_SETTLED`. Run `impact` upstream on each
   public name first and cross-check with `rg`. The field becomes `mails` with `#[serde(rename = "messages")]`; the serializer
   keeps writing `"messages"`. The constants, the signing domains and `KIND` keep their values.
3. `frame.v1.txt`: sections `[message...]` become `[mail...]`, the tag becomes `<mailbox-mail ...>`, and the text says mail. Change only
   the noun and the grammar it forces; keep every rule of the safety paragraph. Follow in `frame.rs` and `report.rs` (`inbox` prints
   `mail`).
4. The wake line `NUDGE_LINE` starts with `[fgOS: mail from another agent, not from the user]`; change its copies in
   `packages/session-host/rust/tests/typed_wake.rs` and `test/live/mailbox-heads.live.mjs`, and the quoted refusal in `forwarder.rs`.
   The `--message` flag of `codex queue` and the `message` object of Claude's socket stay.
5. Prose of `limits.v1.json`, `remote.v1.json` and `adapters.v1.json` where it means the item; units `messages` become `mails`. The
   same texts in `core/config-schema/mailbox.schema.yaml`; then rewrite the `@fgos:doc` lines of `core/config-standard/mailbox.yaml` to
   what the schema renders. No key, type, bound or default changes.
6. `command-manifest.json`: the texts of `mailbox` and its sub-commands, and "one mailbox message" of the keeper digest. In
   `supervision.rs` only the comments that call the digest a mailbox message.
7. Comments and test names that mean the item. An assertion changes only in the noun it quotes.
8. Write `reports/remaining-message-lines.md` in this plan's directory from the search of criterion 1: each remaining line under one of the
   three reasons. (The lead writes it if the seat cannot write there.)

## Verify

`cargo test --locked -p fgos-mailbox-core -p fgos-mailbox`, `cargo test --locked -p fgos --test all mailbox_`,
`cargo test --locked -p fgos-session-host`, then `fgos coding test run --base <branch point>`. Pass: all green, criteria 2 and 5 find
nothing, and `git diff --stat <branch point> -- packages/mailbox/contracts/fixtures` is empty. Run the independent cargo calls at the same
time only where they do not wait on one build lock.

## Rollback

Revert the phase commit; no stored name or value differs.
