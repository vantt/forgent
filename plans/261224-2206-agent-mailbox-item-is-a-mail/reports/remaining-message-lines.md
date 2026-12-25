# Remaining "message" lines

`git grep -ni message -- packages/mailbox 'apps/fgos/src/wiring/mailbox_*'`: 60 lines.

## A name that stays (stored or signed) (36)

- `apps/fgos/src/wiring/mailbox_body.rs:1` //! Where the body of a version 3 mailbox.message-sent lives on the receiving machine: o
- `apps/fgos/src/wiring/mailbox_ingest.rs:1` //! Taking mail that other machines sent (mailbox.message-sent in stream
- `apps/fgos/src/wiring/mailbox_ingest.rs:107` /// Checks one mailbox.message-sent payload in the contract's order.
- `apps/fgos/src/wiring/mailbox_ingest.rs:135` if text(payload, "kind")? != "message" {
- `apps/fgos/src/wiring/mailbox_ingest.rs:575` "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message", "body": body,
- `apps/fgos/src/wiring/mailbox_ingest.rs:684` "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message",
- `apps/fgos/src/wiring/mailbox_ingest.rs:759` "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message", "body": "hi",
- `apps/fgos/src/wiring/mailbox_ingest.rs:815` "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message",
- `apps/fgos/src/wiring/mailbox_ingest.rs:848` "to": { "id": "recv/abc", "machine": "recv" }, "kind": "message",
- `apps/fgos/src/wiring/mailbox_remote.rs:4` //! appended to stream project:mailbox as mailbox.message-sent
- `apps/fgos/src/wiring/mailbox_remote.rs:37` pub const MAIL_SENT: &str = "mailbox.message-sent";
- `apps/fgos/src/wiring/mailbox_remote.rs:38` pub const MAIL_SETTLED: &str = "mailbox.message-settled";
- `apps/fgos/src/wiring/mailbox_remote.rs:40` pub const SENT_DOMAIN: &str = "fgos-mailbox-message/1\n";
- `apps/fgos/src/wiring/mailbox_remote.rs:44` pub const SENT_DOMAIN_WAKE: &str = "fgos-mailbox-message/2\n";
- `apps/fgos/src/wiring/mailbox_remote.rs:47` pub const SENT_DOMAIN_BODY_REF: &str = "fgos-mailbox-message/3\n";
- `apps/fgos/src/wiring/mailbox_remote.rs:48` /// The payload versions of mailbox.message-sent this build takes from other machines.
- `apps/fgos/src/wiring/mailbox_remote.rs:53` /// The signed value of kind: always the literal message, though the mailbox calls the
- `apps/fgos/src/wiring/mailbox_remote.rs:55` const KIND: &str = "message";
- `apps/fgos/src/wiring/mailbox_remote.rs:514` /// in seconds, of the newest mailbox.message-sent event that names it. Every clone of a
- `apps/fgos/src/wiring/mailbox_remote.rs:905` .find(|t| t["type"] == "mailbox.message-sent")
- `apps/fgos/src/wiring/mailbox_remote.rs:938` .find(|t| t["type"] == "mailbox.message-settled")
- `packages/mailbox/contracts/event-streams.v1.json:5` "type": "mailbox.message-sent",
- `packages/mailbox/contracts/event-streams.v1.json:12` "type": "mailbox.message-settled",
- `packages/mailbox/contracts/fixtures/record/snapshot.v1.json:64` "messages": [
- `packages/mailbox/contracts/remote.v1.json:6` "type": "mailbox.message-sent",
- `packages/mailbox/contracts/remote.v1.json:7` "signingDomain": "fgos-mailbox-message/1\n",
- `packages/mailbox/contracts/remote.v1.json:13` { "field": "kind", "type": "string", "meaning": "always the literal message, which the m
- `packages/mailbox/contracts/remote.v1.json:32` "signingDomain": "fgos-mailbox-message/2\n",
- `packages/mailbox/contracts/remote.v1.json:41` "signingDomain": "fgos-mailbox-message/3\n",
- `packages/mailbox/contracts/remote.v1.json:60` "type": "mailbox.message-settled",
- `packages/mailbox/rust/core/src/state.rs:106` /// Stored as messages: records written by every release use that key.
- `packages/mailbox/rust/core/src/state.rs:107` #[serde(rename = "messages")]
- `packages/mailbox/rust/core/src/state.rs:177` state.serialize_field("messages", &self.mails)?;
- `packages/mailbox/rust/core/tests/snapshot.rs:159` nested["messages"][0]["a_newer_header_field"] = serde_json::json!(1);
- `packages/mailbox/rust/core/tests/snapshot.rs:258` for header in value["messages"].as_array_mut().unwrap() {
- `packages/mailbox/rust/store/tests/record_snapshot.rs:501` let states: BTreeSet<String> = expected["messages"]

## Interface of another program (22)

- `packages/mailbox/contracts/adapters.v1.json:6` "description": "The CLI versions each mailbox hook adapter is proven against (docs/platfor
- `packages/mailbox/contracts/adapters.v1.json:118` "source": "plans/reports/research-261024-0415-mailbox-v7f-wake-channel-probes.md: W5 and W
- `packages/mailbox/contracts/adapters.v1.json:152` "source": "plans/reports/research-261024-0024-mailbox-pi-omp-recordings-and-roles.md: ever
- `packages/mailbox/contracts/adapters.v1.json:157` "source": "plans/reports/research-261024-0024-mailbox-pi-omp-recordings-and-roles.md (role
- `packages/mailbox/contracts/adapters.v1.json:179` "source": "plans/reports/research-261024-0024-mailbox-pi-omp-recordings-and-roles.md: omp 
- `packages/mailbox/contracts/adapters.v1.json:184` "source": "plans/reports/research-261024-0024-mailbox-pi-omp-recordings-and-roles.md (role
- `packages/mailbox/contracts/fixtures/hooks/claude/stop-agent-head.json:13` "last_assistant_message": "done",
- `packages/mailbox/contracts/fixtures/hooks/claude/stop-continued.json:12` "last_assistant_message": "<redacted>",
- `packages/mailbox/contracts/fixtures/hooks/claude/stop.json:12` "last_assistant_message": "done",
- `packages/mailbox/contracts/fixtures/hooks/codex/stop-continued.json:10` "last_assistant_message": "<redacted>"
- `packages/mailbox/contracts/fixtures/hooks/codex/stop.json:10` "last_assistant_message": "done"
- `packages/mailbox/contracts/fixtures/hooks/codex/vectors.json:3` "source": "recorded 2026-10-22 from codex 0.161.0 on this machine by scripts/record-mailbo
- `packages/mailbox/rust/store/src/adapters/mod.rs:135` /// codex queue --thread <id> --message <line> to the shared app server.
- `packages/mailbox/rust/store/src/adapters/mod.rs:137` /// One user-message line written to the head's own session socket
- `packages/mailbox/rust/store/src/adapters/mod.rs:238` /// records it: a provider-level message role, or a CLI transcript record
- `packages/mailbox/rust/store/src/nudge.rs:76` "--message".into(),
- `packages/mailbox/rust/store/src/nudge.rs:108` /// The one wire line of a socket write: a user message whose content is the
- `packages/mailbox/rust/store/src/nudge.rs:115` "message": { "role": "user", "content": NUDGE_LINE },
- `packages/mailbox/rust/store/tests/fixtures_contract.rs:194` ("last_assistant_message", &["done"]),
- `packages/mailbox/rust/store/tests/fixtures_contract.rs:552` // Codex hands a Stop block reason to the model as a user message, so its
- `packages/mailbox/rust/store/tests/nudge.rs:93` ["queue", "--thread", "019a-thread", "--message", NUDGE_LINE]
- `packages/mailbox/rust/store/tests/nudge.rs:403` serde_json::json!({"type": "user", "message": {"role": "user", "content": NUDGE_LINE}})

## Not the item (error text, commit message) (2)

- `apps/fgos/src/wiring/mailbox_body.rs:318` message: b"mail bodies".to_vec(),
- `apps/fgos/src/wiring/mailbox_config.rs:159` .ok_or_else(|| refused(machine::HOME_UNSET_ID, machine::home_unset_message()))?;
