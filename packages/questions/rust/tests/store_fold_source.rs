//! The fold over a read in the store's order (including two machines answering before they sync). The Observe
//! record source over it is the host's adapter and is proven in `apps/fgos/src/wiring/metrics_sources.rs`.

use fgos_questions::record::{ACKED, ANSWERED, ASKED, CANCELLED};
use fgos_questions::store::{fold, LoggedEvent, State};
use serde_json::{json, Value};

fn ev(event_type: &str, payload: Value) -> LoggedEvent {
    LoggedEvent {
        event_type: event_type.into(),
        payload,
    }
}

fn asked(id: &str) -> LoggedEvent {
    ev(
        ASKED,
        json!({
            "id": id, "askedAt": "2026-11-18T01:00:00.000Z",
            "asker": { "sessionId": "m-1/a", "handle": "a-handle", "roles": ["head:coder-x", "work:tsk-1"], "persona": "coder", "pane": "p1", "machine": "m-1" },
            "stage": "planning", "ref": { "value": "plan:p", "branch": "work", "commit": "abcdef1" },
            "headline": "h", "blocks": "b",
            "parts": { "what": "w", "cause": "c", "options": [], "recommendation": "", "scope": { "allows": "x", "forbids": "y" } },
            "migrated": false
        }),
    )
}

fn answered(id: &str, text: &str, at: &str) -> LoggedEvent {
    ev(
        ANSWERED,
        json!({ "id": id, "text": text, "by": "owner", "via": "secretary", "answeredAt": at }),
    )
}

#[test]
fn the_first_answer_in_the_stores_order_wins_and_the_other_is_a_conflict_whatever_the_clocks_say() {
    // Machine B's answer is first in the store's order though A's answeredAt is earlier.
    let events = vec![
        asked("q-a1"),
        answered("q-a1", "from B", "2026-11-18T03:00:00.000Z"),
        answered("q-a1", "from A", "2026-11-18T02:00:00.000Z"),
    ];
    let folded = fold(&events);
    let q = folded.get("q-a1").unwrap();
    assert_eq!(q.state, State::Answered);
    assert_eq!(q.answer.as_ref().unwrap().text.as_deref(), Some("from B"));
    assert_eq!(q.conflicts.len(), 1);
    assert_eq!(q.conflicts[0].text.as_deref(), Some("from A"));
}

#[test]
fn a_record_that_does_not_fit_the_state_is_ignored_by_the_fold() {
    let at = "2026-11-18T04:00:00.000Z";
    let events = vec![
        ev(ACKED, json!({ "id": "q-a1", "by": "x", "at": at })), // before the ask
        answered("q-a1", "early", at),                           // before the ask
        asked("q-a1"),
        ev(ACKED, json!({ "id": "q-a1", "by": "x", "at": at })), // not answered yet
        ev(
            CANCELLED,
            json!({ "id": "q-a1", "by": "x", "reason": "r", "at": at }),
        ),
        answered("q-a1", "late", at), // cancelled
        ev(ACKED, json!({ "id": "q-a1", "by": "x", "at": at })),
        ev("question.unknown", json!({})),
        ev(ASKED, json!({ "id": "q-bad" })),
    ];
    let folded = fold(&events);
    let q = folded.get("q-a1").unwrap();
    assert_eq!(q.state, State::Cancelled);
    assert!(q.answer.is_none() && q.acked.is_none() && q.conflicts.is_empty());
    assert!(folded.get("q-bad").is_none());
    assert_eq!(folded.questions().count(), 1);
}
