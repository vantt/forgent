use crate::common;

use crate::common::{key, plain, register_new, request, spec_limits, t, SeqIds};
use fgos_mailbox_core::{
    Checkpoint, CounterReason, Generation, MailboxState, MessageState, NoticeState,
    SnapshotVersion, SnapshotVersionError, SNAPSHOT_SCHEMA_VERSION,
};

/// Builds a state in which every field of the snapshot holds a value.
fn populated_state() -> MailboxState {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    register_new(
        &mut state,
        request("k1", "claude", Some("2b"), "head-1"),
        t(100),
        &limits,
        &mut ids,
    );
    let codex = register_new(
        &mut state,
        request("k2", "codex", None, "head-2"),
        t(200),
        &limits,
        &mut ids,
    );

    // Two messages that the record TTL refuses, one from each head, so the
    // notices lane, the notice marks and both counter tiers hold values.
    state
        .send(plain("k1", &codex, "refused"), t(250), &limits, &mut ids)
        .unwrap();
    state
        .send(
            plain("k2", "forgent-claude-2b", "refused too"),
            t(250),
            &limits,
            &mut ids,
        )
        .unwrap();
    let e = t(250).plus_secs(limits.record.ttl_sec).plus_secs(1);
    let (k1, k2) = (key("k1"), key("k2"));

    // Then one message per remaining state: offered, in flight, recorded.
    // k2 claims at Stop, which never takes notices, so its notice stays
    // recorded; k1's notice is claimed and left in flight.
    let mut wake = plain("k1", &codex, "offered");
    wake.wake = true;
    state.send(wake, e, &limits, &mut ids).unwrap();
    let claim = state.claim(
        &k2,
        Generation::FIRST,
        Checkpoint::Stop,
        e.plus_secs(10),
        &limits,
        &mut ids,
    );
    state.finish(
        &k2,
        Generation::FIRST,
        &claim.token.unwrap(),
        e.plus_secs(11),
    );
    // A Stop claim takes only effective wakes, so this one wakes too.
    let mut in_flight = plain("k1", &codex, "in flight");
    in_flight.wake = true;
    state
        .send(in_flight, e.plus_secs(20), &limits, &mut ids)
        .unwrap();
    state.claim(
        &k2,
        Generation::FIRST,
        Checkpoint::Stop,
        e.plus_secs(20),
        &limits,
        &mut ids,
    );
    state
        .send(
            plain("unregistered-cli", &codex, "recorded"),
            e.plus_secs(30),
            &limits,
            &mut ids,
        )
        .unwrap();
    state.claim(
        &k1,
        Generation::FIRST,
        Checkpoint::Step,
        e.plus_secs(40),
        &limits,
        &mut ids,
    );

    // k2 answers the offered message with a hint: the parent becomes
    // answered and the hint is kept. Every send above filled the budget
    // window and the lifetime counts.
    let offered = state.messages().nth(2).unwrap().id.clone();
    let mut reply = plain("k2", "forgent-claude-2b", "thanks");
    reply.reply_to = Some(offered.clone());
    let reply = state
        .send(reply, e.plus_secs(50), &limits, &mut ids)
        .unwrap();
    assert_eq!(reply.reply_to, Some(offered.clone()));
    assert!(state.message(&offered).unwrap().answered);
    assert_eq!(
        state.message(&reply.id).unwrap().reply_to_hint,
        Some(offered)
    );

    // k2's Stop claim above was a block that its shell wrote and finished.
    assert!(state.note_stop(&k2, Generation::FIRST, true));

    // Exchanges and wake lifetime counts are filled by the sends above.
    let snapshot = serde_json::to_value(&state).unwrap();
    assert!(!snapshot["exchanges"].as_object().unwrap().is_empty());
    assert!(!snapshot["wake_lifetime"].as_object().unwrap().is_empty());

    let notice_states: Vec<&NoticeState> = state.notices().map(|n| &n.state).collect();
    assert!(matches!(
        notice_states[..],
        [NoticeState::InFlight { .. }, NoticeState::Recorded]
            | [NoticeState::Recorded, NoticeState::InFlight { .. }]
    ));
    assert!(state.counters().party_count() > 0);
    assert_eq!(state.counters().total(CounterReason::RecordTtl), 2);

    let states: Vec<&MessageState> = state.messages().map(|h| &h.state).collect();
    assert!(matches!(
        states[..],
        [
            MessageState::Refused { .. },
            MessageState::Refused { .. },
            MessageState::Offered { .. },
            MessageState::InFlight { .. },
            MessageState::Recorded,
            MessageState::Recorded
        ]
    ));
    state
}

#[test]
fn a_state_with_every_field_populated_survives_a_json_round_trip_from_an_owned_string_unchanged() {
    let state = populated_state();

    let text: String = serde_json::to_string(&state).unwrap();
    let restored: MailboxState = serde_json::from_str(&text).unwrap();
    drop(text);

    assert_eq!(restored, state);
}

#[test]
fn a_snapshot_with_an_unknown_field_is_rejected_instead_of_silently_dropping_it() {
    let mut snapshot = serde_json::to_value(populated_state()).unwrap();
    snapshot["a_field_from_a_newer_core"] = serde_json::json!({});
    assert!(serde_json::from_value::<MailboxState>(snapshot).is_err());

    let mut nested = serde_json::to_value(populated_state()).unwrap();
    nested["messages"][0]["a_newer_header_field"] = serde_json::json!(1);
    assert!(serde_json::from_value::<MailboxState>(nested).is_err());
}

#[test]
fn the_snapshot_version_check_refuses_a_newer_version_refuses_an_older_one_as_unsupported_and_accepts_the_current_one(
) {
    let current = serde_json::to_string(&populated_state()).unwrap();
    let version: SnapshotVersion = serde_json::from_str(&current).unwrap();
    assert_eq!(
        version.schema_version, 2,
        "no role intent needs no version bump"
    );
    assert_eq!(
        SnapshotVersion {
            schema_version: SNAPSHOT_SCHEMA_VERSION
        }
        .check(),
        Ok(())
    );
    assert_eq!(version.check(), Ok(()));

    let mut newer = serde_json::to_value(populated_state()).unwrap();
    newer["schema_version"] = serde_json::json!(SNAPSHOT_SCHEMA_VERSION + 1);
    newer["a_field_from_a_newer_core"] = serde_json::json!(1);
    let version: SnapshotVersion = serde_json::from_value(newer).unwrap();
    assert_eq!(
        version.check(),
        Err(SnapshotVersionError::Newer {
            found: SNAPSHOT_SCHEMA_VERSION + 1,
            supported: SNAPSHOT_SCHEMA_VERSION
        })
    );

    let unreadable = SnapshotVersion { schema_version: 0 };
    assert_eq!(
        unreadable.check(),
        Err(SnapshotVersionError::UnsupportedOlder {
            found: 0,
            supported: SNAPSHOT_SCHEMA_VERSION
        })
    );
    let previous = SnapshotVersion {
        schema_version: SNAPSHOT_SCHEMA_VERSION - 1,
    };
    assert_eq!(previous.check(), Ok(()), "the version before is still read");
}

#[test]
fn a_snapshot_of_another_version_does_not_deserialize_even_when_the_caller_skips_the_version_check()
{
    for other in [SNAPSHOT_SCHEMA_VERSION + 1, 0] {
        let mut snapshot = serde_json::to_value(populated_state()).unwrap();
        snapshot["schema_version"] = serde_json::json!(other);
        let error = serde_json::from_value::<MailboxState>(snapshot).unwrap_err();
        assert!(error.to_string().contains("snapshot-"), "{error}");
    }
}

/// A snapshot written before mail could cross machines (no `remote` section,
/// no header origin) reads as the current version, empty where it is new, and
/// is written back as version 2 while no header carries role intent.
#[test]
fn a_version_1_snapshot_reads_as_the_current_version_with_no_remote_state() {
    let mut old = serde_json::to_value(populated_state()).unwrap();
    old["schema_version"] = serde_json::json!(1);
    old.as_object_mut().unwrap().remove("remote");
    let state: MailboxState = serde_json::from_value(old).unwrap();
    assert!(!state.remote_baselined());
    assert!(state.remote_cursor().is_empty());
    let written = serde_json::to_value(&state).unwrap();
    assert_eq!(written["schema_version"], 2);
}

/// The shape's owning proof: role intent alone requires the new version,
/// including after delivery; stripping that intent needs only version 2 again.
#[test]
fn snapshots_use_version_two_until_role_intent_then_three_then_four_for_a_reply_role() {
    let mut pair = common::Pair::new(t(100));
    assert_eq!(
        serde_json::to_value(&pair.state).unwrap()["schema_version"],
        2
    );
    pair.send("a", common::B_NAME, "fixed", t(101));
    assert_eq!(
        serde_json::to_value(&pair.state).unwrap()["schema_version"],
        2
    );
    let mut request = plain("a", common::B_NAME, "role");
    request.to = fgos_mailbox_core::Recipient::Role {
        role: "head:supervisor-main".into(),
        key: key("b"),
    };
    pair.try_send(request, t(102)).unwrap();
    pair.deliver("b", t(103));
    let mut value = serde_json::to_value(&pair.state).unwrap();
    assert_eq!(value["schema_version"], 3);
    let reread: MailboxState = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(reread, pair.state);
    for header in value["messages"].as_array_mut().unwrap() {
        header.as_object_mut().unwrap().remove("to_role");
    }
    let without_roles: MailboxState = serde_json::from_value(value).unwrap();
    assert_eq!(
        serde_json::to_value(without_roles).unwrap()["schema_version"],
        2
    );
    // A header carrying the sender's reply role needs version 4: a version 3
    // reader would fail to parse the field instead of refusing it as newer.
    let mut stamped = plain("a", common::B_NAME, "stamped");
    stamped.from_role = Some("head:supervisor-main".into());
    pair.try_send(stamped, t(104)).unwrap();
    let value = serde_json::to_value(&pair.state).unwrap();
    assert_eq!(value["schema_version"], 4);
    let reread: MailboxState = serde_json::from_value(value).unwrap();
    assert_eq!(reread, pair.state);
}

/// A binding no longer keeps the head's native handle (a Codex thread id; the
/// session's identifiers live in its Identity record): a snapshot written
/// while it did still reads, and is written back without the field.
#[test]
fn a_snapshot_whose_bindings_still_carry_a_handle_reads_and_is_written_back_without_it() {
    let state = populated_state();
    let mut old = serde_json::to_value(&state).unwrap();
    let bindings = match &mut old["bindings"] {
        serde_json::Value::Object(map) => map.values_mut().collect::<Vec<_>>(),
        serde_json::Value::Array(list) => list.iter_mut().collect(),
        other => panic!("bindings are a map or a list: {other}"),
    };
    assert!(!bindings.is_empty());
    for binding in bindings {
        binding["handle"] = serde_json::json!("thread-2");
    }
    let restored: MailboxState = serde_json::from_value(old).unwrap();
    assert_eq!(restored, state);
    let written = serde_json::to_string(&restored).unwrap();
    assert!(!written.contains("thread-2"), "{written}");
}

/// Unflagged use must write records an older binary can still load: the ack
/// fields exist only while a flagged message or its watch is held.
#[test]
fn a_snapshot_without_ack_fields_loads_and_writes_back_unchanged() {
    let text = serde_json::to_string(&populated_state()).unwrap();
    assert!(!text.contains("ack_watch"), "{text}");
    assert!(!text.contains("ack_within_sec"), "{text}");

    let restored: MailboxState = serde_json::from_str(&text).unwrap();

    assert_eq!(serde_json::to_string(&restored).unwrap(), text);
}

#[test]
fn a_state_holding_a_flagged_message_and_its_watch_survives_a_json_round_trip() {
    let mut pair = common::Pair::new(t(0));
    let mut req = plain("a", common::B_NAME, "please read");
    req.need_ack = Some(600);
    let id = pair.try_send(req, t(1)).unwrap().id;
    pair.deliver("b", t(2));
    pair.sweep(common::Pair::after(t(2), 600));

    let text = serde_json::to_string(&pair.state).unwrap();
    assert!(text.contains("\"ack_watch\"") && text.contains("\"ack_within_sec\":600"));
    let restored: MailboxState = serde_json::from_str(&text).unwrap();

    assert_eq!(restored, pair.state);
    assert_eq!(restored.ack_watches().next().unwrap().id, id);
}

#[test]
fn a_watch_and_a_notice_written_without_a_recipient_label_still_read() {
    let mut pair = common::Pair::new(t(0));
    let mut req = plain("a", common::B_NAME, "please read");
    req.need_ack = Some(600);
    pair.try_send(req, t(1)).unwrap();
    pair.deliver("b", t(2));
    pair.sweep(common::Pair::after(t(2), 600));
    assert!(pair.state.notices().next().is_some());

    let text = serde_json::to_string(&pair.state).unwrap();
    assert!(!text.contains("to_label"), "{text}");
    let restored: MailboxState = serde_json::from_str(&text).unwrap();

    assert_eq!(restored, pair.state);
    assert_eq!(restored.ack_watches().next().unwrap().to_label, None);
    assert_eq!(restored.notices().next().unwrap().to_label, None);
}
