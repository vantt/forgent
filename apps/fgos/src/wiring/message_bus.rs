//! What the host sends over message-bus ([`send`]) and takes from it.
//!
//! `fgos internal message-bus deliver --channel <name> --dir <project>` is the door the message-bus process hands
//! arriving items to. Items come one per line on standard input and every one is answered with one line; the module
//! of the channel is the receiver. The contract is `packages/message-bus/contracts/channels.v1.json`.

mod declared;
mod mail;
mod notice;
pub mod send;
mod status;
mod store_sync;

use fgos_message_bus::fanout::{fan_out, Subscriber, Take};
use fgos_message_bus::item::{channel, Answer, Item, Kind, Refusal, Reply};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};

/// More than one batch can hold; what a caller writes beyond it is not read.
const MAX_INPUT_BYTES: u64 = 4 * 1024 * 1024;

pub fn internal(args: &[String]) -> i32 {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (name, dir) = match words[..] {
        ["deliver", "--channel", name, "--dir", dir] => (name, dir),
        ["events"] => return declared::show(false),
        ["events", "--json"] => return declared::show(true),
        ["announce", "--dir", dir] => {
            send::announce(Path::new(dir));
            return 0;
        }
        _ => {
            eprintln!(
                "usage: fgos internal message-bus deliver --channel <name> --dir <project> | announce --dir <project> | events [--json]"
            );
            return 2;
        }
    };
    let input = std::io::stdin().lock().take(MAX_INPUT_BYTES);
    let mut failed = false;
    // Each line is written when it is known: a merged receiver says `began` while it still works.
    let mut write = |reply: Reply| {
        let line = serde_json::to_string(&reply).expect("a reply is strings and JSON");
        failed |= writeln!(std::io::stdout(), "{line}").is_err();
    };
    let (dir, batch) = (PathBuf::from(dir), items(input));
    // An answer of these two channels carries a body, so their receiver writes whole reply lines.
    if name == "fleet-query" || name == "fleet-command" {
        let items: Vec<&Item> = batch.iter().filter(|item| item.channel == name).collect();
        crate::wiring::fleet::deliver(name, &dir, &items, &mut write);
        for item in batch.iter().filter(|item| item.channel != name) {
            write(Answer::refusal(&item.id, Refusal::UnknownChannel).into());
        }
    } else {
        deliver(name, &dir, &batch, &mut |answer| write(answer.into()));
    }
    i32::from(failed)
}

/// The items of `input`. A line that is no item has no id to answer; it is reported and left out.
fn items(input: impl BufRead) -> Vec<Item> {
    input
        .lines()
        .map_while(Result::ok)
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            serde_json::from_str(&line)
                .map_err(|why| eprintln!("fgos internal message-bus deliver: not an item: {why}"))
                .ok()
        })
        .collect()
}

/// Answers every item. An item of another channel than the one named, and any item of a channel this release does
/// not know, is answered `unknown-channel`.
fn deliver(name: &str, dir: &Path, items: &[Item], emit: &mut dyn FnMut(Answer)) {
    let (known, other): (Vec<&Item>, Vec<&Item>) = items
        .iter()
        .partition(|item| channel(name).is_some() && item.channel == name);
    for item in other {
        emit(Answer::refusal(&item.id, Refusal::UnknownChannel));
    }
    let answers = match name {
        "store-sync" => store_sync::deliver(dir, &known),
        "mail" => mail::deliver(dir, &known),
        _ if channel(name).is_some_and(|row| row.kind == Some(Kind::Event)) => {
            return publish(name, dir, &known, emit)
        }
        // A query or a command has no receiver in this release yet, so the bus answers it `not-ready`.
        _ => Vec::new(),
    };
    answers.into_iter().for_each(emit);
}

/// Hands an event to every subscriber of its channel that wants its name, as the receivers declare themselves.
fn publish(name: &str, dir: &Path, items: &[&Item], emit: &mut dyn FnMut(Answer)) {
    let watcher = |items: &[&Item], emit: &mut dyn FnMut(Answer)| notice::deliver(dir, items, emit);
    let identity = |items: &[&Item], emit: &mut dyn FnMut(Answer)| {
        status::deliver(items).into_iter().for_each(emit)
    };
    let known: [(&str, &Take<'_>); 2] = [("watcher", &watcher), ("identity", &identity)];
    let subscribers: Vec<Subscriber<'_>> = declared::declared()
        .subscriptions
        .iter()
        .filter(|wanted| wanted.channel() == name)
        .filter_map(|wanted| {
            let &(_, take) = known
                .iter()
                .find(|(known, _)| *known == wanted.subscriber)?;
            Some(Subscriber {
                name: &wanted.subscriber,
                names: &wanted.names,
                take,
            })
        })
        .collect();
    fan_out(&subscribers, items, emit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_of_the_batch_is_answered_by_its_channel() {
        let line = |id: &str, channel: &str| {
            format!(
                r#"{{"v":1,"id":"{id}","channel":"{channel}","createdAtMs":1,"deadlineMs":2,"body":{{}}}}"#
            )
        };
        let input = format!(
            "{}\nnot an item\n{}\n",
            line("a", "mail"),
            line("b", "broadcast")
        );
        let batch = items(input.as_bytes());
        let answered = |name: &str| -> Vec<(String, String)> {
            let mut answers = Vec::new();
            deliver(name, Path::new("/project"), &batch, &mut |answer| {
                answers.push((answer.id, answer.answer));
            });
            answers
        };
        let pair = |id: &str, answer: &str| (id.to_owned(), answer.to_owned());
        assert_eq!(
            answered("mail"),
            [pair("b", "unknown-channel"), pair("a", "not-ready")]
        );
        assert_eq!(
            answered("video"),
            [pair("a", "unknown-channel"), pair("b", "unknown-channel")]
        );
    }
}
