//! What another machine may reach is closed and reviewed: a change of the list, of an operation's local verb or of
//! the command channels fails here.

use fgos_fleet_coordination::declare::{Catalog, Kind};
use serde_json::Value;

const HEAD_PERMISSIONS: &str =
    include_str!("../../../session-host/contracts/head-permissions.v1.json");
const CHANNELS: &str = include_str!("../../../message-bus/contracts/channels.v1.json");

#[test]
fn the_remote_list_holds_exactly_the_reviewed_operations() {
    let catalog = Catalog::built_in();
    let listed: Vec<(&str, Kind)> = catalog
        .listed()
        .map(|o| (o.name.as_str(), o.kind))
        .collect();
    assert_eq!(
        listed,
        [
            ("config.effective", Kind::Query),
            ("distribution.running-builds", Kind::Query),
            ("session-host.sessions", Kind::Query),
            ("session-host.start", Kind::Command),
            ("session-host.stop", Kind::Command),
            ("session-host.ticket", Kind::Query),
            ("supervision.open-plans", Kind::Query),
            ("supervision.room", Kind::Query),
        ]
    );
}

#[test]
fn a_declared_operation_that_is_not_listed_is_not_callable() {
    let declared =
        r#"{"operations":[{"name":"x.y","kind":"query","meaning":"m","args":[],"answer":[]}]}"#;
    let catalog = Catalog::parse(&[declared], r#"{"operations":[]}"#).unwrap();
    assert!(catalog.callable("x.y").is_none());
    assert!(Catalog::parse(&[declared], r#"{"operations":["x.z"]}"#).is_err());
}

#[test]
fn no_listed_operation_runs_or_reads_a_closed_or_cage_verb() {
    let table: Value = serde_json::from_str(HEAD_PERMISSIONS).unwrap();
    let closed: Vec<Vec<&str>> = ["closedReads", "cageReads"]
        .iter()
        .flat_map(|list| table[*list].as_array().unwrap())
        .map(|row| row["prefix"].as_str().unwrap().split_whitespace().collect())
        .collect();
    assert!(!closed.is_empty());
    for operation in Catalog::built_in().listed() {
        if let Some(verb) = &operation.verb {
            // As permissions match it: a row holds every argv whose leading words equal its prefix.
            let words: Vec<&str> = verb.split_whitespace().collect();
            assert!(
                !closed.iter().any(|prefix| words.starts_with(prefix)),
                "{}",
                operation.name
            );
        }
    }
}

#[test]
fn the_only_command_channel_is_fleet_command_with_its_receiver_and_reason() {
    let table: Value = serde_json::from_str(CHANNELS).unwrap();
    let commands: Vec<&Value> = table["channels"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["type"] == "command")
        .collect();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0]["name"], "fleet-command");
    assert_eq!(commands[0]["receiver"], "fleet-coordination");
    assert!(commands[0]["reason"]
        .as_str()
        .is_some_and(|r| !r.is_empty()));
}
