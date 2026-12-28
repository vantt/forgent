//! The form of a ledger declaration: what a document gives, what an undeclared ledger gets, what is refused.
use crate::common::{declarations, note, Machine, DECLARATION};
use fgos_store_core::{
    declaration::{Declarations, Durable, Keep, LedgerPolicy, Override, Reach, Shape, Window},
    ledger::LedgerId,
    order::Positions,
    ports::{
        ledger::Ledger,
        window::{day_of, deletable, end_day, WindowName},
    },
    store::Store,
};
use serde_json::{json, Value};

fn id(name: &str) -> LedgerId {
    LedgerId::parse(name).unwrap()
}

fn load(document: Value) -> Result<Declarations, String> {
    let mut declarations = Declarations::new();
    declarations
        .add_document(&document.to_string())
        .map(|()| declarations)
        .map_err(|e| e.detail)
}

fn types(items: &[(&str, &str)]) -> Value {
    items
        .iter()
        .map(|(name, domain)| {
            json!({"type": name, "domain": domain, "schemaVersion": 1, "scope": "project", "sealOnWrite": false})
        })
        .collect()
}

fn schema_accepts(document: &Value) -> bool {
    let schema: Value = serde_json::from_str(include_str!(
        "../../../contracts/ledger-declaration.schema.v1.json"
    ))
    .unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .is_valid(document)
}

#[test]
fn a_named_ledger_takes_todays_value_for_every_key_it_leaves_out() {
    let declared = declarations();
    let policy = |name| declared.policy(&id(name), None);
    assert_eq!(policy("project:alpha"), LedgerPolicy::TODAY);
    assert_eq!(policy("project:beta").durable, Durable::None);
    assert_eq!(policy("project:gamma").sync, Reach::Machine);
}

#[test]
fn a_document_without_ledgers_stands_for_project_and_one_ledger_per_domain() {
    let older = load(
        json!({"v":1,"types": types(&[("sample.noted", "sample"), ("decision", "decisions")])}),
    )
    .unwrap();
    for name in ["project", "project:sample", "project:decisions"] {
        assert_eq!(older.policy(&id(name), None), LedgerPolicy::TODAY, "{name}");
    }
    assert_eq!(
        older.policy(&id("project:other"), None),
        LedgerPolicy::UNDECLARED
    );
}

#[test]
fn an_undeclared_ledger_is_never_pushed_and_never_pruned() {
    let policy = declarations().policy(&id("project:other"), None);
    assert_eq!(
        (policy.sync, policy.durable, policy.keep),
        (Reach::Peers, Durable::None, Keep::Forever)
    );
}

#[test]
fn what_was_recorded_beats_an_older_document_and_loses_to_a_named_ledger() {
    let left_git = LedgerPolicy {
        durable: Durable::None,
        ..LedgerPolicy::TODAY
    };
    let older = load(json!({"v":1,"types": types(&[("sample.noted", "sample")])})).unwrap();
    assert_eq!(
        older.policy(&id("project:sample"), Some(left_git)),
        left_git
    );
    assert_eq!(older.policy(&id("project:other"), Some(left_git)), left_git);
    assert_eq!(
        declarations().policy(&id("project:alpha"), Some(left_git)),
        LedgerPolicy::TODAY
    );
}

#[test]
fn a_projects_override_changes_place_and_retention_together() {
    let mut declared =
        load(json!({"v":1,"types": [], "ledgers": [{"ledger":"project:m","state":"mergeable"}]}))
            .unwrap();
    let to = Override {
        durable: Durable::None,
        keep: Keep::Days(30),
    };
    declared.override_ledger(id("project:m"), to).unwrap();
    let policy = declared.policy(&id("project:m"), None);
    assert_eq!(
        (policy.durable, policy.keep),
        (Durable::None, Keep::Days(30))
    );
    let still_in_git = Override {
        durable: Durable::Git,
        keep: Keep::Days(30),
    };
    assert!(declared
        .override_ledger(id("project:m"), still_in_git)
        .is_err());
    assert!(
        declarations()
            .override_ledger(id("project:alpha"), to)
            .is_err(),
        "an ordered ledger cannot be pruned"
    );
}

#[test]
fn several_owners_add_their_own_folds_to_one_ledger_and_must_agree_on_it() {
    let mut declared = declarations();
    let second = |fold: &str, durable: &str| {
        json!({"v":1,"types":[],"ledgers":[{"ledger":"project:alpha","durable":durable,
               "folds":[{"name":fold,"ruleVersion":3}]}]})
        .to_string()
    };
    declared.add_document(&second("more", "git")).unwrap();
    assert_eq!(
        declared
            .fold(&id("project:alpha"), "more")
            .unwrap()
            .rule_version,
        3
    );
    assert_eq!(
        declared
            .fold(&id("project:alpha"), "notes")
            .unwrap()
            .rule_version,
        1
    );
    assert!(declared.add_document(&second("third", "none")).is_err());
    assert!(declared.add_document(&second("notes", "git")).is_err());
    assert!(declared.fold(&id("project:alpha"), "third").is_none());
}

#[test]
fn a_refused_document_adds_nothing_and_says_why() {
    let ledger = |entry: Value| json!({"v":1,"types":[],"ledgers":[entry]});
    for (document, why) in [
        (
            ledger(json!({"ledger":"project:a","keep":30,"durable":"none"})),
            "mergeable",
        ),
        (
            ledger(json!({"ledger":"project:a","keep":30,"state":"mergeable"})),
            "durable place",
        ),
        (ledger(json!({"ledger":"local"})), "project"),
        (ledger(json!({"ledger":"project:a","keep":0})), "forever"),
        (ledger(json!({"ledger":"project:a","extra":1})), "extra"),
        (json!({"v":2,"types":[]}), "version"),
        (
            json!({"v":1,"types":[{"type":"a.b","domain":"a","schemaVersion":1,"scope":"branch","sealOnWrite":false}]}),
            "scope",
        ),
        (
            json!({"v":1,"types": types(&[("other.noted", "sample")])}),
            "domain",
        ),
        (
            json!({"v":1,"types": types(&[("store.noted", "store")])}),
            "reserved",
        ),
        (
            json!({"v":1,"types": types(&[("sample.noted", "sample"), ("sample.noted", "sample")])}),
            "already",
        ),
    ] {
        let detail = load(document.clone()).unwrap_err();
        assert!(detail.contains(why), "{document}: {detail}");
    }
    let mut declared = declarations();
    assert!(declared.add_document(DECLARATION).is_err());
    assert_eq!(
        declared.policy(&id("project:alpha"), None).state,
        Shape::Ordered
    );
}

#[test]
fn the_schema_and_the_loader_accept_the_same_documents() {
    for (document, ok) in [
        (serde_json::from_str::<Value>(DECLARATION).unwrap(), true),
        (
            json!({"v":1,"types": types(&[("sample.noted", "sample")])}),
            true,
        ),
        (
            json!({"v":1,"types":[],"ledgers":[{"ledger":"project","keep":7,"durable":"none","state":"mergeable"}]}),
            true,
        ),
        (
            json!({"v":1,"types":[],"ledgers":[{"ledger":"project","keep":7}]}),
            false,
        ),
        (
            json!({"v":1,"types":[],"ledgers":[{"ledger":"branch:x"}]}),
            false,
        ),
        (json!({"v":1,"types": types(&[("x.y", "store")])}), false),
    ] {
        assert_eq!(schema_accepts(&document), ok, "schema: {document}");
        assert_eq!(load(document.clone()).is_ok(), ok, "loader: {document}");
    }
}

fn window_entry() -> Value {
    json!({"ledger":"project:w","durable":"git-window","keep":7,"state":"mergeable",
           "folds":[{"name":"seen","ruleVersion":1}]})
}

/// [`window_entry`] with `key` set, or removed for a null.
fn window_with(key: &str, value: Value) -> Value {
    let mut entry = window_entry();
    match value {
        Value::Null => drop(entry.as_object_mut().unwrap().remove(key)),
        value => entry[key] = value,
    }
    json!({"v":1,"types":[],"ledgers":[entry]})
}

#[test]
fn a_window_ledger_is_recorded_as_mergeable_kept_for_ever_without_a_durable_place() {
    let document = window_with("period", Value::Null);
    assert!(schema_accepts(&document));
    let mut declared = load(document).unwrap();
    let w = id("project:w");
    assert_eq!(
        declared.policy(&w, None),
        LedgerPolicy {
            durable: Durable::None,
            state: Shape::Mergeable,
            ..LedgerPolicy::TODAY
        }
    );
    assert_eq!(declared.window(&w), Some(Window { days: 7, period: 7 }));
    assert_eq!(declared.to_record().collect::<Vec<_>>(), [&w]);
    let shorter = load(window_with("period", json!(2))).unwrap();
    assert_eq!(shorter.window(&w), Some(Window { days: 7, period: 2 }));
    for to in [
        Override {
            durable: Durable::Git,
            keep: Keep::Forever,
        },
        Override {
            durable: Durable::None,
            keep: Keep::Days(3),
        },
    ] {
        assert!(declared.override_ledger(w.clone(), to).is_err());
    }
}

#[test]
fn a_window_declaration_that_breaks_a_rule_is_refused_by_the_loader_and_the_schema() {
    for (document, why) in [
        (window_with("keep", Value::Null), "number of days"),
        (window_with("keep", json!("forever")), "number of days"),
        (window_with("state", Value::Null), "mergeable"),
        (window_with("state", json!("ordered")), "mergeable"),
        (window_with("folds", json!([])), "fold"),
        (window_with("ledger", json!("project")), "project:<name>"),
        (window_with("period", json!(0)), "period"),
        (window_with("durable", json!("git")), "durable place"),
        (
            json!({"v":1,"types":[],"ledgers":[{"ledger":"project:w","period":1}]}),
            "period",
        ),
    ] {
        let detail = load(document.clone()).unwrap_err();
        assert!(detail.contains(why), "{document}: {detail}");
        assert!(!schema_accepts(&document), "schema: {document}");
    }
    // The one rule the schema cannot state.
    let detail = load(window_with("period", json!(8))).unwrap_err();
    assert!(detail.contains("period"), "{detail}");
}

#[test]
fn two_documents_of_one_window_ledger_must_agree_on_the_window() {
    let again = |mut entry: Value| {
        let mut declared = load(window_with("period", Value::Null)).unwrap();
        entry["folds"][0]["name"] = json!("more");
        declared.add_document(&json!({"v":1,"types":[],"ledgers":[entry]}).to_string())
    };
    assert!(again(window_entry()).is_ok());
    let mut recorded_form = window_entry();
    recorded_form["durable"] = json!("none");
    recorded_form["keep"] = json!("forever");
    for other in [
        window_with("keep", json!(8))["ledgers"][0].clone(),
        window_with("period", json!(1))["ledgers"][0].clone(),
        recorded_form,
    ] {
        assert!(again(other.clone()).is_err(), "{other}");
    }
}

#[test]
fn a_program_that_declares_no_window_neither_pushes_nor_prunes_what_a_store_recorded() {
    let machine = Machine::new(1);
    let w = id("project:w");
    let mut declared = declarations();
    declared
        .add_document(&window_with("period", Value::Null).to_string())
        .unwrap();
    let mut store = Store::open_for_writing(
        machine.ports(),
        declared,
        Vec::new(),
        "writer",
        Box::new(|text: &str| text.to_owned()),
    )
    .unwrap();
    store.ledger(&w).unwrap().append(&[note("kept")]).unwrap();
    let mut without = Store::open_for_reading(machine.ports(), declarations(), Vec::new()).unwrap();
    assert_eq!(without.held().unwrap().len(), 1);
    assert_eq!(without.due_for_durable(&Positions::new()).unwrap(), []);
    assert_eq!(without.prune(&w, "2999-01-01T00:00:00.000Z").unwrap(), 0);
}

#[test]
fn a_ref_is_named_by_the_end_day_of_its_period_and_deleted_a_window_after_it() {
    // (today, days, period, end day of the ref written today)
    for (today, days, period, end) in [
        (13, 7, 7, 14),
        (14, 7, 7, 21),
        (14, 7, 3, 15),
        (15, 7, 3, 18),
        (15, 7, 1, 16),
    ] {
        assert_eq!(end_day(today, period), end, "day {today}, period {period}");
        assert!(!deletable(end + u64::from(days) - 1, end, days));
        assert!(deletable(end + u64::from(days), end, days));
        // Git holds an event written today at least `days` days and under `days` + `period`.
        let held = end + u64::from(days) - today;
        assert!(held > u64::from(days) && held <= u64::from(days + period));
    }
    for (timestamp, day) in [
        ("1970-01-01T00:00:00.000Z", 0),
        ("2000-02-29T23:59:59.999Z", 11_016),
        ("2000-03-01T00:00:00.000Z", 11_017),
        ("2026-12-28T00:00:00.000Z", 20_815),
    ] {
        assert_eq!(day_of(timestamp).unwrap(), day, "{timestamp}");
    }
    assert!(day_of("yesterday").is_err());

    let name = WindowName::new(&id("project:allocation"), 20_818, "host.one").unwrap();
    assert_eq!(name.to_string(), "allocation.20818.host.one");
    assert_eq!(WindowName::parse(&name.to_string()), Some(name));
    assert!(WindowName::new(&id("project"), 1, "host").is_err());
    for foreign in [
        "allocation",
        "allocation.20818",
        "allocation.020818.h",
        "a.x.h",
    ] {
        assert_eq!(WindowName::parse(foreign), None, "{foreign}");
    }
}
