//! The verbs over an in-memory log: every ask refusal, each shape rule, answer-once, the owner rule, the
//! authority to ack and cancel, supersede, the view after a write, and the events with their attrs.

mod store_support;
use fgos_questions::record::Boundary;
use fgos_questions::store::{LoggedEvent, State};
use fgos_questions::usecase::{
    apply_due_defaults, shown_label, shown_options, ClickRoute, Questions, Which,
};
use serde_json::{json, Value};
use store_support::*;

fn refused(
    result: Result<impl std::fmt::Debug, fgos_questions::Refusal>,
) -> fgos_questions::Refusal {
    result.expect_err("a refusal")
}

fn ask_refusal(mutate: impl FnOnce(&mut Value)) -> fgos_questions::Refusal {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let mut value = input("plan:p");
    mutate(&mut value);
    refused(wired(&log, &who, &checkout).ask(&value))
}

#[test]
fn an_ask_records_the_asker_the_ref_with_its_branch_and_commit_and_the_five_parts() {
    let (log, checkout) = (MemLog::default(), checkout());
    let mut who = head("m-1/a", "head:coder-x");
    who.persona = Some("coder".into());
    who.pane = Some("pane-3".into());
    let id = ask_as(&log, who, &checkout, &input("plan:p#phase-01"));
    assert!(id.starts_with("q-"));
    let events = log.events.borrow();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_type, "questions.asked");
    let p = &events[0].payload;
    assert_eq!(p["id"], id);
    assert_eq!(p["asker"]["sessionId"], "m-1/a");
    assert_eq!(p["asker"]["handle"], "m-1/a-handle");
    assert_eq!(p["asker"]["roles"], json!(["head:coder-x"]));
    assert_eq!(p["asker"]["persona"], "coder");
    assert_eq!(p["asker"]["pane"], "pane-3");
    assert_eq!(p["asker"]["machine"], "m-1");
    assert_eq!(p["ref"]["value"], "plan:p#phase-01");
    assert_eq!(p["ref"]["branch"], "work");
    assert_eq!(p["ref"]["commit"].as_str().unwrap().len(), 40);
    assert_eq!(p["stage"], "planning");
    assert_eq!(p["migrated"], false);
    assert_eq!(p["parts"]["options"].as_array().unwrap().len(), 2);
    assert!(p["askedAt"].as_str().unwrap().ends_with('Z'));
}

#[test]
fn an_ask_with_no_resolvable_caller_is_refused_asker_unresolved() {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Err(fgos_questions::Refusal::new(
        "asker-unresolved",
        "no session",
    )));
    let refusal = refused(wired(&log, &who, &checkout).ask(&input("plan:p")));
    assert_eq!(refusal.code, "asker-unresolved");
    assert!(log.events.borrow().is_empty());
}

#[test]
fn a_ref_of_another_form_or_missing_from_the_checkout_is_refused_ref_invalid() {
    for bad in [
        "nonsense",
        "plan:",
        "plan:../x",
        "plan:p#phase-1",
        "plan:p#phase-09",
        "plan:absent",
        "discussion:d",
        "discussion:d#Qx",
        "discussion:absent#Q1",
        "case:nope",
        "case:r#a/b",
        "issue:7",
    ] {
        let refusal = ask_refusal(|v| v["ref"] = json!(bad));
        assert_eq!(refusal.code, "ref-invalid", "{bad}");
    }
}

#[test]
fn the_three_ref_forms_are_accepted_when_the_checkout_holds_them() {
    let (log, checkout) = (MemLog::default(), checkout());
    std::fs::create_dir_all(checkout.root.join(".fgos/workflow-runs/run-1")).unwrap();
    for reference in [
        "discussion:d#Q3",
        "plan:p",
        "plan:p#phase-01",
        "case:run-1",
        "case:run-1#gate",
        "case:head-window-c-12-34",
    ] {
        let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
        wired(&log, &who, &checkout).ask(&input(reference)).unwrap();
    }
    assert_eq!(log.events.borrow().len(), 6);
}

#[test]
fn an_absent_required_part_is_refused_parts_incomplete_naming_it() {
    for (name, mutate) in [
        (
            "parts.what",
            (|v: &mut Value| {
                v["parts"].as_object_mut().unwrap().remove("what");
            }) as fn(&mut Value),
        ),
        ("parts.cause", |v| {
            v["parts"].as_object_mut().unwrap().remove("cause");
        }),
        ("parts.scope", |v| {
            v["parts"].as_object_mut().unwrap().remove("scope");
        }),
        ("parts.scope.forbids", |v| {
            v["parts"]["scope"]
                .as_object_mut()
                .unwrap()
                .remove("forbids");
        }),
        ("parts.options", |v| {
            v["parts"].as_object_mut().unwrap().remove("options");
        }),
        ("parts.recommendation", |v| {
            v["parts"].as_object_mut().unwrap().remove("recommendation");
        }),
        ("headline", |v| {
            v.as_object_mut().unwrap().remove("headline");
        }),
    ] {
        let refusal = ask_refusal(mutate);
        assert_eq!(refusal.code, "parts-incomplete", "{name}");
        assert_eq!(refusal.missing, vec![name.to_string()], "{name}");
    }
    let refusal = ask_refusal(|v| v["extra"] = json!(1));
    assert_eq!(refusal.code, "parts-incomplete");
}

#[test]
fn each_measurable_shape_rule_is_refused_question_unclear_naming_field_and_rule() {
    let long = |n: usize| "é".repeat(n);
    type Case = (&'static str, fn(&mut Value, String), String);
    let cases: Vec<Case> = vec![
        ("headline", |v, s| v["headline"] = json!(s), long(121)),
        (
            "headline",
            |v, s| v["headline"] = json!(s),
            "one\ntwo".into(),
        ),
        (
            "parts.what",
            |v, s| v["parts"]["what"] = json!(s),
            long(601),
        ),
        (
            "parts.cause",
            |v, s| v["parts"]["cause"] = json!(s),
            long(601),
        ),
        (
            "parts.options[0].label",
            |v, s| v["parts"]["options"][0]["label"] = json!(s),
            long(61),
        ),
        (
            "blocks",
            |v, _| {
                v.as_object_mut().unwrap().remove("blocks");
            },
            String::new(),
        ),
        ("blocks", |v, s| v["blocks"] = json!(s), String::new()),
    ];
    for (field, mutate, value) in cases {
        let refusal = ask_refusal(|v| mutate(v, value));
        assert_eq!(
            (refusal.code.as_str(), refusal.field.as_deref()),
            ("question-unclear", Some(field))
        );
        assert!(refusal.rule.is_some(), "{field} names its rule");
    }
}

#[test]
fn what_and_cause_are_counted_in_characters_not_bytes() {
    let (log, checkout) = (MemLog::default(), checkout());
    let mut value = input("plan:p");
    value["parts"]["what"] = json!("é".repeat(600));
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    wired(&log, &who, &checkout).ask(&value).unwrap();
}

#[test]
fn the_option_count_and_the_single_recommendation_are_enforced_for_a_decision_question() {
    let one = ask_refusal(|v| v["parts"]["options"] = json!([option("A", true)]));
    assert_eq!(
        (one.code.as_str(), one.field.as_deref()),
        ("question-unclear", Some("parts.options"))
    );
    let five = ask_refusal(|v| {
        v["parts"]["options"] = json!([
            option("A", true),
            option("B", false),
            option("C", false),
            option("D", false),
            option("E", false)
        ]);
    });
    assert_eq!(five.field.as_deref(), Some("parts.options"));
    let none_recommended =
        ask_refusal(|v| v["parts"]["options"] = json!([option("A", false), option("B", false)]));
    assert_eq!(
        none_recommended.rule.as_deref(),
        Some("exactly one option recommended")
    );
    let two_recommended =
        ask_refusal(|v| v["parts"]["options"] = json!([option("A", true), option("B", true)]));
    assert_eq!(
        two_recommended.rule.as_deref(),
        Some("exactly one option recommended")
    );
}

#[test]
fn options_and_recommendation_may_be_empty_only_for_discovery_stages_shaping_discussions_and_migrated(
) {
    let relaxed = |mutate: fn(&mut Value)| {
        let (log, checkout) = (MemLog::default(), checkout());
        let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
        let mut value = input("plan:p");
        value["parts"].as_object_mut().unwrap().remove("options");
        value["parts"]
            .as_object_mut()
            .unwrap()
            .remove("recommendation");
        mutate(&mut value);
        wired(&log, &who, &checkout).ask(&value).map(|d| d.value)
    };
    assert!(relaxed(|v| v["stage"] = json!("discovery")).is_ok());
    assert!(relaxed(|v| v["stage"] = json!("shape")).is_ok());
    assert!(relaxed(|v| v["stage"] = json!("exploring")).is_ok());
    assert!(relaxed(|v| {
        v["stage"] = json!("shaping");
        v["ref"] = json!("discussion:d#Q1");
    })
    .is_ok());
    assert!(relaxed(|v| v["migrated"] = json!(true)).is_ok());
    assert_eq!(
        relaxed(|v| v["stage"] = json!("shaping")).unwrap_err().code,
        "parts-incomplete"
    );
    assert_eq!(relaxed(|_| {}).unwrap_err().code, "parts-incomplete");
}

#[test]
fn a_new_question_records_shape_for_an_old_stage_word() {
    for (stage, reference, recorded) in [
        ("exploring", "plan:p", "shape"),
        ("shaping", "discussion:d#Q1", "shape"),
        ("shaping", "plan:p", "shaping"),
    ] {
        let (log, checkout) = (MemLog::default(), checkout());
        let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
        let mut value = input(reference);
        value["stage"] = json!(stage);
        wired(&log, &who, &checkout).ask(&value).unwrap();
        assert_eq!(
            log.events.borrow()[0].payload["stage"],
            recorded,
            "{stage} on {reference}"
        );
    }
}

#[test]
fn a_decision_question_without_the_default_is_refused_naming_parts_default() {
    let absent = ask_refusal(|v| {
        v["parts"].as_object_mut().unwrap().remove("default");
    });
    assert_eq!(
        (absent.code.as_str(), absent.field.as_deref()),
        ("question-unclear", Some("parts.default"))
    );
    assert!(absent.rule.is_some(), "the refusal names its rule");
    let empty = ask_refusal(|v| v["parts"]["default"] = json!(""));
    assert_eq!(
        (empty.code.as_str(), empty.field.as_deref()),
        ("question-unclear", Some("parts.default"))
    );
}

#[test]
fn a_blank_default_is_refused_even_where_the_default_is_optional() {
    // The contract gives the field `minLength: 1`, always: a default of spaces says nothing to the owner, so it is
    // refused at every stage, and the discovery exception that lets the field be absent does not let it be blank.
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    for stage in ["planning", "discovery", "exploring"] {
        let mut value = input("plan:p");
        value["parts"]["default"] = json!("   \n\t ");
        value["stage"] = json!(stage);
        let refusal = refused(wired(&log, &who, &checkout).ask(&value));
        assert_eq!(
            (refusal.code.as_str(), refusal.field.as_deref()),
            ("question-unclear", Some("parts.default")),
            "{stage}"
        );
    }
    assert!(log.events.borrow().is_empty(), "nothing was written");
}

#[test]
fn a_discovery_question_needs_no_default_because_it_offers_no_option_to_default_to() {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let mut value = input("plan:p");
    for part in ["options", "recommendation", "default"] {
        value["parts"].as_object_mut().unwrap().remove(part);
    }
    value["stage"] = json!("discovery");
    let id = wired(&log, &who, &checkout).ask(&value).unwrap().value;
    let asked = wired(&log, &who, &checkout).show(&id).unwrap().value.asked;
    assert_eq!(asked.parts.default, None);
    assert!(asked.parts.options.is_empty());
}

#[test]
fn a_question_stored_before_the_field_existed_still_folds_and_is_shown() {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    log.events.borrow_mut().push(LoggedEvent {
        event_type: "questions.asked".into(),
        payload: json!({
            "id": "q-old", "askedAt": "2026-11-18T01:00:00.000Z",
            "asker": { "sessionId": "m-1/a", "handle": "a-handle", "roles": ["head:coder-x"], "machine": "m-1" },
            "stage": "planning", "ref": { "value": "plan:p", "branch": "work", "commit": "abcdef1" },
            "headline": "h", "blocks": "b",
            "parts": { "what": "w", "cause": "c", "options": [option("A", true), option("B", false)], "recommendation": "A", "scope": { "allows": "x", "forbids": "y" } },
            "migrated": false
        }),
    });
    let shown = wired(&log, &who, &checkout).show("q-old").unwrap().value;
    assert_eq!(shown.state, State::Open);
    assert_eq!(shown.asked.parts.recommendation, "A");
    assert_eq!(shown.asked.parts.default, None);
    assert_eq!(shown.asked.parts.options.len(), 2);
}

#[test]
fn an_answer_is_written_once_by_the_owner_and_a_second_is_refused() {
    let (log, checkout) = (MemLog::default(), checkout());
    let id = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let who = Fixed(Ok(owner()));
    let q = wired(&log, &who, &checkout);
    q.answer(&id, Some("A"), Some("because"), None, None)
        .unwrap();
    assert_eq!(
        refused(q.answer(&id, Some("B"), None, None, None)).code,
        "question-already-answered"
    );
    let events = log.events.borrow();
    assert_eq!(
        events
            .iter()
            .filter(|e| e.event_type == "questions.answered")
            .count(),
        1
    );
    let answered = &events[1].payload;
    assert_eq!(
        (
            answered["option"].as_str(),
            answered["text"].as_str(),
            answered["by"].as_str()
        ),
        (Some("A"), Some("because"), Some("owner"))
    );
}

#[test]
fn an_answer_needs_a_known_open_question_an_option_label_that_exists_and_some_content() {
    let (log, checkout) = (MemLog::default(), checkout());
    let id = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let who = Fixed(Ok(owner()));
    let q = wired(&log, &who, &checkout);
    assert_eq!(
        refused(q.answer("q-nope", None, Some("x"), None, None)).code,
        "question-unknown"
    );
    assert_eq!(
        refused(q.answer(&id, None, None, None, None)).code,
        "parts-incomplete"
    );
    assert_eq!(
        refused(q.answer(&id, Some("Z"), None, None, None)).code,
        "question-unclear"
    );
    let canceller = Fixed(Ok(head("m-1/a", "head:coder-x")));
    wired(&log, &canceller, &checkout)
        .cancel(&id, "gone")
        .unwrap();
    assert_eq!(
        refused(q.answer(&id, Some("A"), None, None, None)).code,
        "question-not-open"
    );
}

/// A question whose recommended option is written second, so the letter of a place on screen and the asker's
/// own order disagree: the owner answers the place, not the label the asker happened to write first.
fn asked_with_the_recommendation_second(log: &MemLog, checkout: &Checkout) -> String {
    let mut value = input("plan:p");
    value["parts"]["options"] = json!([
        option("keep two stores", false),
        option("fold into one", true),
    ]);
    value["parts"]["recommendation"] = json!("fold into one");
    value["parts"]["default"] = json!("fold into one");
    ask_as(log, head("m-1/a", "head:coder-x"), checkout, &value)
}

#[test]
fn an_answer_by_the_letter_of_a_place_stores_the_label_of_that_place_recommended_first() {
    let (log, checkout) = (MemLog::default(), checkout());
    let first = asked_with_the_recommendation_second(&log, &checkout);
    let second = asked_with_the_recommendation_second(&log, &checkout);
    let who = Fixed(Ok(owner()));
    let q = wired(&log, &who, &checkout);
    // A is the place the recommended option holds, even though the asker wrote it second.
    q.answer(&first, Some("A"), None, None, None).unwrap();
    assert_eq!(
        q.show(&first).unwrap().value.answer.unwrap().option,
        Some("fold into one".into())
    );
    // A lower-case letter names the same place: b is the second place, which is the asker's first option.
    q.answer(&second, Some("b"), None, None, None).unwrap();
    assert_eq!(
        q.show(&second).unwrap().value.answer.unwrap().option,
        Some("keep two stores".into())
    );
}

#[test]
fn a_hand_lettered_label_is_shown_with_the_letter_of_its_place_and_answered_by_that_place() {
    let (log, checkout) = (MemLog::default(), checkout());
    // The shape askers write today: each label lettered by hand, and the recommended one written second.
    let mut value = input("plan:p");
    value["parts"]["options"] = json!([
        option("A. Wait for the keeper", false),
        option("B. Keeper's lead takes it", true),
    ]);
    value["parts"]["recommendation"] = json!("B. Keeper's lead takes it");
    value["parts"]["default"] = json!("B. Keeper's lead takes it");
    let id = ask_as(&log, head("m-1/a", "head:coder-x"), &checkout, &value);
    let who = Fixed(Ok(owner()));
    let q = wired(&log, &who, &checkout);
    let asked = q.show(&id).unwrap().value.asked;
    let shown: Vec<String> = shown_options(&asked.parts.options)
        .iter()
        .map(shown_label)
        .collect();
    // Each hand letter is replaced by the letter of the place its option holds now, so the recommended option is
    // `A` although the asker lettered it `B`, and no label carries a place it no longer holds.
    assert_eq!(
        shown,
        [
            "A. Keeper's lead takes it".to_owned(),
            "B. Wait for the keeper".to_owned()
        ]
    );
    q.answer(&id, Some("A"), None, None, None).unwrap();
    assert_eq!(
        q.show(&id).unwrap().value.answer.unwrap().option,
        Some("B. Keeper's lead takes it".into()),
        "the first place is the recommended option, not the label hand-lettered A"
    );
}

#[test]
fn an_exact_label_that_is_one_letter_names_its_own_option_and_the_letter_names_the_place() {
    let (log, checkout) = (MemLog::default(), checkout());
    // Options whose labels are the single letters `A` and `B`, the recommended one written second.
    let mut value = input("plan:p");
    value["parts"]["options"] = json!([option("A", false), option("B", true)]);
    value["parts"]["recommendation"] = json!("B");
    value["parts"]["default"] = json!("B");
    let exact = ask_as(&log, head("m-1/a", "head:coder-x"), &checkout, &value);
    let place = ask_as(&log, head("m-1/a", "head:coder-x"), &checkout, &value);
    let who = Fixed(Ok(owner()));
    let q = wired(&log, &who, &checkout);
    // `B` is the label of the recommended option, so it names that option, not the second place.
    q.answer(&exact, Some("B"), None, None, None).unwrap();
    assert_eq!(
        q.show(&exact).unwrap().value.answer.unwrap().option,
        Some("B".into())
    );
    // A letter that matches no label still names a place: `b` is the second place, the option labelled `A`.
    q.answer(&place, Some("b"), None, None, None).unwrap();
    assert_eq!(
        q.show(&place).unwrap().value.answer.unwrap().option,
        Some("A".into())
    );
}

#[test]
fn the_last_place_is_a_letter_that_answers_and_the_place_past_it_is_refused_question_unclear_on_option(
) {
    let (log, checkout) = (MemLog::default(), checkout());
    let last = asked_with_the_recommendation_second(&log, &checkout);
    let past = asked_with_the_recommendation_second(&log, &checkout);
    let beyond = asked_with_the_recommendation_second(&log, &checkout);
    let who = Fixed(Ok(owner()));
    let q = wired(&log, &who, &checkout);
    // B is the last place of a two-option question; C is one past it and names nothing.
    q.answer(&last, Some("B"), None, None, None).unwrap();
    assert_eq!(
        q.show(&last).unwrap().value.answer.unwrap().option,
        Some("keep two stores".into())
    );
    let refusal = refused(q.answer(&past, Some("C"), None, None, None));
    assert_eq!(
        (refusal.code.as_str(), refusal.field.as_deref()),
        ("question-unclear", Some("option"))
    );
    // E is past `D`, the last letter a place can have, so it names nothing even when a fourth place exists.
    let mut value = input("plan:p");
    value["parts"]["options"] = json!([
        option("A", true),
        option("B", false),
        option("C", false),
        option("D", false),
    ]);
    let four = ask_as(&log, head("m-1/a", "head:coder-x"), &checkout, &value);
    let refusal = refused(q.answer(&four, Some("E"), None, None, None));
    assert_eq!(
        (refusal.code.as_str(), refusal.field.as_deref()),
        ("question-unclear", Some("option")),
        "a letter past D names no place"
    );
    let refusal = refused(q.answer(&beyond, Some("e"), None, None, None));
    assert_eq!(refusal.code, "question-unclear", "in either case");
    // The four places before it are named, so the refusal is about the letter and not about the count.
    q.answer(&four, Some("D"), None, None, None).unwrap();
    assert_eq!(
        q.show(&four).unwrap().value.answer.unwrap().option,
        Some("D".into())
    );
    assert_eq!(
        q.show(&past).unwrap().value.state,
        State::Open,
        "nothing was written"
    );
}

#[test]
fn an_agent_answers_only_on_the_owners_word_or_as_the_secretary_head_through_its_route() {
    let (log, checkout) = (MemLog::default(), checkout());
    let id = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let answer_on =
        |who: fgos_questions::caller::Caller, source: Option<&str>, on_word_of: Option<&str>| {
            let who = Fixed(Ok(who));
            wired(&log, &who, &checkout)
                .answer(&id, Some("A"), None, source, on_word_of)
                .map(|d| d.value)
        };
    let answer =
        |who: fgos_questions::caller::Caller, source: Option<&str>| answer_on(who, source, None);
    let agent = || head("m-1/b", "head:coder-y");
    // Without the owner's word an agent is refused by name, whatever route it claims.
    assert_eq!(
        answer(agent(), None).unwrap_err().code,
        "on-word-of-required"
    );
    assert_eq!(
        answer(agent(), Some("anything")).unwrap_err().code,
        "on-word-of-required"
    );
    assert_eq!(
        answer_on(agent(), None, Some("  ")).unwrap_err().code,
        "on-word-of-required"
    );
    // A route it does not qualify for stays refused, with or without the word.
    assert_eq!(
        answer(agent(), Some("gateway:alice")).unwrap_err().code,
        "answer-not-owner"
    );
    assert_eq!(
        answer_on(agent(), Some("secretary"), Some("chat"))
            .unwrap_err()
            .code,
        "answer-not-owner"
    );
    assert_eq!(
        answer(head("m-1/s", "head:secretary-miu"), None)
            .unwrap_err()
            .code,
        "on-word-of-required"
    );
    assert!(answer(head("m-1/s", "head:secretary-miu"), Some("secretary")).is_ok());
    let secretary_event = log.events.borrow().last().unwrap().payload.clone();
    assert_eq!(secretary_event["via"], "secretary");
    assert_eq!(secretary_event["writer"], "m-1/s");
    // A claimed human route never rides on the agent route: `via` is always `agent` and no gate takes it.
    let third = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let who = Fixed(Ok(agent()));
    wired(&log, &who, &checkout)
        .answer(
            &third,
            Some("A"),
            None,
            Some("hook:claude"),
            Some("chat with the owner, 2026-12-20"),
        )
        .unwrap();
    let recorded = log.events.borrow().last().unwrap().payload.clone();
    assert_eq!(
        (
            recorded["by"].as_str(),
            recorded["via"].as_str(),
            recorded["writer"].as_str(),
            recorded["onWordOf"].as_str()
        ),
        (
            Some("owner"),
            Some("agent"),
            Some("m-1/b"),
            Some("chat with the owner, 2026-12-20")
        )
    );
    let second = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let gateway = Fixed(Ok(owner()));
    wired(&log, &gateway, &checkout)
        .answer(&second, Some("B"), None, Some("gateway:alice"), None)
        .unwrap();
    let via = log.events.borrow().last().unwrap().payload["via"].clone();
    assert_eq!(via, "gateway:alice");
}

/// The Claude Code hook's route: an agent caller is fine (the answer is the recorded tool result), but only the
/// asking session's own open question takes it, and only an option of it.
#[test]
fn the_tool_result_route_records_via_hook_claude_and_refuses_a_non_asker() {
    let (log, checkout) = (MemLog::default(), checkout());
    let asker = head("m-1/a", "head:coder-x");
    let id = ask_as(&log, asker.clone(), &checkout, &input("plan:p"));
    let who = Fixed(Ok(asker));
    let q = wired(&log, &who, &checkout);
    let written = || {
        log.events
            .borrow()
            .iter()
            .filter(|e| e.event_type == "questions.answered")
            .count()
    };
    let other = Fixed(Ok(head("m-1/other", "head:coder-y")));
    assert_eq!(
        refused(wired(&log, &other, &checkout).answer_from_tool_result(&id, "A", ClickRoute::Hook))
            .code,
        "not-asker"
    );
    assert_eq!(
        refused(q.answer_from_tool_result(&id, "something typed", ClickRoute::Hook)).code,
        "question-unclear"
    );
    assert_eq!(
        refused(q.answer_from_tool_result("q-nope", "A", ClickRoute::Hook)).code,
        "question-unknown"
    );
    assert_eq!(written(), 0, "a refused tool result writes nothing");
    q.answer_from_tool_result(&id, "B", ClickRoute::Hook)
        .unwrap();
    let answered = log.events.borrow().last().unwrap().payload.clone();
    assert_eq!(
        (
            answered["option"].as_str(),
            answered["by"].as_str(),
            answered["via"].as_str()
        ),
        (Some("B"), Some("owner"), Some("hook:claude"))
    );
    assert_eq!(
        refused(q.answer_from_tool_result(&id, "A", ClickRoute::Hook)).code,
        "question-not-open"
    );
    assert_eq!(written(), 1);

    // A rotation successor holds the asker's head role; its forwarded click is kept as such, with its sender.
    let id = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let successor = Fixed(Ok(head("m-1/b", "head:coder-x")));
    wired(&log, &successor, &checkout)
        .answer_from_tool_result(&id, "A", ClickRoute::Forwarded { checked: true })
        .unwrap();
    let answered = log.events.borrow().last().unwrap().payload.clone();
    assert_eq!(
        (answered["via"].as_str(), answered["writer"].as_str()),
        (Some("hook:claude-forwarded"), Some("m-1/b"))
    );
}

#[test]
fn a_shaper_records_the_answer_to_a_question_of_its_own_discussion_and_no_other() {
    let (log, checkout) = (MemLog::default(), checkout());
    let facts = OnBranch("discussion/ds-aaaaaaaaaa-d");
    let mut shaper = head("m-1/sh", "head:shaper-x");
    shaper.persona = Some("shaper".into());
    let ask = |reference: &str| {
        let who = Fixed(Ok(shaper.clone()));
        wired_on(&log, &who, &checkout, &facts)
            .ask(&input(reference))
            .unwrap()
            .value
    };
    let answer = |who: fgos_questions::caller::Caller, id: &str| {
        let who = Fixed(Ok(who));
        wired_on(&log, &who, &checkout, &facts)
            .answer(id, Some("A"), None, Some("shaper"), None)
            .map(|d| d.value)
    };
    // A third discussion with the same topic as the branch's own, under another id.
    let namesake = checkout.root.join("plans/discussions/ds-cccccccccc-d");
    std::fs::create_dir_all(namesake).unwrap();
    let own = ask("discussion:d#Q1");
    let own_by_dir = ask("discussion:ds-aaaaaaaaaa-d#Q1");
    let foreign_topic = ask("discussion:other#Q1");
    let foreign_dir = ask("discussion:ds-bbbbbbbbbb-other#Q1");
    let same_topic_other_id = ask("discussion:ds-cccccccccc-d#Q1");
    let plan = ask("plan:p");
    // The question of another discussion, even one of this checkout's files, and a plan's question are not its own.
    for id in [&foreign_topic, &foreign_dir, &same_topic_other_id, &plan] {
        assert_eq!(
            answer(shaper.clone(), id).unwrap_err().code,
            "answer-not-owner"
        );
    }
    // Only a shaper may use the source, whatever the ref.
    let mut other = head("m-1/ot", "head:planner-x");
    other.persona = Some("planner".into());
    assert_eq!(answer(other, &own).unwrap_err().code, "answer-not-owner");
    // Checked on another branch (a discussion of the same topic that is not its own) refuses too.
    let elsewhere = OnBranch("discussion/ds-cccccccccc-d");
    let who = Fixed(Ok(shaper.clone()));
    assert_eq!(
        wired_on(&log, &who, &checkout, &elsewhere)
            .answer(&own, Some("A"), None, Some("shaper"), None)
            .unwrap_err()
            .code,
        "answer-not-owner"
    );
    assert!(answer(shaper.clone(), &own).is_ok());
    assert!(answer(shaper.clone(), &own_by_dir).is_ok());
    let recorded = log.events.borrow().last().unwrap().payload.clone();
    assert_eq!(
        (recorded["by"].as_str(), recorded["via"].as_str()),
        (Some("owner"), Some("shaper"))
    );
}

// Why no existing test proves it: a head on a backlog row sits on the row's branch, which names no discussion.
#[test]
fn a_shaper_on_a_rows_branch_records_the_answer_for_the_discussion_it_claims_and_no_other() {
    let (log, checkout) = (MemLog::default(), checkout());
    let branch = "discussion/p-aaaaaaaaaa";
    let claiming = Claiming(OnBranch(branch), "ds-aaaaaaaaaa-d");
    let mut shaper = head("m-1/sh", "head:shaper-x");
    shaper.persona = Some("shaper".into());
    let who = Fixed(Ok(shaper));
    let questions = Questions {
        facts: &claiming,
        ..wired(&log, &who, &checkout)
    };
    let ask = |reference: &str| questions.ask(&input(reference)).unwrap().value;
    let (own, foreign) = (ask("discussion:d#Q1"), ask("discussion:other#Q1"));
    let answer = |id: &str| {
        questions
            .answer(id, Some("A"), None, Some("shaper"), None)
            .map(drop)
            .map_err(|refusal| refusal.code)
    };
    assert_eq!(answer(&foreign), Err("answer-not-owner".into()));
    // A branch alone names no discussion of the head's: without its claim the question is not its own.
    let unclaimed = OnBranch(branch);
    assert_eq!(
        wired_on(&log, &who, &checkout, &unclaimed)
            .answer(&own, Some("A"), None, Some("shaper"), None)
            .map(drop)
            .map_err(|refusal| refusal.code),
        Err("answer-not-owner".into())
    );
    assert_eq!(answer(&own), Ok(()));
}

#[test]
fn a_shaper_on_another_discussions_branch_is_refused_for_a_question_another_role_asked() {
    let (log, checkout) = (MemLog::default(), checkout());
    let facts = OnBranch("discussion/ds-aaaaaaaaaa-d");

    let mut alice = head("m-1/sh-alice", "head:shaper-alice");
    alice.persona = Some("shaper".into());
    let q_alice = wired_on(&log, &Fixed(Ok(alice.clone())), &checkout, &facts)
        .ask(&input("discussion:d#Q1"))
        .unwrap()
        .value;

    // A different shaper checks out Alice's discussion branch and tries to answer her question.
    let mut bob = head("m-1/sh-bob", "head:shaper-bob");
    bob.persona = Some("shaper".into());
    let refusal = wired_on(&log, &Fixed(Ok(bob)), &checkout, &facts)
        .answer(&q_alice, Some("A"), None, Some("shaper"), None)
        .unwrap_err();
    assert_eq!(refusal.code, "answer-not-owner");
    assert_eq!(
        wired_on(&log, &Fixed(Ok(alice.clone())), &checkout, &facts)
            .show(&q_alice)
            .unwrap()
            .value
            .state,
        State::Open
    );

    // A non-head asker on the same discussion branch is also refused to a shaper.
    let worker = caller("m-1/wk", "wk-handle", &["work:tsk-1"], true);
    let q_worker = wired_on(&log, &Fixed(Ok(worker)), &checkout, &facts)
        .ask(&input("discussion:d#Q2"))
        .unwrap()
        .value;
    let mut alice_again = head("m-1/sh-alice-2", "head:shaper-alice");
    alice_again.persona = Some("shaper".into());
    let refusal = wired_on(&log, &Fixed(Ok(alice_again.clone())), &checkout, &facts)
        .answer(&q_worker, Some("A"), None, Some("shaper"), None)
        .unwrap_err();
    assert_eq!(refusal.code, "answer-not-owner");

    // The asking role itself (even a successor session holding `head:shaper-alice`) still answers its own question.
    assert!(wired_on(&log, &Fixed(Ok(alice_again)), &checkout, &facts)
        .answer(&q_alice, Some("A"), None, Some("shaper"), None)
        .is_ok());
}

fn closing(asker: fgos_questions::caller::Caller, migrated: bool) -> (MemLog, Checkout, String) {
    let (log, checkout) = (MemLog::default(), checkout());
    let mut value = input("plan:p");
    if migrated {
        value["migrated"] = json!(true);
    }
    let id = ask_as(&log, asker, &checkout, &value);
    let who = Fixed(Ok(owner()));
    wired(&log, &who, &checkout)
        .answer(&id, Some("A"), None, None, None)
        .unwrap();
    (log, checkout, id)
}

fn can_ack(
    log: &MemLog,
    checkout: &Checkout,
    id: &str,
    who: fgos_questions::caller::Caller,
) -> bool {
    let who = Fixed(Ok(who));
    match wired(log, &who, checkout).ack(id) {
        Ok(_) => true,
        Err(refusal) => {
            assert_eq!(refusal.code, "not-asker");
            false
        }
    }
}

fn can_cancel(
    log: &MemLog,
    checkout: &Checkout,
    id: &str,
    who: fgos_questions::caller::Caller,
) -> bool {
    let who = Fixed(Ok(who));
    match wired(log, &who, checkout).cancel(id, "moot") {
        Ok(_) => true,
        Err(refusal) => {
            assert_eq!(refusal.code, "not-asker");
            false
        }
    }
}

/// An open question asked by `asker`.
fn open_question(asker: fgos_questions::caller::Caller) -> (MemLog, Checkout, String) {
    let (log, checkout) = (MemLog::default(), checkout());
    let id = ask_as(&log, asker, &checkout, &input("plan:p"));
    (log, checkout, id)
}

#[test]
fn who_may_ack_and_who_may_cancel_a_supervisor_or_secretary_head_cancels_but_does_not_ack() {
    let (log, c, id) = closing(head("m-1/a", "head:coder-x"), false);
    assert!(
        !can_ack(&log, &c, &id, head("m-1/z", "head:coder-y")),
        "another head role"
    );
    assert!(
        !can_ack(&log, &c, &id, caller("m-1/q", "q", &[], true)),
        "a stranger"
    );
    assert!(
        can_ack(&log, &c, &id, head("m-1/successor", "head:coder-x")),
        "a successor of the role"
    );

    let (log, c, id) = closing(head("m-1/a", "head:coder-x"), false);
    assert!(
        can_ack(&log, &c, &id, caller("m-1/a", "a", &[], true)),
        "the asker session"
    );

    let (log, c, id) = closing(caller("m-1/w", "w", &["work:tsk-1"], true), false);
    assert!(
        can_ack(&log, &c, &id, head("m-1/any", "head:planner-z")),
        "any head for an asker with no head role"
    );

    let (log, c, id) = closing(head("m-1/a", "head:coder-x"), true);
    assert!(
        can_ack(&log, &c, &id, head("m-1/any", "head:planner-z")),
        "any head for a migrated question"
    );

    let (log, c, id) = closing(caller("m-1/w", "w", &["work:tsk-1"], true), false);
    assert!(
        !can_ack(&log, &c, &id, caller("m-1/q", "q", &["lead:MAIL"], true)),
        "a non-head stranger"
    );

    // The cancel rule is the ack rule widened by two head roles. The asker here is a head of a plan that has ended:
    // none of its sessions calls, so only the wider rule can close its question.
    for closer in ["head:supervisor-forgent", "head:secretary-miu"] {
        let caller_of = || head("m-1/s", closer);

        let (log, c, id) = open_question(head("m-1/a", "head:coder-x"));
        assert!(
            can_cancel(&log, &c, &id, caller_of()),
            "{closer} on an open one"
        );
        let events = log.events.borrow();
        let last = events.last().unwrap();
        assert_eq!(last.event_type, "questions.cancelled", "{closer}");
        assert_eq!(last.payload["id"], id);
        assert_eq!(last.payload["by"], "m-1/s-handle", "{closer} names itself");
        assert_eq!(last.payload["reason"], "moot", "{closer} keeps the reason");
        assert_eq!(
            events
                .iter()
                .filter(|e| e.event_type == "questions.answered")
                .count(),
            0,
            "{closer} writes no owner answer"
        );
        drop(events);
        assert_eq!(
            wired(&log, &Fixed(Ok(caller_of())), &c)
                .show(&id)
                .unwrap()
                .value
                .state,
            State::Cancelled
        );

        let (log, c, id) = closing(head("m-1/a", "head:coder-x"), false);
        assert!(
            can_cancel(&log, &c, &id, caller_of()),
            "{closer} on an answered one"
        );
        let events = log.events.borrow();
        let last = events.last().unwrap();
        assert_eq!(last.event_type, "questions.cancelled", "{closer}");
        assert_eq!(last.payload["id"], id);
        assert_eq!(last.payload["by"], "m-1/s-handle", "{closer} names itself");
        assert_eq!(last.payload["reason"], "moot", "{closer} keeps the reason");
        drop(events);

        // `ack` keeps today's rule: those two roles reach it only as the asker or the asker's own role.
        let (log, c, id) = closing(head("m-1/a", "head:coder-x"), false);
        assert!(
            !can_ack(&log, &c, &id, caller_of()),
            "{closer} does not ack"
        );
    }

    // The wide rule names those two roles only: another head role and a stranger are still refused on cancel.
    let (log, c, id) = open_question(head("m-1/a", "head:coder-x"));
    assert!(
        !can_cancel(&log, &c, &id, head("m-1/y", "head:coder-y")),
        "another head role"
    );
    assert!(
        !can_cancel(&log, &c, &id, caller("m-1/q", "q", &[], true)),
        "a stranger"
    );
    assert_eq!(log.events.borrow().len(), 1, "nothing was written");
}

#[test]
fn ack_needs_an_answer_and_cancel_needs_open_or_answered() {
    let (log, checkout) = (MemLog::default(), checkout());
    let id = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &checkout);
    assert_eq!(refused(q.ack(&id)).code, "question-not-open");
    assert_eq!(refused(q.ack("q-nope")).code, "question-unknown");
    assert_eq!(refused(q.cancel(&id, "  ")).code, "parts-incomplete");
    q.cancel(&id, "no longer needed").unwrap();
    assert_eq!(refused(q.cancel(&id, "again")).code, "question-not-open");
    assert_eq!(refused(q.ack(&id)).code, "question-not-open");
    let last = log.events.borrow().last().unwrap().payload.clone();
    assert_eq!(
        (last["by"].as_str(), last["reason"].as_str()),
        (Some("m-1/a-handle"), Some("no longer needed"))
    );

    let (log, c, id) = closing(head("m-1/a", "head:coder-x"), false);
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &c);
    q.ack(&id).unwrap();
    assert_eq!(refused(q.ack(&id)).code, "question-not-open");
    assert_eq!(refused(q.cancel(&id, "late")).code, "question-not-open");
    let stranger = Fixed(Ok(caller("m-1/q", "q", &[], true)));
    let (log, c, id) = closing(head("m-1/a", "head:coder-x"), false);
    assert_eq!(
        refused(wired(&log, &stranger, &c).cancel(&id, "x")).code,
        "not-asker"
    );
}

#[test]
fn supersede_cancels_the_old_question_naming_the_new_one_and_checks_the_authority_first() {
    let (log, checkout) = (MemLog::default(), checkout());
    let old = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let stranger = Fixed(Ok(caller("m-1/q", "q", &[], true)));
    let mut again = input("plan:p");
    again["supersedes"] = json!(old);
    assert_eq!(
        refused(wired(&log, &stranger, &checkout).ask(&again)).code,
        "not-asker"
    );
    assert_eq!(log.events.borrow().len(), 1, "nothing was written");
    let mut unknown = input("plan:p");
    unknown["supersedes"] = json!("q-zzz");
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &checkout);
    assert_eq!(refused(q.ask(&unknown)).code, "question-unknown");
    let new = q.ask(&again).unwrap().value;
    let events = log.events.borrow();
    assert_eq!(events.len(), 3);
    assert_eq!(events[1].payload["supersedes"], old);
    assert_eq!(events[2].event_type, "questions.cancelled");
    assert_eq!(events[2].payload["id"], old);
    assert_eq!(events[2].payload["reason"], format!("superseded:{new}"));
}

#[test]
fn list_counts_what_waits_for_the_owner_and_filters_by_state() {
    let (log, checkout) = (MemLog::default(), checkout());
    let a = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let b = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let c = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let owner = Fixed(Ok(owner()));
    wired(&log, &owner, &checkout)
        .answer(&b, Some("A"), None, None, None)
        .unwrap();
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    wired(&log, &who, &checkout).cancel(&c, "x").unwrap();
    let q = wired(&log, &who, &checkout);
    let ids = |which| {
        q.list(which)
            .unwrap()
            .value
            .questions
            .iter()
            .map(|x| x.asked.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(q.list(Which::Open).unwrap().value.needs_you, 1);
    assert_eq!(ids(Which::Open), vec![a.clone()]);
    assert_eq!(ids(Which::Answered), vec![b.clone()]);
    assert_eq!(ids(Which::All), vec![a, b.clone(), c]);
    assert_eq!(q.show(&b).unwrap().value.state, State::Answered);
    assert_eq!(refused(q.show("q-nope")).code, "question-unknown");
}

#[test]
fn writes_refresh_the_view_but_reads_fold_remote_events_without_writing() {
    let (log, checkout) = (MemLog::default(), checkout());
    let view = checkout.cache.join("questions.json");
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &checkout);
    let read = || serde_json::from_slice::<Value>(&std::fs::read(&view).unwrap()).unwrap();
    let id = q.ask(&input("plan:p")).unwrap().value;
    assert_eq!(read()["questions"][0]["state"], "open");
    assert_eq!(read()["questions"][0]["asked"]["id"], id);
    let owner = Fixed(Ok(owner()));
    wired(&log, &owner, &checkout)
        .answer(&id, Some("A"), None, None, None)
        .unwrap();
    assert_eq!(read()["questions"][0]["state"], "answered");
    // An event from another machine reaches reads without rewriting the local view.
    log.events
        .borrow_mut()
        .push(fgos_questions::store::LoggedEvent {
            event_type: "questions.acked".into(),
            payload: json!({ "id": id, "by": "x", "at": "2026-11-18T00:00:00.000Z" }),
        });
    assert!(q.list(Which::Open).unwrap().value.questions.is_empty());
    assert_eq!(q.show(&id).unwrap().value.state, State::Acked);
    assert_eq!(read()["questions"][0]["state"], "answered");
    // Even an unusable cache is irrelevant to reads, while writes retain their warning.
    std::fs::remove_dir_all(&checkout.cache).unwrap();
    std::fs::write(&checkout.cache, "a file").unwrap();
    let done = q.list(Which::All).unwrap();
    assert!(done.warning.is_none());
    assert_eq!(done.value.questions[0].state, State::Acked);
    assert!(q.show(&id).unwrap().warning.is_none());
    let written = q.ask(&input("plan:p")).unwrap();
    assert!(written.warning.is_some());
    assert!(q.show(&written.value).is_ok());
}

#[test]
fn the_events_carry_the_ids_and_authors_the_contract_names() {
    let (log, checkout) = (MemLog::default(), checkout());
    let id = ask_as(
        &log,
        head("m-1/a", "head:coder-x"),
        &checkout,
        &input("plan:p"),
    );
    let owner = Fixed(Ok(owner()));
    wired(&log, &owner, &checkout)
        .answer(&id, Some("A"), None, None, None)
        .unwrap();
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    wired(&log, &who, &checkout).ack(&id).unwrap();
    let events = log.events.borrow();
    let types: Vec<_> = events.iter().map(|e| e.event_type.as_str()).collect();
    assert_eq!(
        types,
        ["questions.asked", "questions.answered", "questions.acked"]
    );
    assert!(events.iter().all(|e| e.payload["id"] == id));
    assert_eq!(events[2].payload["by"], "m-1/a-handle");
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
#[test]
fn every_verb_refuses_on_a_platform_the_store_does_not_run_on() {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &checkout);
    for code in [
        refused(q.ask(&input("plan:p"))).code,
        refused(q.list(Which::Open)).code,
        refused(q.show("q-x")).code,
        refused(q.ack("q-x")).code,
    ] {
        assert_eq!(code, "store-unsupported-platform");
    }
    assert!(log.events.borrow().is_empty());
}

/// A log that refuses reads after `reads_ok` reads and refuses appends of `refuse_type`.
struct Faulty {
    inner: MemLog,
    reads_ok: std::cell::Cell<usize>,
    refuse_type: &'static str,
}

impl fgos_questions::store::QuestionLog for Faulty {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), fgos_questions::Refusal> {
        if event_type == self.refuse_type {
            return Err(fgos_questions::Refusal::new("store-io", "append refused"));
        }
        self.inner.append(event_type, payload)
    }

    fn read(&self) -> Result<Vec<fgos_questions::store::LoggedEvent>, fgos_questions::Refusal> {
        match self.reads_ok.get() {
            0 => Err(fgos_questions::Refusal::new("store-io", "read refused")),
            n => {
                self.reads_ok.set(n - 1);
                self.inner.read()
            }
        }
    }
}

#[test]
fn a_step_failing_after_the_write_is_a_warning_so_a_retry_never_asks_twice() {
    let checkout = checkout();
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));

    // The re-read after the append fails: the id still comes back, with a warning.
    let log = Faulty {
        inner: MemLog::default(),
        reads_ok: std::cell::Cell::new(1),
        refuse_type: "",
    };
    let done = wired(&log, &who, &checkout).ask(&input("plan:p")).unwrap();
    assert!(done.value.starts_with("q-"));
    assert!(done.warning.unwrap().contains("read refused"));
    assert_eq!(log.inner.events.borrow().len(), 1);

    // The cancel of the superseded question is refused: the new id comes back, the warning names the
    // old question, which stays open.
    let log = Faulty {
        inner: MemLog::default(),
        reads_ok: std::cell::Cell::new(usize::MAX),
        refuse_type: "questions.cancelled",
    };
    let old = wired(&log, &who, &checkout)
        .ask(&input("plan:p"))
        .unwrap()
        .value;
    let mut again = input("plan:p");
    again["supersedes"] = json!(old);
    let done = wired(&log, &who, &checkout).ask(&again).unwrap();
    assert_ne!(done.value, old);
    assert!(done
        .warning
        .unwrap()
        .contains(&format!("{old} is still open")));
    let q = wired(&log, &who, &checkout);
    assert_eq!(q.show(&old).unwrap().value.state, State::Open);

    // Delivery and its pending record are also post-write steps: a store failure
    // cannot turn a durable recipient ask into a failure that callers retry.
    let log = Faulty {
        inner: MemLog::default(),
        reads_ok: std::cell::Cell::new(usize::MAX),
        refuse_type: "questions.delivery-pending",
    };
    let mut value = input("plan:p");
    value["to"] = json!({"kind": "party", "ref": "customer:42"});
    let done = wired(&log, &who, &checkout).ask(&value).unwrap();
    assert!(done.warning.unwrap().contains("pending record not written"));
    assert_eq!(log.inner.events.borrow().len(), 1);
    assert_eq!(
        wired(&log, &who, &checkout)
            .show(&done.value)
            .unwrap()
            .value
            .state,
        State::Open
    );
}

#[test]
fn ask_validates_deadline_and_boundary_against_now_mutual_exclusion_and_decision_questions() {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &checkout);

    // Valid future deadline (TestFacts::now is 2026-11-18T10:00:00.000Z).
    let mut with_deadline = input("plan:p");
    with_deadline["deadline"] = json!("2026-11-18T11:30:00Z");
    let id = q.ask(&with_deadline).unwrap().value;
    let asked = q.show(&id).unwrap().value.asked;
    assert_eq!(asked.deadline.as_deref(), Some("2026-11-18T11:30:00Z"));
    assert_eq!(asked.boundary, None);

    // Valid boundaries.
    for (name, expected) in [
        ("grant", Boundary::Grant),
        ("sandbox", Boundary::Sandbox),
        ("protected-config", Boundary::ProtectedConfig),
        ("locked-law", Boundary::LockedLaw),
    ] {
        let mut with_boundary = input("plan:p");
        with_boundary["boundary"] = json!(name);
        let id = q.ask(&with_boundary).unwrap().value;
        let asked = q.show(&id).unwrap().value.asked;
        assert_eq!(asked.boundary, Some(expected));
        assert_eq!(asked.deadline, None);
    }

    // Past or equal deadline is refused `question-unclear` naming `deadline`.
    for bad_deadline in [
        "2026-11-18T10:00:00.000Z",
        "2026-11-18T09:59:59Z",
        "2026-11-18T11:00:00+02:00",
        "not-a-timestamp",
        "2026-02-30T12:00:00Z",
    ] {
        let r = ask_refusal(|v| v["deadline"] = json!(bad_deadline));
        assert_eq!(
            (r.code.as_str(), r.field.as_deref()),
            ("question-unclear", Some("deadline")),
            "{bad_deadline}"
        );
    }

    // Unknown boundary is refused `question-unclear` naming `boundary`.
    let bad_boundary = ask_refusal(|v| v["boundary"] = json!("unknown-kind"));
    assert_eq!(
        (bad_boundary.code.as_str(), bad_boundary.field.as_deref()),
        ("question-unclear", Some("boundary"))
    );

    // `deadline` and `boundary` exclude each other.
    let both = ask_refusal(|v| {
        v["deadline"] = json!("2026-11-18T11:00:00Z");
        v["boundary"] = json!("grant");
    });
    assert_eq!(
        (both.code.as_str(), both.field.as_deref()),
        ("question-unclear", Some("deadline"))
    );

    // Neither is allowed on a discovery question (no options / discovery exception).
    for field in ["deadline", "boundary"] {
        let mut discovery = input("plan:p");
        for part in ["options", "recommendation", "default"] {
            discovery["parts"].as_object_mut().unwrap().remove(part);
        }
        discovery["stage"] = json!("discovery");
        discovery[field] = if field == "deadline" {
            json!("2026-11-18T11:00:00Z")
        } else {
            json!("grant")
        };
        let r = refused(q.ask(&discovery));
        assert_eq!(
            (r.code.as_str(), r.field.as_deref()),
            ("question-unclear", Some(field)),
            "{field}"
        );
    }
}

#[test]
fn apply_due_defaults_defaults_eligible_open_questions_once_and_respects_boundary_machine_and_off_switch(
) {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &checkout);

    // 1) Eligible with default_after (askedAt 10:00 -> due at 12:00).
    let q_due_default = q.ask(&input("plan:p")).unwrap().value;

    // 2) Eligible with own deadline (10:30, due earlier than default_after).
    let mut custom = input("plan:p");
    custom["deadline"] = json!("2026-11-18T10:30:00.000Z");
    let q_due_own = q.ask(&custom).unwrap().value;

    // 3) Future own deadline (13:00, not due at 12:00).
    let mut future = input("plan:p");
    future["deadline"] = json!("2026-11-18T13:00:00.000Z");
    let q_future = q.ask(&future).unwrap().value;

    // 4) Boundary question (never defaults).
    let mut boundary = input("plan:p");
    boundary["boundary"] = json!("protected-config");
    let q_boundary = q.ask(&boundary).unwrap().value;

    // 5) Discovery question (never defaults — neither without options nor when options and default are given).
    let mut discovery = input("plan:p");
    for part in ["options", "recommendation", "default"] {
        discovery["parts"].as_object_mut().unwrap().remove(part);
    }
    discovery["stage"] = json!("discovery");
    let q_discovery = q.ask(&discovery).unwrap().value;

    let mut discovery_with_default = input("plan:p");
    discovery_with_default["stage"] = json!("discovery");
    let q_discovery_with_default = q.ask(&discovery_with_default).unwrap().value;

    let mut exploring_with_default = input("plan:p");
    exploring_with_default["stage"] = json!("exploring");
    let q_exploring_with_default = q.ask(&exploring_with_default).unwrap().value;
    // A question recorded before the rename keeps its old word and is read as it was.
    log.events.borrow_mut().last_mut().unwrap().payload["stage"] = json!("exploring");

    // 6) Already answered and 7) already cancelled (never default).
    let q_answered = q.ask(&input("plan:p")).unwrap().value;
    let owner_caller = Fixed(Ok(owner()));
    wired(&log, &owner_caller, &checkout)
        .answer(&q_answered, Some("A"), None, None, None)
        .unwrap();
    let q_cancelled = q.ask(&input("plan:p")).unwrap().value;
    q.cancel(&q_cancelled, "moot").unwrap();

    // 8) Asked on another machine m-2 (skipped when running for m-1).
    let other_machine = Fixed(Ok(fgos_questions::caller::Caller {
        machine: "m-2".into(),
        ..head("m-2/a", "head:coder-x")
    }));
    let q_other_machine = wired(&log, &other_machine, &checkout)
        .ask(&input("plan:p"))
        .unwrap()
        .value;

    let now = "2026-11-18T12:00:00.000Z";

    // Off switch (default_after_minutes = 0) appends nothing, own deadlines included.
    let off = apply_due_defaults(&log, "m-1", now, 0).unwrap();
    assert!(off.is_empty());
    assert_eq!(q.show(&q_due_own).unwrap().value.state, State::Open);

    // At 12:00 with default_after = 120, only the two due m-1 decision questions default.
    let applied = apply_due_defaults(&log, "m-1", now, 120).unwrap();
    assert_eq!(applied, vec![q_due_default.clone(), q_due_own.clone()]);

    // Second call is idempotent: appends nothing.
    let again = apply_due_defaults(&log, "m-1", now, 120).unwrap();
    assert!(again.is_empty());

    // Check states and event payloads.
    let shown_default = q.show(&q_due_default).unwrap().value;
    assert_eq!(shown_default.state, State::Defaulted);
    let d1 = shown_default.defaulted.as_ref().unwrap();
    assert_eq!(d1.at, now);
    assert_eq!(d1.deadline, "2026-11-18T12:00:00.000Z");
    assert_eq!(
        d1.default,
        "Without an answer the asker keeps store A for this plan."
    );
    let shown_own = q.show(&q_due_own).unwrap().value;
    assert_eq!(shown_own.state, State::Defaulted);
    assert_eq!(
        shown_own.defaulted.as_ref().unwrap().deadline,
        "2026-11-18T10:30:00.000Z"
    );

    assert_eq!(q.show(&q_future).unwrap().value.state, State::Open);
    assert_eq!(q.show(&q_boundary).unwrap().value.state, State::Open);
    assert_eq!(q.show(&q_discovery).unwrap().value.state, State::Open);
    assert_eq!(
        q.show(&q_discovery_with_default).unwrap().value.state,
        State::Open
    );
    assert_eq!(
        q.show(&q_exploring_with_default).unwrap().value.state,
        State::Open
    );
    assert_eq!(q.show(&q_answered).unwrap().value.state, State::Answered);
    assert_eq!(q.show(&q_cancelled).unwrap().value.state, State::Cancelled);
    assert_eq!(q.show(&q_other_machine).unwrap().value.state, State::Open);

    // A defaulted question may be acked, cancelled, or answered later by the owner (even after ack!).
    q.ack(&q_due_own).unwrap();
    assert_eq!(q.show(&q_due_own).unwrap().value.state, State::Acked);
    wired(&log, &owner_caller, &checkout)
        .answer(&q_due_own, Some("B"), None, None, None)
        .unwrap();
    assert_eq!(q.show(&q_due_own).unwrap().value.state, State::Answered);
    assert_eq!(
        refused(wired(&log, &owner_caller, &checkout).answer(
            &q_due_own,
            Some("A"),
            None,
            None,
            None
        ))
        .code,
        "question-already-answered"
    );
    q.cancel(&q_due_default, "superseded").unwrap();
    assert_eq!(
        q.show(&q_due_default).unwrap().value.state,
        State::Cancelled
    );
}

/// A valid question whose second option's `does` is `text`.
fn with_does(text: &str) -> Value {
    let mut value = input("plan:p");
    value["parts"]["options"][1]["does"] = json!(text);
    value
}

/// `TestFacts` for a place that knows only the machine `fg-server`.
struct KnowsOneMachine;

impl fgos_questions::facts::Facts for KnowsOneMachine {
    fn now(&self) -> String {
        FACTS.now()
    }
    fn mint_question_id(&self) -> Result<String, String> {
        FACTS.mint_question_id()
    }
    fn role_problem(&self, role: &str) -> Option<&'static str> {
        FACTS.role_problem(role)
    }
    fn machine_names(&self) -> Vec<String> {
        vec!["fg-server".into()]
    }
    fn checkout_head(&self, root: &std::path::Path) -> Result<(String, String), String> {
        FACTS.checkout_head(root)
    }
    fn replace_file(&self, dir: &std::path::Path, file: &str, bytes: &[u8]) -> Result<(), String> {
        FACTS.replace_file(dir, file, bytes)
    }
}

#[test]
fn an_option_that_asks_for_a_command_is_refused_until_it_names_a_known_machine() {
    let (log, checkout) = (MemLog::default(), checkout());
    let who = Fixed(Ok(head("m-1/a", "head:coder-x")));
    let q = wired(&log, &who, &checkout);
    let refused_at_machine =
        |value: Value| {
            let r = refused(q.ask(&value));
            assert_eq!(
                (r.code.as_str(), r.field.as_deref()),
                ("question-unclear", Some("parts.options[1]")),
                "{value}"
            );
            assert!(
                r.rule.as_deref().is_some_and(|rule| rule
                    .ends_with("fg-server-sqs7es, fg-server, fg-server2-jdp2bv, fg-server2")),
                "{r:?}"
            );
        };

    for does in [
        "You run `fgos gate grant --subject plans/p/reports/subject.json` in your terminal, at the repo root.",
        "In your terminal, at the repo root: fgos workflow propose --input frame.json.",
        "Paste this into a shell: cd repo && git status",
        "Bạn CHẠY lệnh cargo test ở gốc repo.",
        "On fg-server2x run: git status",
        "On some-other-box run: git status",
    ] {
        refused_at_machine(with_does(does));
    }
    // The ask word and the command may sit in different fields.
    let mut split = with_does("The command is fgos doctor.");
    split["parts"]["options"][1]["label"] = json!("Run it by hand");
    refused_at_machine(split);

    // The `does` texts of four questions as they were asked. They are data.
    // q-ldsbvej2cn
    let unnamed = "Anh chọn A, rồi chạy trong terminal của anh, tại thư mục gốc repo: fgos gate grant --subject plans/261222-1141-fast-p-pabnpvvakr/reports/validate-approve-subject.json. Em mở case, chạy worker, review, kiểm tra trước land rồi land.";
    for does in [
        unnamed,
        // q-r2q6omyomd
        "Anh chọn A, rồi chạy trong terminal của anh, tại thư mục gốc repo: fgos gate grant --subject plans/261222-1138-value-facts-intake-discover/reports/validate-approve-subject.json. Em chạy lần lượt các phase tới done.",
        // q-udi7prtqbc
        "Anh chọn A, rồi chạy trong terminal của anh, tại thư mục gốc repo: fgos gate grant --subject plans/261222-1329-fast-p-szbeke5db4/reports/validate-approve-subject.json. Em mở case, chạy worker, review, kiểm tra rồi land.",
    ] {
        refused_at_machine(with_does(does));
    }
    for does in [
        format!("{unnamed} trên máy fg-server2"),
        // q-d27ivr34tp
        "In a terminal on fg-server2 run: git -C /home/vantt/projects/forgent restore -- .fgos/config.yaml && fgos land --catch-up".to_owned(),
    ] {
        q.ask(&with_does(&does))
            .unwrap_or_else(|e| panic!("{does}: {e:?}"));
    }

    for does in [
        "In a terminal on fg-server2 run: fgos gate grant --subject plans/p/reports/subject.json",
        "In a terminal on FG-Server2-jdp2bv, run: fgos doctor",
        // No ask word.
        "Sets the store to the file's value with `fgos backlog set`.",
        // A program word with no argument, and an ask word only inside another word.
        "The owner may run it; the tool is git.",
        "A rerun of fgos doctor follows.",
        // The command comes before the ask word, so nothing asks the owner for it.
        "`fgos doctor` passes, git status is clean, nothing to run",
    ] {
        q.ask(&with_does(does))
            .unwrap_or_else(|e| panic!("{does}: {e:?}"));
    }

    // A program word that ends its field takes no argument from the next one.
    let mut ends_field = with_does("You run git");
    ends_field["parts"]["options"][1]["gain"] = json!("speed");
    q.ask(&ends_field)
        .unwrap_or_else(|e| panic!("{ends_field}: {e:?}"));

    // A known name inside a longer one does not count.
    let narrow = fgos_questions::usecase::Questions {
        facts: &KnowsOneMachine,
        ..wired(&log, &who, &checkout)
    };
    assert_eq!(
        refused(narrow.ask(&with_does("On fg-server2 run: git status")))
            .field
            .as_deref(),
        Some("parts.options[1]")
    );
    narrow
        .ask(&with_does("On fg-server run: git status"))
        .unwrap();

    // A discovery question that does offer options is checked; a migrated one is not.
    let mut discovery = with_does("run git status");
    discovery["stage"] = json!("discovery");
    refused_at_machine(discovery);
    let mut migrated = with_does("run git status");
    migrated["migrated"] = json!(true);
    q.ask(&migrated).unwrap();
}
