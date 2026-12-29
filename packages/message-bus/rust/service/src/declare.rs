//! Event names and subscriptions, as their producers and receivers declare them. The bus keeps no list of its own:
//! whoever builds a program hands the declarations in.

use serde::Deserialize;

/// One event name a producer declares.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Event {
    pub name: String,
    pub channel: String,
}

/// What one receiver wants of one channel. No names means every name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Subscription {
    pub subscriber: String,
    pub channel: String,
    #[serde(default)]
    pub names: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Declared {
    pub events: Vec<Event>,
    pub subscriptions: Vec<Subscription>,
}

impl Declared {
    /// Reads the producers' and the receivers' contract files.
    pub fn parse(events: &[&str], subscriptions: &[&str]) -> Result<Self, serde_json::Error> {
        #[derive(Deserialize)]
        struct Events {
            events: Vec<Event>,
        }
        #[derive(Deserialize)]
        struct Subscriptions {
            subscriptions: Vec<Subscription>,
        }
        let mut declared = Self::default();
        for text in events {
            declared
                .events
                .extend(serde_json::from_str::<Events>(text)?.events);
        }
        for text in subscriptions {
            declared
                .subscriptions
                .extend(serde_json::from_str::<Subscriptions>(text)?.subscriptions);
        }
        Ok(declared)
    }

    pub fn event(&self, name: &str) -> Option<&Event> {
        self.events.iter().find(|event| event.name == name)
    }
}
