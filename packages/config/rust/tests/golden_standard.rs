//! Owning proof of the standard layer: what it holds, the order it merges in, and where each value
//! came from. Every case is built twice and must give the same layer.

use crate::common::{cases, files, refs};
use fgos_config::schema::Schemas;
use fgos_config::standard::Standard;
use fgos_yaml_doc::path::parse_path;
use serde_json::Value;

#[test]
fn standard_cases() {
    for case in cases("standard.v1.json") {
        let (id, input, expect) = (
            case["id"].as_str().unwrap(),
            &case["input"],
            &case["expect"],
        );
        let (schema_files, standard_files) = (
            files(&input["schemas"], true),
            files(&input["standard"], false),
        );
        let schemas = Schemas::parse(&refs(&schema_files)).unwrap();
        let build = || Standard::parse(&refs(&standard_files), &schemas);
        let standard = match build() {
            Ok(standard) => standard,
            Err(refusal) => {
                assert_eq!(refusal.code, expect["code"], "{id}");
                continue;
            }
        };
        assert_eq!(
            standard.value(),
            build().unwrap().value(),
            "{id}: not deterministic"
        );
        if !expect["value"].is_null() || case["expect"].get("value").is_some() {
            assert_eq!(standard.value(), &expect["value"], "{id}: value");
        }
        if let Some(order) = expect["order"].as_array() {
            let names: Vec<&str> = standard.files.iter().map(|f| f.name.as_str()).collect();
            assert_eq!(
                Value::from(names),
                Value::from(order.clone()),
                "{id}: order"
            );
        }
        for span in expect["spans"].as_array().into_iter().flatten() {
            let path = parse_path(span["path"].as_str().unwrap()).unwrap();
            let (file, at) = standard
                .span_of(&path)
                .unwrap_or_else(|| panic!("{id}: no span"));
            assert_eq!(
                (file, at.line as u64, at.column as u64),
                (
                    span["file"].as_str().unwrap(),
                    span["line"].as_u64().unwrap(),
                    span["column"].as_u64().unwrap()
                ),
                "{id}"
            );
        }
        for path in expect["absent"].as_array().into_iter().flatten() {
            let path = parse_path(path.as_str().unwrap()).unwrap();
            assert!(
                standard.value_at(&path).is_none(),
                "{id}: {path:?} should hold no value"
            );
        }
    }
}

/// A project that configures nothing must work on a machine that holds only Claude or only Codex.
/// A `prefer` list narrows the seat walk and never widens it (seat binding §6.3), so every producer
/// pool of agent executors in the standard names both `claude` and `openai`, and every
/// `tierFallback` tier names both families. Checker role pools (`roles.<role>.prefer`) are held to
/// the same rule: at standard rigor a checker only has to differ from the producer, so a machine
/// holding Claude and Codex seats one on each side.
#[test]
fn every_standard_agent_pool_names_both_claude_and_openai() {
    let (schemas, _) = Schemas::bundled().unwrap();
    let standard = Standard::bundled(&schemas).unwrap();
    let runner = &standard.value()["runner"];
    let names = |list: &Value| -> Vec<String> {
        list.as_array()
            .unwrap()
            .iter()
            .map(|entry| match entry {
                Value::String(name) => name.clone(),
                other => other["executor"].as_str().unwrap().to_string(),
            })
            .collect()
    };
    let mut gaps = Vec::new();
    let mut need_both = |path: String, names: Vec<String>| {
        for family in ["claude", "openai"] {
            if !names.iter().any(|name| name == family) {
                gaps.push(format!("{path} lacks {family}"));
            }
        }
    };
    let mut pools = 0;
    let mut lists = Vec::new();
    for (capability, entry) in runner["capabilities"].as_object().unwrap() {
        lists.push((
            format!("capabilities.{capability}.prefer"),
            &entry["prefer"],
        ));
    }
    for table in ["roles", "personas"] {
        for (key, scope) in runner[table].as_object().into_iter().flatten() {
            lists.push((format!("{table}.{key}.prefer"), &scope["prefer"]));
        }
    }
    for (path, list) in lists {
        if !list.is_array() {
            continue;
        }
        // A head pinned to a bypass pane (the secretary) is not a failover pool: only claude has such a
        // pane, and falling over to another family would change the head's permission mode.
        let pins_bypass = list.as_array().unwrap().iter().any(|entry| {
            let (Some(executor), Some(id)) =
                (entry["executor"].as_str(), entry["invocation"].as_str())
            else {
                return false;
            };
            runner["executors"][executor]["invocations"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|inv| inv["id"] == id && inv["permissionMode"] == "bypass")
        });
        if pins_bypass {
            continue;
        }
        let listed = names(list);
        if listed
            .iter()
            .all(|name| runner["executors"][name]["kind"] == "agent")
        {
            pools += 1;
            need_both(path, listed);
        }
    }
    for (tier, list) in runner["tierFallback"].as_object().unwrap() {
        need_both(format!("tierFallback.{tier}"), names(list));
    }
    assert!(
        pools >= 10,
        "the standard's agent pools were not found ({pools})"
    );
    assert!(gaps.is_empty(), "{gaps:#?}");
}

/// The standard's head panes: the secretary alone is pinned to a bypass invocation (moved from the retired
/// test/session-host/head-permission-mode.test.mjs), and that invocation carries the full confinement the bypass
/// pairing demands (`confinement_policy.rs` owns the pairing rule itself).
#[test]
fn only_the_secretary_head_is_pinned_to_a_bypass_pane_and_it_declares_full_confinement() {
    let (schemas, _) = Schemas::bundled().unwrap();
    let standard = Standard::bundled(&schemas).unwrap();
    let runner = &standard.value()["runner"];
    let invocation = |entry: &Value| -> Option<Value> {
        let (executor, id) = (entry["executor"].as_str()?, entry["invocation"].as_str()?);
        runner["executors"][executor]["invocations"]
            .as_array()?
            .iter()
            .find(|inv| inv["id"] == id)
            .cloned()
    };
    let mut bypass = Vec::new();
    for table in ["roles", "personas", "capabilities"] {
        for (key, scope) in runner[table].as_object().into_iter().flatten() {
            for entry in scope["prefer"].as_array().into_iter().flatten() {
                if let Some(inv) = invocation(entry).filter(|inv| inv["permissionMode"] == "bypass")
                {
                    let c = &inv["confinement"];
                    assert_eq!(
                        (&c["privateHome"], &c["isolatedSession"], &c["ownWorktree"]),
                        (&Value::Bool(true), &Value::Bool(true), &Value::Bool(true)),
                        "{table}.{key}"
                    );
                    assert!(inv["args"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|a| a == "--dangerously-skip-permissions"));
                    bypass.push(format!("{table}.{key}"));
                }
            }
        }
    }
    assert_eq!(bypass, vec!["personas.secretary".to_owned()]);
}
