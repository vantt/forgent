//! Stands in for two programs, by its arguments. `status --json`: `tailscale`, printing the file
//! `MBUS_TAILSCALE_STATUS` names. `internal message-bus deliver ...`: a release's `fgos`, appending each item to
//! `delivered.jsonl` in the project and answering it.

use std::io::{BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "status") {
        let file = std::env::var_os("MBUS_TAILSCALE_STATUS").expect("the status file is named");
        print!("{}", std::fs::read_to_string(file).expect("status file"));
        return;
    }
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("delivered.jsonl")
        .expect("delivered.jsonl");
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let item: serde_json::Value = serde_json::from_str(&line).expect("an item");
        // One write, so deliveries of two channels running at once never split each other's lines.
        log.write_all(format!("{line}\n").as_bytes()).expect("log");
        let word = match item["channel"].as_str() {
            Some("mail") => "received",
            _ => "done",
        };
        let answer = serde_json::json!({ "id": item["id"], "answer": word });
        writeln!(out, "{answer}").expect("answer");
    }
}
