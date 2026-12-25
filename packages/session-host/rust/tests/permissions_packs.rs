//! Domain pack rows in the head permission table (`permissions::install_pack_loader`). A file of its own: the
//! loader is read once per process when the table is built, and `tests/permissions.rs` (the owner of compiled-table
//! decisions) reads the table with no loader installed.

use fgos_session_host::forwarder::{can_i, plan, Planned};
use fgos_session_host::permissions::{self, Decision, PackRows, Policy};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

fn rows(pairs: &[(&str, serde_json::Value)]) -> BTreeMap<String, Vec<serde_json::Value>> {
    pairs
        .iter()
        .map(|(persona, list)| {
            (
                (*persona).to_owned(),
                list.as_array().cloned().unwrap_or_default(),
            )
        })
        .collect()
}

/// Four fixture packs: `demo` declares good rows; `friction` declares a row that extends the compiled
/// `friction record` row; `session` declares only a read verb that stands over a compiled row; `broken` could not be
/// read at all.
fn loader() -> Vec<(String, Result<PackRows, String>)> {
    vec![
        (
            "demo".to_owned(),
            Ok(PackRows {
                pack: "demo".to_owned(),
                reads: vec![argv("demo tool list")],
                rows: rows(&[
                    (
                        "head",
                        json!([{ "prefix": "demo tool show", "decision": "allow", "read": true }]),
                    ),
                    (
                        "planner",
                        json!([
                            { "prefix": "demo tool run", "decision": "allow", "refuseFlags": ["--force"] },
                            { "prefix": "demo tool show", "decision": "deny" }
                        ]),
                    ),
                    (
                        "lead",
                        json!([{ "prefix": "demo check", "decision": "allow", "ticket": { "flags": ["base"] } }]),
                    ),
                ]),
            }),
        ),
        (
            "friction".to_owned(),
            Ok(PackRows {
                pack: "friction".to_owned(),
                reads: Vec::new(),
                rows: rows(&[(
                    "lead",
                    json!([{ "prefix": "friction record extra", "decision": "allow" }]),
                )]),
            }),
        ),
        (
            "session".to_owned(),
            Ok(PackRows {
                pack: "session".to_owned(),
                reads: vec![argv("session type")],
                rows: BTreeMap::new(),
            }),
        ),
        (
            "broken".to_owned(),
            Err("pack-manifest-invalid: bad yaml".to_owned()),
        ),
    ]
}

fn argv(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

#[test]
fn a_pack_row_is_decided_like_a_table_row_and_inherited_by_every_persona_from_the_base() {
    permissions::install_pack_loader(loader);
    // A head row reaches every persona; a persona row overrides it by prefix, as a table row does.
    for persona in ["lead", "supervisor", "secretary", "shaper"] {
        let verdict = permissions::decide(persona, &argv("demo tool show x")).unwrap();
        assert_eq!(verdict.decision, Decision::Allow, "{persona}");
        let rule = verdict.rule.unwrap();
        assert!(rule.read && rule.policy == Policy::Forward, "{persona}");
    }
    assert_eq!(
        permissions::decide("planner", &argv("demo tool show"))
            .unwrap()
            .decision,
        Decision::Deny
    );
    let run = permissions::decide("planner", &argv("demo tool run")).unwrap();
    assert_eq!(run.decision, Decision::Allow);
    assert_eq!(run.rule.unwrap().refuse_flags, ["--force"]);
    // A pack's read leaf with no row runs for every head.
    for persona in permissions::personas() {
        let list = permissions::decide(persona, &argv("demo tool list")).unwrap();
        assert_eq!(list.decision, Decision::Allow, "{persona}");
        assert!(list.rule.unwrap().read, "{persona}");
    }
    // An argv of the pack no row names is asked, as any unmatched argv; the route sees the pack rows.
    assert_eq!(
        permissions::decide("lead", &argv("demo other"))
            .unwrap()
            .decision,
        Decision::Ask
    );
    assert!(permissions::route_of(&argv("demo tool run")).is_some());
    assert!(permissions::allowed_verbs("lead").contains(&"demo tool show".to_owned()));
    let (decision, why) = can_i(
        "planner",
        &json!(["demo", "tool", "run", "--force"]),
        Path::new("/p"),
    );
    assert_eq!(decision, Decision::Deny, "{why}");
}

#[test]
fn a_ticket_row_takes_its_prefix_the_worktree_and_its_listed_flags_and_nothing_else() {
    permissions::install_pack_loader(loader);
    let run = |persona: &str, line: &str| {
        plan(
            persona,
            &json!(argv(line)),
            Path::new("/p"),
            Path::new("/p/stage"),
        )
    };
    let ticket = |words: &str| {
        Ok(Planned::Ticket {
            verb: "demo check".to_owned(),
            words: argv(words),
            worktree: "/w".to_owned(),
        })
    };
    let rule = permissions::decide("lead", &argv("demo check"))
        .unwrap()
        .rule
        .unwrap();
    assert_eq!(rule.ticket, Some(vec!["base".to_owned()]));
    for line in [
        "demo check --base main --worktree /w",
        "demo check --worktree=/w --json --base=main",
    ] {
        assert_eq!(
            run("lead", line),
            ticket("demo check --base main --json"),
            "{line}"
        );
    }
    assert_eq!(
        run("lead", "demo check --worktree /w"),
        ticket("demo check --json")
    );
    // Only a lead holds the row, and `can-i` judges each argv as the run does.
    for persona in ["planner", "supervisor", "secretary", "shaper"] {
        let refused = run(persona, "demo check --worktree /w");
        assert!(!matches!(refused, Ok(Planned::Ticket { .. })), "{persona}");
    }
    for line in [
        "demo check",
        "demo check --base main",
        "demo check --worktree",
        "demo check --worktree /w extra",
        "demo check --worktree /w --force yes",
        "demo check --worktree /w --worktree /w",
        "demo check --worktree /w --base main --base=main",
        "demo check --worktree /w --base",
        "demo check --worktree /w --base=",
        "demo check --worktree /w --base -x",
        "demo check --worktree /w --base=-x",
    ] {
        assert!(run("lead", line).is_err(), "{line}");
        let (decision, why) = can_i("lead", &json!(argv(line)), Path::new("/p"));
        assert_eq!(decision, Decision::Deny, "{line}: {why}");
    }
}

#[test]
fn a_pack_row_that_shadows_or_extends_a_compiled_row_or_a_failed_pack_denies_the_whole_pack_prefix()
{
    permissions::install_pack_loader(loader);
    // `friction` stands over the compiled `friction record` row: none of its rows is taken, its prefix is denied, and
    // the deny names why; the compiled rows under it still win by length.
    let (decision, why) = can_i("lead", &json!(["broken", "verb"]), Path::new("/p"));
    assert_eq!(decision, Decision::Deny);
    assert!(why.contains("pack-rows-invalid: broken"), "{why}");
    let extra = permissions::decide("lead", &argv("friction record extra")).unwrap();
    assert_ne!(
        extra.rule.as_ref().map(|rule| rule.prefix.join(" ")),
        Some("friction record extra".to_owned())
    );
    let denied = permissions::rows()
        .find(|(_, rule)| rule.prefix == ["friction"])
        .map(|(_, rule)| rule.reason.clone().unwrap_or_default())
        .unwrap();
    assert!(denied.contains("stands over the compiled row"), "{denied}");
}

#[test]
fn a_pack_read_verb_cannot_allow_a_core_verb() {
    permissions::install_pack_loader(loader);
    // The case above is about rows; a read leaf alone would otherwise open `session type` to every head.
    let typed = permissions::decide("lead", &argv("session type s1")).unwrap();
    assert_ne!(typed.decision, Decision::Allow);
    let denied = permissions::rows()
        .find(|(_, rule)| rule.prefix == ["session"])
        .map(|(_, rule)| rule.reason.clone().unwrap_or_default())
        .unwrap();
    assert!(
        denied.contains("read verb 'session type' stands over the compiled row"),
        "{denied}"
    );
}
