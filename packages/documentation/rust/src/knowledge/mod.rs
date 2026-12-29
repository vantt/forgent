//! The knowledge registry: topics, the docs that fill each topic's role slots, and the captures that justified
//! them. Its truth is the `topic.*`, `doc.*` and `capture.handoff` events of the project stream; the view is their
//! fold (`fold`), and a write is one event appended after the fold accepts it (`writer`). The registry owns no
//! stream of its own and the event payloads keep the shape they have always had.
//!
//! Beside the registry sit what is read off it: its lints (`lints`), and the two generated indexes of the docs
//! tree, the end-user docs index (`enduser_index`) and the decisions index (`decision_index`).

pub mod decision_index;
pub mod enduser_index;
pub mod fold;
pub mod lints;
pub mod resolve;
pub mod view;
pub mod writer;

use serde_json::Value;

/// The stream the registry's events travel in, shared with the work items that capture handoffs name.
pub const STREAM: &str = "project:documentation";

/// The events the registry owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventKind {
    TopicRegister,
    TopicRename,
    TopicSplit,
    TopicMerge,
    TopicRetire,
    DocReserve,
    DocRegister,
    DocMarkRendered,
    DocPromote,
    DocDemote,
    DocSupersede,
    DocRetire,
    DocAttest,
    DocPathMove,
    CaptureHandoff,
}

impl EventKind {
    pub const ALL: [EventKind; 15] = [
        EventKind::TopicRegister,
        EventKind::TopicRename,
        EventKind::TopicSplit,
        EventKind::TopicMerge,
        EventKind::TopicRetire,
        EventKind::DocReserve,
        EventKind::DocRegister,
        EventKind::DocMarkRendered,
        EventKind::DocPromote,
        EventKind::DocDemote,
        EventKind::DocSupersede,
        EventKind::DocRetire,
        EventKind::DocAttest,
        EventKind::DocPathMove,
        EventKind::CaptureHandoff,
    ];

    /// The event type as the stream stores it.
    pub fn as_str(self) -> &'static str {
        match self {
            EventKind::TopicRegister => "topic.register",
            EventKind::TopicRename => "topic.rename",
            EventKind::TopicSplit => "topic.split",
            EventKind::TopicMerge => "topic.merge",
            EventKind::TopicRetire => "topic.retire",
            EventKind::DocReserve => "doc.reserve",
            EventKind::DocRegister => "doc.register",
            EventKind::DocMarkRendered => "doc.mark-rendered",
            EventKind::DocPromote => "doc.promote",
            EventKind::DocDemote => "doc.demote",
            EventKind::DocSupersede => "doc.supersede",
            EventKind::DocRetire => "doc.retire",
            EventKind::DocAttest => "doc.attest",
            EventKind::DocPathMove => "doc.path-move",
            EventKind::CaptureHandoff => "capture.handoff",
        }
    }

    pub fn parse(event_type: &str) -> Option<EventKind> {
        EventKind::ALL
            .into_iter()
            .find(|k| k.as_str() == event_type)
    }
}

/// One event of the stream as the fold reads it. Events of other kinds may be handed in; the fold passes them.
#[derive(Debug, Clone, PartialEq)]
pub struct KnowledgeEvent {
    pub event_type: String,
    pub payload: Value,
    /// The event's timestamp; the view's `createdAt` and `updatedAt` carry it.
    pub ts: String,
}

/// An event the registry's rules refuse, with the sentence that says which rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub message: String,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refusal {}

/// Answers whether a request item exists: a capture handoff names the admission request item its material went to.
pub trait RequestItems {
    fn exists(&self, id: &str) -> bool;
}

impl<F: Fn(&str) -> bool> RequestItems for F {
    fn exists(&self, id: &str) -> bool {
        self(id)
    }
}
