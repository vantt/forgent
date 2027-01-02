//! Owning proof of the head permission table: inheritance, the longest prefix, the strictest tie, the default `ask`,
//! the successor `read` flag, and that the table reproduces what the persona grants held before it.

use fgos_session_host::permissions::{
    allowed_verbs, decide, head_cage, persona_of_role, personas, route_of, rows, Decision, Policy,
};

fn argv(line: &str) -> Vec<String> {
    line.split(' ').map(String::from).collect()
}

fn decision(persona: &str, line: &str) -> Decision {
    decide(persona, &argv(line))
        .expect("known persona")
        .decision
}

#[test]
fn a_persona_inherits_the_rows_of_the_persona_it_extends() {
    // head < supervisor < secretary: the supervisor's `session read` is the secretary's too, and `head` has neither.
    assert_eq!(decision("supervisor", "session read s1"), Decision::Allow);
    assert_eq!(decision("secretary", "session read s1"), Decision::Allow);
    // `session read` is a read row, so a persona without it is refused rather than asked.
    assert_eq!(decision("planner", "session read s1"), Decision::Deny);
    // Every persona inherits the head rows.
    for persona in [
        "lead",
        "planner",
        "shaper",
        "supervisor",
        "secretary",
        "observer",
    ] {
        assert_eq!(
            decision(persona, "friction record --kind bug"),
            Decision::Allow,
            "{persona}"
        );
    }
}

#[test]
fn a_row_of_the_child_replaces_the_inherited_row_of_the_same_prefix() {
    assert_eq!(decision("supervisor", "supervisor done"), Decision::Allow);
    assert_eq!(decision("secretary", "supervisor done"), Decision::Deny);
    assert_eq!(
        decision("supervisor", "questions answer q1"),
        Decision::Deny
    );
    assert_eq!(
        decision("secretary", "questions answer q1"),
        Decision::Allow
    );
}

#[test]
fn a_shaper_answers_through_the_node_policy_and_no_other_head_below_the_secretary_does() {
    let verdict = decide("shaper", &argv("questions answer q1")).expect("known persona");
    assert_eq!(verdict.decision, Decision::Allow);
    assert_eq!(verdict.rule.unwrap().policy, Policy::Node);
    for persona in ["head", "lead", "planner", "supervisor"] {
        assert_eq!(
            decision(persona, "questions answer q1"),
            Decision::Deny,
            "{persona}"
        );
    }
}

#[test]
fn every_persona_may_send_mail_and_read_its_own_inbox_without_a_rotation_read_exemption() {
    for persona in ["lead", "planner", "shaper", "supervisor", "secretary"] {
        assert_eq!(
            decision(persona, "mailbox send --to head:supervisor-x hello"),
            Decision::Allow,
            "{persona}"
        );
    }
    for persona in [
        "head",
        "lead",
        "planner",
        "shaper",
        "supervisor",
        "secretary",
        "observer",
    ] {
        for line in ["mailbox inbox", "mailbox inbox --claim"] {
            let verdict = decide(persona, &argv(line)).unwrap();
            assert_eq!(verdict.decision, Decision::Allow, "{persona} {line}");
            let rule = verdict.rule.unwrap();
            assert_eq!(rule.policy, Policy::Forward);
            assert!(!rule.read, "inbox --claim changes the record");
        }
    }
    let verdict = decide(
        "planner",
        &argv("mailbox send --to head:supervisor-x hello"),
    )
    .unwrap();
    assert_eq!(verdict.rule.unwrap().prefix.join(" "), "mailbox send");
}

#[test]
fn only_the_supervisor_catches_the_main_checkout_up_through_land() {
    let verdict = decide("supervisor", &argv("land --catch-up")).unwrap();
    assert_eq!(verdict.decision, Decision::Allow);
    let rule = verdict.rule.unwrap();
    assert_eq!(rule.policy, Policy::Forward);
    assert_eq!(rule.prefix.join(" "), "land --catch-up");
    // The secretary inherits the supervisor's rows and the other heads the base row: all are refused.
    for persona in ["head", "lead", "planner", "shaper", "secretary"] {
        assert_eq!(
            decision(persona, "land --catch-up"),
            Decision::Deny,
            "{persona}"
        );
    }
    // A land without the flag keeps the row it always had.
    assert_eq!(
        decision("supervisor", "land --paths a --message m"),
        Decision::Allow
    );
}

#[test]
fn the_most_specific_prefix_wins() {
    // `questions` reads and is allowed; `questions answer` is a longer prefix and is denied to a planner.
    assert_eq!(decision("planner", "questions --all"), Decision::Allow);
    assert_eq!(decision("planner", "questions answer q1"), Decision::Deny);
    // Forwarding the owner's click on its own question is every persona's; it opens no `questions answer`.
    assert_eq!(decision("planner", "questions click"), Decision::Allow);
}

#[test]
fn an_argv_no_row_matches_is_ask() {
    let verdict = decide("supervisor", &argv("deploy production")).unwrap();
    assert_eq!(verdict.decision, Decision::Ask);
    assert!(verdict.rule.is_none());
    // `worktree remove` is allowed only with the delivered-to guard.
    assert_eq!(
        decision("supervisor", "worktree remove ../w --delivered-to main"),
        Decision::Allow
    );
    assert_eq!(
        decision("supervisor", "worktree remove ../w --delivered-to x/plan"),
        Decision::Allow
    );
    assert_eq!(
        decision("supervisor", "worktree remove ../w"),
        Decision::Ask
    );
    assert_eq!(decision("lead", "worktree remove ../w"), Decision::Ask);
}

#[test]
fn every_head_reads_a_stuck_ticket_through_git_status() {
    for persona in [
        "head",
        "lead",
        "planner",
        "shaper",
        "supervisor",
        "secretary",
        "observer",
    ] {
        let verdict = decide(persona, &argv("git status t-1")).unwrap();
        assert_eq!(verdict.decision, Decision::Allow, "{persona}");
        let rule = verdict.rule.unwrap();
        assert!(rule.read && rule.policy == Policy::Forward, "{persona}");
    }
}

#[test]
fn a_read_runs_for_every_head_and_a_closed_read_is_refused_with_no_row() {
    for persona in ["shaper", "lead"] {
        for line in ["supervisor queue", "supervisor plans", "slots"] {
            let verdict = decide(persona, &argv(line)).unwrap();
            assert_eq!(verdict.decision, Decision::Allow, "{persona} {line}");
            assert!(verdict.rule.unwrap().read, "{persona} {line}");
        }
        for line in ["session read s1", "friction show --subject plan:x"] {
            let verdict = decide(persona, &argv(line)).unwrap();
            assert_eq!(verdict.decision, Decision::Deny, "{persona} {line}");
            assert!(verdict.rule.is_none(), "{persona} {line}");
        }
    }
    // A write no row allows is still asked, and a flag before the verb words of a read stays denied.
    assert_eq!(decision("lead", "worktree remove ../w"), Decision::Ask);
    assert_eq!(decision("lead", "deploy production"), Decision::Ask);
    assert_eq!(decision("lead", "gate check t-1"), Decision::Ask);
    assert_eq!(decision("lead", "metrics snapshot"), Decision::Ask);
    assert_eq!(decision("lead", "--x 1 gate show"), Decision::Deny);
}

#[test]
fn friction_show_reaches_the_host_and_only_the_coach_is_allowed_it() {
    let line = argv("friction show --subject plan:x");
    assert_eq!(route_of(&line).unwrap().policy, Policy::Forward);
    let verdict = decide("coach", &line).unwrap();
    assert_eq!(verdict.decision, Decision::Allow);
    assert!(verdict.rule.unwrap().read);
    assert_eq!(decide("lead", &line).unwrap().decision, Decision::Deny);
}

#[test]
fn no_read_of_the_command_manifest_is_asked_of_any_persona() {
    let manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../../../host-runtime/contracts/command-manifest.json"
    ))
    .unwrap();
    let mut leaves = Vec::new();
    for command in manifest["commands"].as_array().unwrap() {
        let name = command["name"].as_str().unwrap();
        match command["subcommands"].as_object() {
            Some(subs) => leaves.extend(
                subs.iter()
                    .filter(|(_, node)| node["effect"] == "read")
                    .map(|(sub, _)| format!("{name} {sub}")),
            ),
            None if command["effect"] == "read" => leaves.push(name.to_owned()),
            None => {}
        }
    }
    assert!(!leaves.is_empty());
    let own_denies: std::collections::BTreeSet<(&str, String)> = rows()
        .filter(|(_, rule)| rule.decision == Decision::Deny)
        .map(|(persona, rule)| (persona, rule.prefix.join(" ")))
        .collect();
    for persona in personas().into_iter().chain(["head"]) {
        for line in &leaves {
            let closed = line == "session read" || line == "friction show";
            let verdict = decide(persona, &argv(line)).unwrap();
            match verdict.decision {
                Decision::Allow => {}
                Decision::Deny => assert!(
                    (closed && verdict.rule.is_none())
                        || verdict.rule.as_ref().is_some_and(|rule| {
                            own_denies.contains(&(persona, rule.prefix.join(" ")))
                        }),
                    "{persona} {line}"
                ),
                Decision::Ask => panic!("{persona} {line} is asked"),
            }
        }
    }
}

#[test]
fn a_flag_before_a_verb_word_cannot_hide_the_verb_from_its_deny_row() {
    // The host takes sub-verbs as the leading positional words wherever flags stand, so these run `questions answer`
    // and `questions cancel` and must be decided as such, never by the broad `questions` row.
    let planner = decide("planner", &argv("questions --option A answer q-abc")).unwrap();
    assert_eq!(planner.decision, Decision::Deny);
    // A flag takes the next word as its value, as the host reads it: `--all answer` leaves `questions q-abc`.
    assert_eq!(
        decision("planner", "questions --all answer q-abc"),
        Decision::Allow
    );
    assert_eq!(
        decision("planner", "--x questions answer q-abc"),
        Decision::Ask
    );
    // A cancel with a flag before the sub-verb is not the allowed `questions cancel` of the lead either.
    assert_eq!(
        decision("lead", "questions --reason x cancel q-abc"),
        Decision::Deny
    );
    // A flag after the verb words is the verb's own and does not change the verdict.
    assert_eq!(
        decision("lead", "questions cancel q-abc --reason x"),
        Decision::Allow
    );
}

#[test]
fn a_persona_the_table_does_not_name_has_no_verdict() {
    assert!(decide("stranger", &argv("slots")).is_none());
}

#[test]
fn every_persona_queries_observe_records_since_the_query_is_a_read() {
    for persona in ["lead", "supervisor", "secretary", "observer"] {
        let verdict = decide(persona, &argv("metrics query --kind fgos.supervisor.wake")).unwrap();
        assert_eq!(verdict.decision, Decision::Allow, "{persona}");
        assert!(verdict.rule.unwrap().read, "{persona}");
    }
}

#[test]
fn the_strictest_decision_wins_a_tie() {
    // `activate` and `release activate` are denied on the head row; nothing below may loosen a deny of the same length.
    assert_eq!(decision("secretary", "activate"), Decision::Deny);
    assert_eq!(decision("secretary", "release activate"), Decision::Deny);
}

#[test]
fn only_the_read_rows_may_be_used_before_a_rotation_successor_holds_the_role() {
    for line in ["questions", "session list"] {
        let read = decide("planner", &argv(line)).unwrap().rule.unwrap();
        assert!(read.read, "{line}");
    }
    for line in ["friction record", "land", "supervisor raise"] {
        let rule = decide("lead", &argv(line)).unwrap().rule.unwrap();
        assert!(!rule.read, "{line}");
    }
    let readers: std::collections::BTreeSet<String> = [
        "head",
        "lead",
        "planner",
        "shaper",
        "supervisor",
        "secretary",
    ]
    .iter()
    .flat_map(|p| allowed_verbs(p))
    .filter(|verb| {
        decide("secretary", &argv(verb))
            .and_then(|v| v.rule)
            .is_some_and(|rule| rule.read)
    })
    .collect();
    assert_eq!(
        readers,
        [
            "backlog query",
            "backlog show",
            "git status",
            "metrics query",
            "questions",
            "session list",
            "session read",
            "slots",
            "supervisor board",
            "supervisor plans",
            "supervisor queue",
            "supervisor replay",
            "workflow propose",
            "workflow status"
        ]
        .map(String::from)
        .into_iter()
        .collect()
    );
}

#[test]
fn the_policy_verbs_are_node_rows_and_the_supervisors_own_are_native() {
    let policy = |persona, line| decide(persona, &argv(line)).unwrap().rule.unwrap().policy;
    assert_eq!(policy("lead", "land"), Policy::Node);
    assert_eq!(policy("lead", "supervisor widen"), Policy::Node);
    assert_eq!(policy("supervisor", "supervisor widen"), Policy::Node);
    assert_eq!(policy("secretary", "session start"), Policy::Node);
    assert_eq!(policy("supervisor", "session write"), Policy::Native);
    assert_eq!(policy("shaper", "session save"), Policy::Native);
    assert_eq!(policy("planner", "session bind session"), Policy::Native);
    assert_eq!(policy("supervisor", "supervisor raise"), Policy::Forward);
    // The lead's one harness (q-x6m4ptz4po): it opens and gates its cases through the relay and reads the proposal
    // and the case status as read rows; being reads, they run for the other heads too.
    assert_eq!(policy("lead", "workflow start"), Policy::Node);
    assert_eq!(policy("lead", "workflow gate"), Policy::Node);
    for line in ["workflow propose", "workflow status c1"] {
        let rule = decide("lead", &argv(line)).unwrap().rule.unwrap();
        assert!(rule.read && rule.policy == Policy::Forward, "{line}");
        assert_eq!(decision("planner", line), Decision::Allow, "{line}");
    }
}

#[test]
fn only_the_shaper_and_the_lead_hold_session_save() {
    for persona in ["shaper", "lead"] {
        let verdict = decide(persona, &argv("session save")).expect("known persona");
        assert_eq!(verdict.decision, Decision::Allow, "{persona}");
        assert_eq!(verdict.rule.unwrap().policy, Policy::Native, "{persona}");
    }

    for persona in ["head", "planner", "supervisor", "secretary"] {
        assert_ne!(
            decision(persona, "session save"),
            Decision::Allow,
            "{persona}"
        );
    }
}

/// The table declares the worktree a lead writes (its plan branch) and the one a shaper works in; nobody else has one.
#[test]
fn the_lead_and_the_shaper_declare_their_task_worktree() {
    let lead = head_cage("lead", Some("261122-0118-test")).unwrap();
    let spec = lead.worktree.expect("a lead declares a worktree");
    assert_eq!(
        spec.for_task("261122-0118-test"),
        ("261122-0118-test-plan".to_owned(), "test/plan".to_owned())
    );
    assert!(!spec.session && lead.build_target);
    let shaper = head_cage("shaper", None).unwrap().worktree.unwrap();
    assert!(shaper.session);
    assert_eq!(shaper.for_task("ds-a-b").1, "discussion/ds-a-b");
    for persona in ["planner", "supervisor", "secretary"] {
        assert_eq!(
            head_cage(persona, None).unwrap().worktree,
            None,
            "{persona}"
        );
    }
}

const BOARD_LOG: &str = "plans/261017-1313-fgos-platform-program-board/log.md";

/// Owner answer in chat, 2026-12-21 (option A of the question about p-kh3wz44afb): `session write` of one line at the
/// top of the program board log is granted to the supervisor on that exact path, and to no other persona.
#[test]
fn only_the_supervisor_may_session_write_the_program_board_log() {
    for persona in [
        "secretary",
        "shaper",
        "planner",
        "coach",
        "observer",
        "stranger",
    ] {
        assert!(
            !head_cage(persona, None)
                .unwrap()
                .writes
                .iter()
                .any(|w| w == BOARD_LOG),
            "{persona} is not granted the board log"
        );
    }
    assert!(head_cage("lead", Some("d"))
        .unwrap()
        .writes
        .iter()
        .all(|w| w != BOARD_LOG));
    let supervisor = head_cage("supervisor", None).unwrap().writes;
    assert_eq!(supervisor.iter().filter(|w| *w == BOARD_LOG).count(), 1);
    assert!(supervisor
        .iter()
        .all(|w| !w.contains('*') || w == "plans/backlog/*"));
}

#[test]
fn the_cage_sizes_are_the_grants_the_personas_held_before() {
    let cage = |persona| head_cage(persona, None).unwrap();
    let coordinator = ["plans", "plans/backlog/*"].map(String::from).to_vec();
    for persona in ["secretary", "supervisor"] {
        assert!(
            !cage(persona).writes.iter().any(|w| w == "plans/backlog.md"),
            "{persona} is not granted the generated backlog index"
        );
    }
    assert_eq!(
        (
            cage("secretary").writes,
            cage("secretary").mailbox,
            cage("secretary").peers
        ),
        (coordinator.clone(), true, true)
    );
    assert_eq!(
        (
            cage("supervisor").writes,
            cage("supervisor").mailbox,
            cage("supervisor").peers
        ),
        (
            coordinator
                .iter()
                .cloned()
                .chain([BOARD_LOG.to_string()])
                .collect::<Vec<_>>(),
            true,
            true
        )
    );
    assert_eq!(
        (
            cage("shaper").writes,
            cage("shaper").mailbox,
            cage("shaper").peers
        ),
        (
            vec![
                "plans/discussions".to_string(),
                "plans/backlog/*".to_string()
            ],
            true,
            false
        )
    );
    assert_eq!(
        (
            cage("planner").writes,
            cage("planner").mailbox,
            cage("planner").peers
        ),
        (
            vec!["plans".to_string(), "plans/backlog/*".to_string()],
            false,
            false
        )
    );
    // A lead writes its plan directory, which the launch fills in, and the row files.
    let lead = head_cage("lead", Some("d")).unwrap();
    assert_eq!(
        (lead.writes, lead.mailbox, lead.peers),
        (
            vec!["plans/d".to_owned(), "plans/backlog/*".to_owned()],
            false,
            false
        )
    );
}

#[test]
fn the_head_permissions_grant_every_persona_the_backlog_door() {
    // The rows sit on the base head persona, so every persona inherits them. They are forward rows: the argv window
    // execs the host's own `fgos` for a confined caller, so the verb runs outside the cage with the caller's own
    // environment. `add` opens a row; `set`, `link`, `import` and `claim` write its facts and its claim; `show` and
    // `query` only read, which a rotation successor may do before it holds the role.
    let personas = [
        "head",
        "planner",
        "shaper",
        "lead",
        "supervisor",
        "secretary",
    ];
    for persona in personas {
        for line in [
            "backlog add --input -",
            "backlog set p-1 --status done",
            "backlog link p-1 --discovered-from p-2",
            "backlog import plans/backlog/p-1-a.md",
            "backlog claim plan:261125-2137-x --holder lead",
            "backlog set plan:261125-2137-x --status ready",
            "backlog set plan:261125-2137-x#phase-3 --status done",
            "backlog set discussion:ds-1 --status settled",
        ] {
            let verdict = decide(persona, &argv(line)).unwrap();
            assert_eq!(verdict.decision, Decision::Allow, "{persona} {line}");
            let rule = verdict.rule.unwrap();
            assert_eq!(rule.policy, Policy::Forward, "{persona} {line}");
            assert!(!rule.read, "{persona} {line} writes");
        }
        for line in ["backlog show p-1", "backlog query ready"] {
            let verdict = decide(persona, &argv(line)).unwrap();
            assert_eq!(verdict.decision, Decision::Allow, "{persona} {line}");
            let rule = verdict.rule.unwrap();
            assert_eq!(rule.policy, Policy::Forward, "{persona} {line}");
            assert!(rule.read, "{persona} {line} only reads");
        }
    }
    // No other door verb and no other verb was opened with them.
    for line in ["backlog move p-1", "backlog delete p-1", "goal set g-1"] {
        for persona in personas {
            assert_eq!(decision(persona, line), Decision::Ask, "{persona} {line}");
        }
    }
    // Whoever does a piece of work closes it: the coordinators and the shaper, planner and lead run `checkpoint`
    // (a forward row), which renders and lands the facts they set; every other head is asked first.
    for persona in personas {
        let verdict = decide(persona, &argv("backlog checkpoint --json")).unwrap();
        if ["supervisor", "secretary", "shaper", "planner", "lead"].contains(&persona) {
            assert_eq!(verdict.decision, Decision::Allow, "{persona} checkpoint");
            let rule = verdict.rule.unwrap();
            assert_eq!(rule.policy, Policy::Forward, "{persona} checkpoint");
            assert!(!rule.read, "{persona} checkpoint writes");
        } else {
            assert_eq!(verdict.decision, Decision::Ask, "{persona} checkpoint");
        }
    }
}

#[test]
fn only_the_secretary_may_pass_an_owners_intent_to_backlog_set() {
    let may = |persona: &str, line: &str| {
        let words = serde_json::json!(argv(line));
        fgos_session_host::forwarder::can_i(persona, &words, std::path::Path::new("/p")).0
    };
    for line in [
        "backlog set p-1 --intent discuss",
        "backlog set p-1 --intent=plan",
    ] {
        for persona in ["head", "planner", "shaper", "lead", "supervisor", "coach"] {
            assert_eq!(may(persona, line), Decision::Deny, "{persona} {line}");
        }
        assert_eq!(may("secretary", line), Decision::Allow, "{line}");
    }
}

#[test]
fn a_shaper_mints_a_discussion_id_by_itself_and_no_other_id_kind() {
    assert_eq!(
        decision("shaper", "identity mint discussion"),
        Decision::Allow
    );
    assert_eq!(decision("shaper", "identity mint d-adr"), Decision::Ask);
    assert_eq!(
        decision("planner", "identity mint discussion"),
        Decision::Ask
    );
}

#[test]
fn the_verbs_each_persona_held_before_are_still_allowed() {
    let holds = |persona: &str, verbs: &[&str]| {
        for verb in verbs {
            assert_eq!(decision(persona, verb), Decision::Allow, "{persona} {verb}");
        }
    };
    let head = [
        "session bind session",
        "session rotate",
        "session answered",
        "session restore role",
        "friction record",
        "questions",
        "questions ask",
        "questions ack",
        "questions cancel",
    ];
    holds("planner", &head);
    holds("planner", &["land", "ticket"]);
    holds("shaper", &["land", "ticket"]);
    // Every persona holds the help channel, inherited from the base head.
    for persona in [
        "head",
        "planner",
        "shaper",
        "lead",
        "supervisor",
        "secretary",
        "observer",
    ] {
        holds(persona, &["supervisor raise"]);
    }
    holds(
        "lead",
        &[
            "supervisor raise",
            "run",
            "land",
            "worktree create",
            "supervisor widen",
            "ticket",
        ],
    );
    holds("lead", &head);
    let coordinator = [
        "session start",
        "session stop",
        "session write",
        "land",
        "ticket",
        "supervisor plans",
        "supervisor queue",
        "slots",
        "supervisor raise",
        "supervisor wake",
        "run",
        "metrics record",
    ];
    holds("secretary", &coordinator);
    holds("secretary", &["questions answer"]);
    holds("supervisor", &coordinator);
    holds(
        "supervisor",
        &[
            "supervisor handled",
            "supervisor done",
            "supervisor widen",
            "session read",
            "session type",
            "watcher tune",
            "metrics prune",
            "config patch x.yaml",
            "git recover",
            "dispatch probe-account",
        ],
    );
    // Never held: the lead starts no session; a planner answers no question.
    assert_ne!(decision("lead", "session start"), Decision::Allow);
    assert_eq!(decision("planner", "questions answer"), Decision::Deny);
    assert_eq!(decision("planner", "supervisor widen"), Decision::Ask);
}

#[test]
fn a_role_names_its_longest_persona() {
    assert_eq!(
        persona_of_role("head:supervisor-forgent"),
        Some("supervisor")
    );
    assert_eq!(
        persona_of_role("head:lead-forgent-261124-0004"),
        Some("lead")
    );
    assert_eq!(persona_of_role("head:nobody-x"), None);
    assert_eq!(persona_of_role("worker:planner-x"), None);
    assert_eq!(persona_of_role("head:planner"), None);
}

/// Every config key path the schemas mark `x-fgos-sensitivity: command` (the host runs its value as shell outside the
/// sandbox), `*` for a map's free key; array items add no segment, so a command inside a list names the list.
fn command_paths(
    node: &serde_json::Value,
    defs: &serde_json::Value,
    path: &mut Vec<String>,
    out: &mut Vec<String>,
    depth: usize,
) {
    if depth > 12 {
        return;
    }
    let Some(obj) = node.as_object() else { return };
    if obj.get("x-fgos-sensitivity").and_then(|v| v.as_str()) == Some("command") {
        out.push(path.join("."));
    }
    if let Some(target) = obj
        .get("$ref")
        .and_then(|v| v.as_str())
        .and_then(|r| r.strip_prefix("#/$defs/"))
    {
        command_paths(&defs[target], defs, path, out, depth + 1);
    }
    if let Some(props) = obj.get("properties").and_then(|v| v.as_object()) {
        for (key, child) in props {
            path.push(key.clone());
            command_paths(child, defs, path, out, depth + 1);
            path.pop();
        }
    }
    if let Some(child) = obj.get("additionalProperties").filter(|v| v.is_object()) {
        path.push("*".into());
        command_paths(child, defs, path, out, depth + 1);
        path.pop();
    }
    for key in ["items", "then", "else"] {
        if let Some(child) = obj.get(key) {
            command_paths(child, defs, path, out, depth + 1);
        }
    }
    for key in ["allOf", "anyOf", "oneOf"] {
        for child in obj
            .get(key)
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
        {
            command_paths(child, defs, path, out, depth + 1);
        }
    }
}

#[test]
fn every_command_sensitive_config_key_is_a_protected_config_path() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../core/config-schema");
    let guards: Vec<Vec<&str>> = fgos_session_host::permissions::protected_config_paths()
        .iter()
        .map(|g| g.split('.').collect())
        .collect();
    let mut found = 0;
    let mut uncovered = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("core/config-schema") {
        let file = entry.unwrap().path();
        if !file.to_string_lossy().ends_with(".schema.yaml") {
            continue;
        }
        let stem = file
            .file_name()
            .unwrap()
            .to_string_lossy()
            .replace(".schema.yaml", "");
        let bytes = std::fs::read(&file).unwrap();
        let schema = fgos_yaml_doc::parse(&bytes, fgos_yaml_doc::Profile::StrictConfig, "schema")
            .and_then(|doc| doc.to_json())
            .unwrap_or_else(|e| panic!("{} does not parse: {e:?}", file.display()));
        let defs = schema.get("$defs").cloned().unwrap_or_default();
        let mut paths = Vec::new();
        if let Some(props) = schema.get("properties").and_then(|v| v.as_object()) {
            for (key, child) in props {
                // A schema file is one top-level config key: its file stem.
                let mut path = vec![stem.clone(), key.clone()];
                command_paths(child, &defs, &mut path, &mut paths, 0);
            }
        }
        for path in paths {
            found += 1;
            let have: Vec<&str> = path.split('.').collect();
            let covered = guards.iter().any(|guard| {
                guard.len() <= have.len()
                    && guard.iter().zip(&have).all(|(g, h)| *g == "*" || g == h)
            });
            if !covered {
                uncovered.push(format!("{}: {path}", file.display()));
            }
        }
    }
    assert!(
        found >= 8,
        "the walk found only {found} command-sensitive keys"
    );
    assert!(
        uncovered.is_empty(),
        "command-sensitive config keys with no protectedConfigPaths entry: {uncovered:#?}"
    );
}

// No other test proves the fast-lane grant: the verb is new (plan 261213-0816-fast-lane-and-unblocking, criterion 2).
#[test]
fn the_supervisor_and_the_secretary_send_a_row_to_the_fast_lane_and_no_other_head_may() {
    let verdict = decide("supervisor", &argv("supervisor fast-lane p-abcdef2345")).unwrap();
    assert_eq!(verdict.decision, Decision::Allow);
    assert_eq!(verdict.rule.unwrap().policy, Policy::Forward);
    assert_eq!(
        decision("secretary", "supervisor fast-lane p-abcdef2345"),
        Decision::Allow
    );
    for persona in ["head", "lead", "planner", "shaper"] {
        assert_eq!(
            decision(persona, "supervisor fast-lane p-abcdef2345"),
            Decision::Deny,
            "{persona}"
        );
    }
}

// No other test proves who may place or release a hold: both verbs are new.
#[test]
fn the_secretary_alone_among_heads_places_and_releases_the_owners_holds() {
    for verb in [
        "supervisor hold --all --reason x",
        "supervisor release-hold --all",
    ] {
        assert_eq!(decision("secretary", verb), Decision::Allow, "{verb}");
        for persona in ["head", "lead", "planner", "shaper", "supervisor"] {
            assert_eq!(decision(persona, verb), Decision::Deny, "{persona} {verb}");
        }
    }
}

// No other test proves the coach grant: the persona is new (plan 261122-2110-coach-agent-and-observe-views,
// criterion 2). It settles frictions, lands only its report by paths, reads like any head, and opens and links a backlog
// row through the base head's rows (owner decision in chat 2026-12-22, row p-z2gabtgqub) but never changes, imports
// or claims one.
#[test]
fn the_coach_settles_frictions_lands_only_by_paths_and_adds_and_links_a_row_but_never_changes_one()
{
    let can_i = |line: &str| {
        let words: Vec<String> = argv(line);
        fgos_session_host::forwarder::can_i(
            "coach",
            &serde_json::json!(words),
            std::path::Path::new("/p"),
        )
        .0
    };
    let resolve = decide(
        "coach",
        &argv("friction resolve --class c --reason wontfix"),
    )
    .unwrap();
    assert_eq!(resolve.decision, Decision::Allow);
    assert_eq!(resolve.rule.unwrap().policy, Policy::Forward);
    let land = decide(
        "coach",
        &argv("land --paths plans/reports/r.md --message m"),
    )
    .unwrap();
    assert_eq!(land.decision, Decision::Allow);
    assert_eq!(land.rule.unwrap().policy, Policy::Node);
    assert_eq!(
        can_i("land --paths plans/reports/r.md --message m"),
        Decision::Allow
    );
    for flag in ["--branch b", "--squash", "--target main", "--footprint a"] {
        assert_eq!(
            can_i(&format!("land --paths r.md --message m {flag}")),
            Decision::Deny,
            "{flag}"
        );
    }
    for line in [
        "backlog add --input -",
        "backlog link p-1 --discovered-from p-2",
    ] {
        assert_eq!(decision("coach", line), Decision::Allow, "{line}");
    }
    for line in [
        "backlog set p-1 --status done",
        "backlog import plans/backlog/p-1-a.md",
        "backlog claim plan:261125-2137-x --holder coach",
    ] {
        assert_eq!(decision("coach", line), Decision::Deny, "{line}");
    }
    // One read inherited from the base head.
    let show = decide("coach", &argv("backlog show p-1")).unwrap();
    assert_eq!(show.decision, Decision::Allow);
    assert!(show.rule.unwrap().read);
    let cage = head_cage("coach", None).unwrap();
    assert_eq!(
        (cage.writes, cage.mailbox, cage.peers),
        (vec!["plans/reports".to_string()], false, false)
    );
}

// No other test proves who reads the project's transcripts: exactly the coach's and the observer's cages do, each with
// drafts named after itself. The coach reads its own budget key through `config explain`, a read, so it runs for the
// other heads too.
#[test]
fn only_the_coach_and_the_observer_read_the_project_transcripts_and_the_coach_may_explain_its_config(
) {
    let readers = ["coach", "observer"];
    for persona in readers {
        assert_eq!(
            head_cage(persona, None).unwrap().transcripts.as_deref(),
            Some(persona)
        );
    }
    for persona in fgos_session_host::permissions::personas() {
        if readers.contains(&persona) {
            continue;
        }
        let cage = head_cage(persona, Some("d")).unwrap();
        assert_eq!(cage.transcripts, None, "{persona}");
    }
    assert_eq!(head_cage("stranger", None).unwrap().transcripts, None);
    let explain = decide(
        "coach",
        &argv("config explain coach.maxTranscriptsPerRun --json"),
    )
    .unwrap();
    assert_eq!(explain.decision, Decision::Allow);
    assert!(explain.rule.unwrap().read);
    assert_eq!(
        decision("lead", "config explain coach.maxTranscriptsPerRun"),
        Decision::Allow
    );
}

#[test]
fn a_lead_writes_its_plan_directory_and_row_files_and_without_a_plan_it_is_refused_plan_not_found()
{
    // The launch's cage: the plan directory the start resolved, plus the row files the table grants every lead. Every
    // other persona keeps its table cage, and a stranger holds nothing.
    let lead = head_cage("lead", Some("261122-0118-test")).unwrap();
    assert_eq!(
        lead.writes,
        vec![
            "plans/261122-0118-test".to_owned(),
            "plans/backlog/*".to_owned()
        ]
    );
    assert!(
        !lead.mailbox && !lead.peers,
        "a lead keeps the table's mailbox and peers"
    );
    for missing in [
        None,
        Some(""),
        Some("."),
        Some(".."),
        Some("a/b"),
        Some("a\\b"),
    ] {
        let refused = head_cage("lead", missing).unwrap_err();
        assert_eq!(refused.code(), "plan-not-found", "{missing:?}");
    }
    for persona in ["secretary", "supervisor", "planner", "shaper"] {
        assert_eq!(
            head_cage(persona, Some("ignored")).unwrap(),
            head_cage(persona, None).unwrap(),
            "{persona}"
        );
    }
    let stranger = head_cage("stranger", None).unwrap();
    assert!(stranger.writes.is_empty() && !stranger.mailbox && !stranger.peers);
}

/// Every cage entry of the table names a plain project path that exists in this repository: a directory or a file,
/// or a `<dir>/*` tree over a directory, each named once (moved from the retired
/// test/session-host/head-permission-mode.test.mjs).
#[test]
fn every_cage_entry_names_an_existing_directory_or_file_of_the_repository_once() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    for persona in [
        "secretary",
        "supervisor",
        "shaper",
        "planner",
        "coach",
        "observer",
    ] {
        let writes = head_cage(persona, None).unwrap().writes;
        let unique: std::collections::BTreeSet<_> = writes.iter().collect();
        assert_eq!(unique.len(), writes.len(), "{persona} lists no path twice");
        for entry in &writes {
            let tree = entry.ends_with("/*");
            let target = entry.strip_suffix("/*").unwrap_or(entry);
            assert!(
                !target.contains('*')
                    && !target.starts_with('/')
                    && !target.split('/').any(|p| p == ".."),
                "{persona} entry {entry} is a plain project path or <dir>/*"
            );
            let meta = std::fs::metadata(repo.join(target));
            let ok = meta.is_ok_and(|m| {
                if tree {
                    m.is_dir()
                } else {
                    m.is_dir() || m.is_file()
                }
            });
            assert!(
                ok,
                "{persona} entry {entry} names an existing path under the repository root"
            );
        }
    }
}

#[test]
fn a_planner_and_a_shaper_may_finish_their_own_session_and_still_may_not_stop_one() {
    for persona in ["planner", "shaper"] {
        assert_eq!(
            decision(persona, "session finish"),
            Decision::Allow,
            "{persona}"
        );
        let verdict = decide(persona, &argv("session finish")).expect("known persona");
        assert_eq!(
            verdict.rule.map(|r| r.policy),
            Some(Policy::Node),
            "{persona}"
        );
        assert_eq!(
            decision(persona, "session stop"),
            Decision::Ask,
            "{persona}"
        );
    }
    for persona in ["lead", "coach", "observer", "supervisor", "secretary"] {
        assert_ne!(
            decision(persona, "session finish"),
            Decision::Allow,
            "{persona}"
        );
    }
}

/// Whoever does a piece of work keeps its row right: the shaper, planner and lead may `session write` a row file.
#[test]
fn the_heads_that_do_the_work_may_session_write_a_row_file() {
    for (persona, plan) in [("shaper", None), ("planner", None), ("lead", Some("d"))] {
        let writes = head_cage(persona, plan).unwrap().writes;
        assert!(
            writes.iter().any(|w| w == "plans/backlog/*"),
            "{persona} is not granted the row files: {writes:?}"
        );
        let verdict = decide(persona, &argv("session write plans/backlog/p-x.md")).unwrap();
        assert_eq!(verdict.decision, Decision::Allow, "{persona} session write");
    }
}

/// Which personas talk with a person is configuration, so every head's row allows the hold; the host refuses a persona
/// outside `watcher.conversationPersonas`.
#[test]
fn every_head_may_hold_and_release_its_own_session() {
    for persona in [
        "secretary",
        "shaper",
        "planner",
        "lead",
        "supervisor",
        "coach",
        "observer",
    ] {
        for call in ["session hold", "session hold --release"] {
            let verdict = decide(persona, &argv(call)).expect("known persona");
            assert_eq!(verdict.decision, Decision::Allow, "{persona} {call}");
        }
    }
}

/// With no row a confined head would run `fleet ask` inside its cage, where the outbox is not writable.
#[test]
fn every_head_may_ask_another_machine_and_the_host_runs_it() {
    for persona in [
        "head",
        "lead",
        "planner",
        "shaper",
        "coach",
        "observer",
        "supervisor",
        "secretary",
    ] {
        let verdict = decide(persona, &argv("fleet ask gamma-abcdef supervision.room"))
            .expect("known persona");
        assert_eq!(verdict.decision, Decision::Allow, "{persona}");
        assert_eq!(
            verdict.rule.map(|r| r.policy),
            Some(Policy::Forward),
            "{persona}"
        );
    }
}

/// A row binds heads only: these two keep every head but the supervisor and the secretary from ordering another
/// machine, and let each head read the record.
#[test]
fn only_the_supervisor_and_secretary_may_start_or_stop_a_head_on_another_machine() {
    let decision = |persona: &str, line: &str| {
        decide(persona, &argv(line))
            .expect("known persona")
            .decision
    };
    for persona in ["head", "lead", "planner", "shaper", "coach", "observer"] {
        for sub in ["start", "stop"] {
            let line = format!("fleet {sub} gamma-abcdef --persona lead --name x");
            assert_eq!(decision(persona, &line), Decision::Deny, "{persona} {sub}");
        }
        assert_eq!(
            decision(persona, "fleet record"),
            Decision::Allow,
            "{persona}"
        );
    }
    for persona in ["supervisor", "secretary"] {
        for sub in ["start", "stop"] {
            let line = format!("fleet {sub} gamma-abcdef --persona lead --name x");
            assert_eq!(decision(persona, &line), Decision::Allow, "{persona} {sub}");
        }
    }
}

// No other test proves the observer's row: it looks at other sessions and records, and touches nobody's work.
#[test]
fn the_observer_reads_screens_and_records_and_changes_nobodys_work() {
    let can_i = |line: &str| {
        fgos_session_host::forwarder::can_i(
            "observer",
            &serde_json::json!(argv(line)),
            std::path::Path::new("/p"),
        )
        .0
    };
    let screen = decide("observer", &argv("session read head:lead-x"))
        .unwrap()
        .rule
        .unwrap();
    assert!(screen.read);
    assert_eq!(screen.target_at, Some(2));
    assert_eq!(screen.limits.get("--lines"), Some(&1000));
    for line in [
        "ticket wait t-1",
        "land --paths plans/reports/r.md --message m",
    ] {
        let verdict = decide("observer", &argv(line)).unwrap();
        assert_eq!(verdict.rule.unwrap().policy, Policy::Node, "{line}");
    }
    // Every command the observer's procedure calls runs without an owner question.
    for line in [
        "mailbox inbox --claim",
        "scheduler jobs --json",
        "dispatch inspect --attention --since 2026-01-01T00:00:00Z",
        "questions",
        "session list",
        "session read head:lead-x --lines 1000",
        "friction classes",
        "friction rank --limit 10",
        "friction record --kind bug",
        "convention path --kind report --type observer --slug s",
        "backlog add --input -",
        "backlog link p-1 --discovered-from p-2",
        "land --paths plans/reports/r.md --message m",
        "ticket wait t-1",
        "supervisor raise --kind coordination-help --ref head:observer-p --reason r",
    ] {
        assert_eq!(can_i(line), Decision::Allow, "{line}");
    }
    for line in [
        "session type head:lead-x hello",
        "session write plans/backlog/p-x.md",
        "mailbox send --to head:supervisor-x hello",
        "backlog set p-1 --status done",
        "backlog import plans/backlog/p-1-a.md",
        "backlog claim plan:261125-2137-x --holder observer",
        "friction show --subject plan:x",
    ] {
        assert_eq!(can_i(line), Decision::Deny, "{line}");
    }
    for flag in ["--branch b", "--squash", "--target main", "--footprint a"] {
        let line = format!("land --paths r.md --message m {flag}");
        assert_eq!(can_i(&line), Decision::Deny, "{flag}");
    }
    let cage = head_cage("observer", None).unwrap();
    assert_eq!(
        (cage.writes, cage.mailbox, cage.peers),
        (vec!["plans/reports".to_string()], false, false)
    );
}
