//! `fgos internal message-bus deliver --channel <name> --dir <project>`: the door the message-bus process hands
//! arriving items to. Items come one per line on standard input and every one is answered with one line; the module
//! of the channel is the receiver. The contract is `packages/message-bus/contracts/channels.v1.json`.

mod mail;
mod notice;
mod status;

use fgos_message_bus::item::{channel, Answer, Item, Refusal};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};

/// More than one batch can hold; what a caller writes beyond it is not read.
const MAX_INPUT_BYTES: u64 = 4 * 1024 * 1024;

pub fn internal(args: &[String]) -> i32 {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let ["deliver", "--channel", name, "--dir", dir] = words[..] else {
        eprintln!("usage: fgos internal message-bus deliver --channel <name> --dir <project>");
        return 2;
    };
    let input = std::io::stdin().lock().take(MAX_INPUT_BYTES);
    let mut out = std::io::stdout().lock();
    for answer in deliver(name, &PathBuf::from(dir), &items(input)) {
        let line = serde_json::to_string(&answer).expect("an answer is three strings");
        if writeln!(out, "{line}").is_err() {
            return 1;
        }
    }
    0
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

/// One answer per item. An item of another channel than the one named, and any item of a channel this release does
/// not know, is answered `unknown-channel`.
fn deliver(name: &str, dir: &Path, items: &[Item]) -> Vec<Answer> {
    let (known, other): (Vec<&Item>, Vec<&Item>) = items
        .iter()
        .partition(|item| channel(name).is_some() && item.channel == name);
    let mut answers: Vec<Answer> = other
        .iter()
        .map(|item| Answer::refusal(&item.id, Refusal::UnknownChannel))
        .collect();
    answers.extend(match name {
        "mail" => mail::deliver(dir, &known),
        "notice" => notice::deliver(dir, &known),
        "status" => status::deliver(dir, &known),
        _ => Vec::new(),
    });
    answers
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
            line("b", "notice")
        );
        let batch = items(input.as_bytes());
        let answered = |name: &str| -> Vec<(String, String)> {
            deliver(name, Path::new("/project"), &batch)
                .into_iter()
                .map(|answer| (answer.id, answer.answer))
                .collect()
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
