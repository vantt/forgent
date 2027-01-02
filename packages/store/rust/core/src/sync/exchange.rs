//! What one clone tells another and what it answers. Every message may be lost, repeated or reordered: nothing here
//! remembers a message, and the next comparison of numbers asks again for what is still lacking.
use crate::{
    envelope::{sha256, Envelope},
    error::Error,
    ledger::stream_key,
    order::Positions,
    ports::peers::Message,
    sync::{
        closing::Closings,
        intake::{self, Context},
        Change, CloneIds, LedgerCopy,
    },
};
use std::collections::BTreeMap;

/// The highest number of `writer` held without a gap; a waived number is no gap when something held follows it.
pub fn reach(copy: &LedgerCopy, closings: &Closings, writer: &str) -> u64 {
    let highest = copy.highest(writer);
    let mut reach = copy.covered(writer);
    let mut at = reach;
    while at < highest {
        at += 1;
        if copy.events.contains_key(&(writer.to_owned(), at)) {
            reach = at;
        } else if !closings.waives(writer, at) {
            break;
        }
    }
    reach
}

/// One hash over every number of `writer` up to `upto`. Comparing the last event alone would miss two copies that
/// parted earlier and were then given the same later event.
pub fn digest(copy: &LedgerCopy, writer: &str, upto: u64) -> String {
    let mut text = String::new();
    for number in 1..=upto {
        text.push_str(copy.hash_at(writer, number).unwrap_or("-"));
        text.push('\n');
    }
    sha256(text.as_bytes())
}

/// What this clone has: the numbers, and the digest up to each.
pub fn numbers(copy: &LedgerCopy) -> Message {
    let closings = Closings::of(copy);
    let mut held = Positions::new();
    let mut hashes = BTreeMap::new();
    for writer in copy.writers() {
        let reach = reach(copy, &closings, &writer);
        if reach > 0 {
            hashes.insert(writer.clone(), digest(copy, &writer, reach));
            held.insert(writer, reach);
        }
    }
    Message::Numbers { held, hashes }
}

/// What the numbers do not show, so it has to travel by itself until it reaches the clone that answers for its id:
/// set aside events no closing has settled, and events held above a gap. A writer whose disk went back cannot learn
/// from numbers that another clone holds its event number 3 when both hold only number 1 without a gap.
fn unsettled(copy: &LedgerCopy, closings: &Closings) -> Vec<Envelope> {
    let aside = copy.set_aside.values().filter(|e| {
        let writer = stream_key(e);
        e.seq > copy.dropped(&writer)
            && !closings.retired(copy, &e.h)
            && !copy.holds(&writer, e.seq, &e.h)
    });
    let above = copy.writers().into_iter().flat_map(|writer| {
        let from = reach(copy, closings, &writer) + 1;
        copy.events
            .range((writer.clone(), from)..=(writer, u64::MAX))
            .map(|(_, e)| e)
    });
    aside.chain(above).cloned().collect()
}

/// What to ask of a clone that holds `held`: what follows this copy's numbers, and everything of a writer whose
/// events up to the other's number differ.
pub fn wants(
    copy: &LedgerCopy,
    held: &Positions,
    hashes: &BTreeMap<String, String>,
) -> Vec<Message> {
    let closings = Closings::of(copy);
    let mut wants = Vec::new();
    for (writer, theirs) in held {
        let ours = reach(copy, &closings, writer);
        let from = if *theirs > ours {
            ours + 1
        } else if hashes.get(writer) != Some(&digest(copy, writer, *theirs)) {
            1
        } else {
            continue;
        };
        wants.push(Message::Want {
            writer: writer.clone(),
            from,
        });
    }
    wants
}

/// The events of `writer` from `from`, behind the floor when the floor has replaced some of them.
pub fn give(copy: &LedgerCopy, writer: &str, from: u64) -> Vec<Message> {
    let mut messages = Vec::new();
    if let Some(floor) = copy.floor.as_ref().filter(|_| copy.covered(writer) >= from) {
        messages.push(Message::Floor {
            floor: Box::new(floor.clone()),
        });
    }
    let events: Vec<Envelope> = copy
        .events
        .range((writer.to_owned(), from)..=(writer.to_owned(), u64::MAX))
        .map(|(_, e)| e.clone())
        .collect();
    if !events.is_empty() {
        messages.push(Message::Events { events });
    }
    messages
}

/// What a comparison or a request is answered with: nothing is written for either.
pub fn answer(copy: &LedgerCopy, message: &Message) -> Vec<Message> {
    match message {
        Message::Numbers { held, hashes } => {
            let mut replies = wants(copy, held, hashes);
            let events = unsettled(copy, &Closings::of(copy));
            if !events.is_empty() {
                replies.push(Message::Events { events });
            }
            replies
        }
        Message::Want { writer, from } => give(copy, writer, *from),
        Message::Events { .. } | Message::Floor { .. } => Vec::new(),
    }
}

/// Handles one message about one ledger: the change to commit, and what to send back to the sender.
pub fn receive(
    context: &mut Context<'_>,
    ids: &mut CloneIds,
    copy: &mut LedgerCopy,
    message: &Message,
) -> Result<(Change, Vec<Message>), Error> {
    Ok(match message {
        Message::Numbers { .. } | Message::Want { .. } => {
            (Change::default(), answer(copy, message))
        }
        Message::Events { events } => (intake::events(context, ids, copy, events)?, Vec::new()),
        Message::Floor { floor } => (intake::floor(context, ids, copy, floor)?, Vec::new()),
    })
}
