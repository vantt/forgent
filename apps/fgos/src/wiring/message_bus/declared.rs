//! The event names and subscriptions this release is built with, each from its owner's contract, and the read-only
//! view of them beside what the running bus has counted: `fgos internal message-bus events [--json]`.

use fgos_message_bus::declare::Declared;
use serde_json::{json, Value};
use std::sync::OnceLock;

macro_rules! contract {
    ($path:literal) => {
        include_str!(concat!("../../../../../packages/", $path))
    };
}

/// The names this program sends; each producer's contract declares it.
pub(super) const MAIN_MOVED: &str = "land.main-moved";
pub(super) const QUESTION_ANSWERED: &str = "questions.answered";
pub(super) const PRESENCE: &str = "identity.presence";

pub(super) fn declared() -> &'static Declared {
    static DECLARED: OnceLock<Declared> = OnceLock::new();
    DECLARED.get_or_init(|| {
        Declared::parse(
            &[
                contract!("message-bus/contracts/bus-events.v1.json"),
                contract!("land/contracts/bus-events.v1.json"),
                contract!("questions/contracts/bus-events.v1.json"),
                contract!("identity/contracts/bus-events.v1.json"),
            ],
            &[
                contract!("identity/contracts/bus-subscriptions.v1.json"),
                include_str!("../../../contracts/bus-subscriptions.v1.json"),
            ],
        )
        .expect("the declarations are part of this build")
    })
}

/// The declared map: each name with its channel, producer and subscribers, flagging a name nobody subscribes to and
/// a subscribed name nobody produces.
fn map(declared: &Declared, counts: &Value) -> Value {
    let mut names: Vec<&str> = declared
        .events
        .iter()
        .map(|event| event.name.as_str())
        .chain(
            declared
                .subscriptions
                .iter()
                .flat_map(|wanted| wanted.names.iter().map(String::as_str)),
        )
        .collect();
    names.sort_unstable();
    names.dedup();
    names
        .into_iter()
        .map(|name| {
            let event = declared.event(name);
            let subscribers: Vec<&str> = declared
                .subscriptions
                .iter()
                .filter(|wanted| match event {
                    Some(event) if wanted.names.is_empty() => wanted.channel() == event.channel(),
                    _ => wanted.names.iter().any(|held| held == name),
                })
                .map(|wanted| wanted.subscriber.as_str())
                .collect();
            let flag = match (event, subscribers.is_empty()) {
                (None, _) => Some("no-producer"),
                (Some(_), true) => Some("no-subscriber"),
                _ => None,
            };
            json!({
                "name": name,
                "channel": event.map(|event| event.channel()),
                // A name is `<producer>.<fact>`.
                "producer": event.and_then(|_| name.split_once('.')).map(|(by, _)| by),
                "subscribers": subscribers,
                "flag": flag,
                "counts": counts.get(name),
            })
        })
        .collect::<Vec<_>>()
        .into()
}

pub(super) fn show(as_json: bool) -> i32 {
    let status: Value = std::fs::read(
        fgos_holder_lock::state_root()
            .0
            .join("message-bus")
            .join("status.json"),
    )
    .ok()
    .and_then(|bytes| serde_json::from_slice(&bytes).ok())
    .unwrap_or(Value::Null);
    let events = map(declared(), &status["events"]);
    if as_json {
        println!("{}", json!({ "atMs": status["atMs"], "events": events }));
        return 0;
    }
    for event in events.as_array().into_iter().flatten() {
        let text = |key: &str| event[key].as_str().unwrap_or("-").to_owned();
        let count = |key: &str| event["counts"][key].as_u64().unwrap_or(0);
        println!(
            "{} channel={} producer={} subscribers={} sent={} delivered={} filtered={} failed={} lastMs={} {}",
            text("name"),
            text("channel"),
            text("producer"),
            event["subscribers"],
            count("sent"),
            count("delivered"),
            count("filtered"),
            count("failed"),
            count("lastMs"),
            event["flag"].as_str().unwrap_or(""),
        );
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_declared_name_has_a_producer_and_a_subscriber_and_the_map_flags_one_that_does_not() {
        let flags = |declared: &Declared| -> Vec<(Value, Value)> {
            map(declared, &Value::Null)
                .as_array()
                .unwrap()
                .iter()
                .map(|event| (event["name"].clone(), event["flag"].clone()))
                .collect()
        };
        assert!(flags(declared()).iter().all(|(_, flag)| flag.is_null()));
        for name in [
            MAIN_MOVED,
            QUESTION_ANSWERED,
            PRESENCE,
            fgos_message_bus::declare::LINK_EVENT,
        ] {
            assert!(declared().event(name).is_some(), "{name}");
        }
        for event in &declared().events {
            let row = fgos_message_bus::item::channel(event.channel()).expect("a declared channel");
            assert!(event.name.contains('.') && row.kind.is_some());
        }
        let loose = Declared::parse(
            &[r#"{"events":[{"name":"a.unheard"}]}"#],
            &[r#"{"subscriptions":[{"subscriber":"s","names":["b.unsaid"]}]}"#],
        )
        .unwrap();
        assert_eq!(
            flags(&loose),
            [
                (json!("a.unheard"), json!("no-subscriber")),
                (json!("b.unsaid"), json!("no-producer"))
            ]
        );
    }
}
