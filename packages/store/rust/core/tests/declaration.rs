//! The form of a ledger declaration: what a document gives, what an undeclared ledger gets, what is refused.
use crate::common::{declarations, DECLARATION};
use fgos_store_core::{
    declaration::{Declarations, Durable, Keep, LedgerPolicy, Override, Reach, Shape},
    ledger::LedgerId,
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
