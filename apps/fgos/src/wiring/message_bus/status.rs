//! The `status` channel's receiver (Identity): what another machine says of itself, and what this bus says of the
//! link to it, go into the live machine register. The register is the only copy.

use fgos_identity::live;
use fgos_message_bus::item::{Answer, Item};
use std::path::Path;

pub(super) fn deliver(items: &[&Item]) -> Vec<Answer> {
    let state = fgos_holder_lock::state_root().0;
    items.iter().map(|item| take(&state, item)).collect()
}

fn take(state: &Path, item: &Item) -> Answer {
    let (answer, code) = match note(state, item) {
        Ok(()) => ("done", None),
        Err(code) => ("refused", Some(code.to_owned())),
    };
    Answer {
        id: item.id.clone(),
        answer: answer.to_owned(),
        code,
    }
}

fn note(state: &Path, item: &Item) -> Result<(), &'static str> {
    let machine = item.from.as_deref().ok_or("invalid-status")?;
    let body = item.body.as_object().ok_or("invalid-status")?;
    let text = |key: &str| body.get(key).and_then(|value| value.as_str());
    match text("kind") {
        Some("link") => {
            let up = body.get("up").and_then(|value| value.as_bool());
            live::note_link(state, machine, up.ok_or("invalid-status")?).map_err(|r| r.reason)
        }
        Some("presence") => {
            let mut fields = body.clone();
            fields.retain(|key, _| !matches!(key.as_str(), "kind" | "run" | "handle"));
            let status = live::Status {
                run: text("run").ok_or("invalid-status")?.to_owned(),
                sent_at_ms: item.created_at_ms,
                fields: fields.into(),
            };
            let handle = text("handle").ok_or("invalid-status")?;
            live::note_status(state, machine, handle, status)
                .map(|_| ())
                .map_err(|r| r.reason)
        }
        // A kind a newer machine says is not this register's: ignored, not refused.
        Some(_) => Ok(()),
        None => Err("invalid-status"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_machines_status_and_its_link_state_reach_the_live_register() {
        let state = std::env::temp_dir().join(format!("fgos-bus-status-{}", std::process::id()));
        std::fs::create_dir_all(&state).unwrap();
        let item = |body: serde_json::Value| Item {
            v: 1,
            id: "s".into(),
            channel: "broadcast".into(),
            to: None,
            from: Some("other-abcdef".into()),
            clone: None,
            to_clone: None,
            catch_up: false,
            cancels: None,
            name: None,
            level: None,
            created_at_ms: 7,
            deadline_ms: 8,
            body,
        };
        let said = |body| take(&state, &item(body)).answer;
        assert_eq!(
            said(json!({"kind":"presence","run":"boot","handle":"other","seq":3})),
            "done"
        );
        assert_eq!(said(json!({"kind":"link","up":false})), "done");
        // A kind this release does not know is ignored; a body with none is no status.
        assert_eq!(said(json!({"kind":"weather"})), "done");
        assert_eq!(said(json!({})), "refused");
        let held = live::read(&state, "other-abcdef").unwrap();
        assert_eq!(held.handle.as_deref(), Some("other"));
        assert!(!held.link.unwrap().up);
        let status = held.status.unwrap().status;
        assert_eq!((status.sent_at_ms, status.fields), (7, json!({"seq":3})));
        let _ = std::fs::remove_dir_all(&state);
    }
}
