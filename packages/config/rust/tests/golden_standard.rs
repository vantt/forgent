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
        // A head pinned to a bypass pane (secretary, observer) is not a failover pool: only claude has such a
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

/// The standard's head panes: only the secretary and the observer are pinned to a bypass invocation (moved from the retired
/// test/session-host/head-permission-mode.test.mjs), and that invocation carries the full confinement the bypass
/// pairing demands (`confinement_policy.rs` owns the pairing rule itself).
#[test]
fn only_the_secretary_and_observer_heads_are_pinned_to_a_bypass_pane_with_full_confinement() {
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
    bypass.sort();
    assert_eq!(
        bypass,
        vec![
            "personas.observer".to_owned(),
            "personas.secretary".to_owned()
        ]
    );
}

// ---------------------------------------------------------------------------------------------
// Standard runner facts moved from Node tests that read the standard through the host.
// ---------------------------------------------------------------------------------------------

/// The `runner` section of the bundled standard layer.
fn standard_runner() -> Value {
    let (schemas, _) = Schemas::bundled().unwrap();
    let standard = Standard::bundled(&schemas).unwrap();
    standard.value()["runner"].clone()
}

fn invocations_of(runner: &Value, executor: &str) -> Vec<Value> {
    runner["executors"][executor]["invocations"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn invocation_by_id(runner: &Value, executor: &str, id: &str) -> Value {
    invocations_of(runner, executor)
        .into_iter()
        .find(|inv| inv["id"] == id)
        .unwrap_or_else(|| panic!("{executor}/{id} must exist"))
}

fn args_of(inv: &Value) -> Vec<String> {
    inv["args"]
        .as_array()
        .map(|args| {
            args.iter()
                .map(|a| a.as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// The argument right after `flag`, when the flag is present.
fn value_after(args: &[String], flag: &str) -> Option<String> {
    let at = args.iter().position(|a| a == flag)?;
    args.get(at + 1).cloned()
}

fn only_bwrap() -> Value {
    serde_json::json!({"backend": "bwrap"})
}

fn herdr_invocations(runner: &Value) -> Vec<(String, Value)> {
    let mut found = Vec::new();
    for (name, executor) in runner["executors"].as_object().unwrap() {
        for inv in executor["invocations"].as_array().into_iter().flatten() {
            if inv["adapter"] == "herdr-spawn" {
                found.push((name.clone(), inv.clone()));
            }
        }
    }
    found
}

#[test]
fn the_standard_gemini_executor_runs_agy_confined_and_passes_the_tier_model_on_every_invocation() {
    let runner = standard_runner();
    let executor = &runner["executors"]["gemini"];
    assert_eq!(executor["kind"], "agent");
    assert_eq!(executor["allowCrossProvider"], true);
    let invocations = invocations_of(&runner, "gemini");
    assert!(!invocations.is_empty());
    let ids: Vec<&str> = invocations
        .iter()
        .map(|inv| inv["id"].as_str().unwrap())
        .collect();
    for id in ["agy-herdr-bwrap", "agy-cli-bwrap"] {
        assert!(ids.contains(&id), "gemini must declare the {id} invocation");
    }
    for inv in &invocations {
        assert_eq!(inv["command"], "agy", "gemini invocations all run agy");
        // Without --model agy runs its default model whatever the tier asked for.
        assert_eq!(
            value_after(&args_of(inv), "--model").as_deref(),
            Some("{model}"),
            "{} must pass --model {{model}}",
            inv["id"]
        );
        assert_eq!(
            inv["confinement"],
            only_bwrap(),
            "{} runs confined",
            inv["id"]
        );
    }
    let headless = invocation_by_id(&runner, "gemini", "agy-cli-bwrap");
    assert_eq!(headless["via"], "cli");
    assert_eq!(headless["adapter"], "cli-spawn");
    assert!(args_of(&headless).contains(&"{prompt}".to_string()));
}

#[test]
fn the_standard_claude_model_policy_names_every_tier() {
    let runner = standard_runner();
    let mut tiers: Vec<&str> = runner["modelPolicies"]["claude"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    tiers.sort_unstable();
    assert_eq!(
        tiers,
        ["advanced", "flagship", "frontier", "mini", "nano", "standard"]
    );
}

#[test]
fn the_standard_gemini_executor_reads_gemini_model_policies_not_claudes() {
    let runner = standard_runner();
    assert_eq!(runner["executors"]["gemini"]["providerModel"], "gemini");
    let nano = runner["modelPolicies"]["gemini"]["nano"].as_str().unwrap();
    assert!(!nano.is_empty());
}

#[test]
fn the_standard_confined_claude_worker_grant_is_test_commands_and_four_fgos_read_verbs_with_no_git_write_grant(
) {
    let runner = standard_runner();
    let args = args_of(&invocation_by_id(&runner, "claude", "claude-cli-bwrap"));
    let allowed = value_after(&args, "--allowedTools").expect("--allowedTools present");
    assert_eq!(
        allowed.split(',').collect::<Vec<_>>(),
        [
            "Bash(cargo:*)",
            "Bash(node:*)",
            "Bash(npm test:*)",
            "Bash(fgos store:*)",
            "Bash(fgos supervisor queue:*)",
            "Bash(fgos supervisor plans:*)",
            "Bash(fgos workflow records:*)"
        ]
    );
    assert_eq!(
        value_after(&args, "--permission-mode").as_deref(),
        Some("acceptEdits")
    );
    assert!(
        !args
            .iter()
            .any(|a| a.contains("git add") || a.contains("git commit")),
        "no git add/commit grant in claude-cli-bwrap"
    );
    assert!(!args.contains(&"--dangerously-skip-permissions".to_string()));
}

#[test]
fn the_standard_declares_no_coding_classify_intake_executor() {
    // Its only consumer was removed, so the entry stayed orphaned and was retired.
    assert!(standard_runner()["executors"]
        .get("coding-classify-intake")
        .is_none());
}

#[test]
fn the_standard_declares_no_gather_executor() {
    // The one cross-provider path, retired: native Task-tool dispatch already met its documented reason.
    assert!(standard_runner()["executors"].get("gather").is_none());
}

#[test]
fn the_standard_capability_catalog_describes_impact_analysis_and_pane_labeling() {
    let runner = standard_runner();
    let impact = runner["capabilities"]["impact-analysis"]["description"]
        .as_str()
        .unwrap();
    assert!(!impact.is_empty());
    assert!(runner["capabilities"]["pane-labeling"]["description"].is_string());
}

#[test]
fn the_standard_claude_pane_runs_a_claude_repl_under_the_bwrap_posture() {
    let runner = standard_runner();
    let inv = invocation_by_id(&runner, "claude", "claude-herdr-bwrap");
    assert_eq!(inv["adapter"], "herdr-spawn");
    assert_eq!(inv["command"], "claude");
    assert_eq!(inv["confinement"], only_bwrap());
    assert_eq!(inv["interactiveMode"]["kind"], "claude");
    let args = args_of(&inv);
    assert!(
        !args.contains(&"--dangerously-skip-permissions".to_string()),
        "the posture is the OS sandbox; no bypass flag stands in for it"
    );
    assert!(
        !args.contains(&"--permission-mode".to_string()),
        "the permission mode is left to the operator settings"
    );
}

#[test]
fn the_standard_glm_has_no_pane_invocation_because_it_loops_in_a_pane() {
    let runner = standard_runner();
    assert!(invocations_of(&runner, "glm")
        .iter()
        .all(|inv| inv["adapter"] != "herdr-spawn"));
    assert_eq!(runner["executors"]["glm"]["providerModel"], "z-ai");
    assert_eq!(
        runner["modelPolicies"]["z-ai"]["standard"],
        "z-ai/glm-5.3-flash@openrouter"
    );
}

#[test]
fn the_standard_glm_is_headless_pi_through_openrouter_with_its_key_in_its_login_store() {
    let runner = standard_runner();
    assert_eq!(runner["executors"]["glm"]["providerModel"], "z-ai");
    let invocations = invocations_of(&runner, "glm");
    assert!(!invocations.is_empty() && invocations.iter().all(|inv| inv["command"] == "pi"));
    for inv in &invocations {
        assert_eq!(inv["credentialStore"]["use"], "pi");
        assert!(
            inv["credentialStore"]["files"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f == "auth.json"),
            "the OpenRouter key is in the auth.json of the store"
        );
        for var in [
            "OPENROUTER_API_KEY",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_AUTH_TOKEN",
        ] {
            assert!(inv["env"].get(var).is_none(), "{var} must not be set");
        }
    }
}

#[test]
fn the_standard_claude_family_differs_from_the_glm_family() {
    let runner = standard_runner();
    assert_eq!(runner["executors"]["claude"]["providerModel"], "claude");
    assert_ne!(
        runner["executors"]["claude"]["providerModel"],
        runner["executors"]["glm"]["providerModel"]
    );
}

#[test]
fn the_standard_gives_each_agent_family_exactly_one_executor() {
    let runner = standard_runner();
    let mut by_family: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for (id, entry) in runner["executors"].as_object().unwrap() {
        if entry["kind"] != "agent" {
            continue;
        }
        let family = entry["providerModel"]
            .as_str()
            .unwrap_or_else(|| panic!("{id} declares its family"));
        by_family
            .entry(family.to_string())
            .or_default()
            .push(id.clone());
    }
    for (family, ids) in by_family {
        assert_eq!(ids.len(), 1, "{family} is served by {}", ids.join(", "));
    }
}

#[test]
fn the_standard_non_claude_panes_run_confined_with_a_private_account_home() {
    let runner = standard_runner();
    // (executor, id, command, home variable, interactive kind, trust store kind, store key)
    let providers = [
        (
            "openai",
            "codex-herdr-bwrap",
            "codex",
            "CODEX_HOME",
            "codex",
            Some("codex-toml"),
            "codex",
        ),
        (
            "gemini",
            "agy-herdr-bwrap",
            "agy",
            "HOME",
            "agy",
            Some("agy"),
            "agy",
        ),
        (
            "xai",
            "omp-herdr-bwrap",
            "omp",
            "PI_CODING_AGENT_DIR",
            "omp",
            None,
            "omp",
        ),
    ];
    for (executor, id, command, home, kind, trust, store) in providers {
        let inv = invocation_by_id(&runner, executor, id);
        assert_eq!(inv["adapter"], "herdr-spawn", "{id}");
        assert_eq!(inv["command"], command, "{id}");
        assert_eq!(inv["confinement"], only_bwrap(), "{id}");
        assert_eq!(inv["interactiveMode"]["kind"], kind, "{id}");
        assert_eq!(
            inv["interactiveMode"]["trustStore"]["kind"].as_str(),
            trust,
            "{id}"
        );
        assert_eq!(
            (&inv["credentialStore"]["use"], &inv["credentialStore"]["homeEnv"]),
            (&Value::from(store), &Value::from(home)),
            "{id}: the agent state lives in the private home the confinement allocates, not in the real account directory"
        );
    }
}

#[test]
fn no_standard_herdr_invocation_passes_the_prompt_as_an_argument() {
    // The round types the brief pointer once the agent is up.
    let herdr = herdr_invocations(&standard_runner());
    assert!(!herdr.is_empty());
    for (name, inv) in herdr {
        assert!(
            !args_of(&inv).iter().any(|a| a.contains("{prompt}")),
            "{name}/{} must not carry {{prompt}} in its args",
            inv["id"]
        );
    }
}

#[test]
fn no_standard_herdr_invocation_relies_on_a_bypass_flag_in_place_of_the_sandbox() {
    let runner = standard_runner();
    let herdr = herdr_invocations(&runner);
    assert!(!herdr.is_empty());
    for (name, inv) in &herdr {
        assert_eq!(
            inv["confinement"]["backend"], "bwrap",
            "{name}/{} is confined",
            inv["id"]
        );
        // The one declared bypass invocation (a head's) carries its flag inside the sandbox; its pairing with
        // the full posture is asserted by the secretary-head case above.
        if inv["permissionMode"] == "bypass" {
            continue;
        }
        for arg in args_of(inv) {
            let lower = arg.to_lowercase();
            assert!(
                !lower.contains("dangerously") && !lower.contains("bypass"),
                "{name}/{} passes {arg}",
                inv["id"]
            );
        }
    }
    // codex keeps its own sandbox off only because bwrap encloses it, and never asks for approval nobody can give.
    let codex = args_of(&invocation_by_id(&runner, "openai", "codex-herdr-bwrap"));
    assert_eq!(codex[..4], ["-s", "danger-full-access", "-a", "never"]);
}

#[test]
fn the_standard_codex_pane_keeps_its_session_in_its_own_process_never_on_the_shared_daemon() {
    // The codex TUI otherwise hands its session to a background app-server daemon whose updater can swap in
    // a newer release mid-run; a reopened thread then runs under codex's own workspace-write sandbox and every
    // command fails. --no-daemon keeps -s danger-full-access in force for the whole session.
    let runner = standard_runner();
    let args = args_of(&invocation_by_id(&runner, "openai", "codex-herdr-bwrap"));
    assert!(args.contains(&"--no-daemon".to_string()), "{args:?}");
}

#[test]
fn the_standard_holds_no_account_inventory_because_it_is_machine_global() {
    // Credential paths belong to ~/.fgos/config.json, never to the standard or a project file.
    assert!(standard_runner().get("providers").is_none());
}

#[test]
fn every_standard_invocation_that_declares_a_login_store_reads_the_store_its_command_logs_in() {
    let runner = standard_runner();
    let mut checked = 0;
    for (executor_id, entry) in runner["executors"].as_object().unwrap() {
        for inv in entry["invocations"].as_array().into_iter().flatten() {
            let store = &inv["credentialStore"];
            if store.is_null() {
                continue;
            }
            checked += 1;
            let label = format!("{executor_id}/{}", inv["id"]);
            assert_eq!(
                inv["confinement"]["backend"], "bwrap",
                "{label}: only a confined invocation reads a store through a private home"
            );
            let command = std::path::Path::new(inv["command"].as_str().unwrap())
                .file_name()
                .unwrap()
                .to_str()
                .unwrap();
            assert_eq!(
                store["use"], command,
                "{label}: the store key is the command's CLI"
            );
            let home = store["homeEnv"].as_str().unwrap();
            assert!(
                inv["env"].get(home).is_none(),
                "{label}: the driver sets {home}; env does not point at the real store"
            );
        }
    }
    assert!(checked > 0, "no login store found in the standard");
}

#[test]
fn no_standard_invocation_id_names_the_account_it_is_leased() {
    // An account is leased at launch, so the id does not carry its name.
    let named = [
        "fgovn",
        "tetnu",
        "tetcu72",
        "vantt",
        "openrouter",
        "gemini-tetcu72",
    ];
    let runner = standard_runner();
    for (executor_id, entry) in runner["executors"].as_object().unwrap() {
        for inv in entry["invocations"].as_array().into_iter().flatten() {
            if inv["credentialStore"].is_null() {
                continue;
            }
            let id = inv["id"].as_str().unwrap();
            assert!(
                !named.iter().any(|n| id.ends_with(&format!("-{n}"))),
                "{executor_id}/{id} names its account"
            );
        }
    }
}

#[test]
fn the_standard_capability_catalog_holds_the_jobs_tool_abilities_and_coding_rows() {
    let runner = standard_runner();
    let mut keys: Vec<&str> = runner["capabilities"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    let mut want = vec![
        "advise",
        "execute",
        "review",
        "impact-analysis",
        "pane-labeling",
        "choice-model",
        "fgos-coding-implement",
        "code:implement",
        "code:review",
        "code:test",
        "code:debug",
        "code:refactor",
        "docs:write",
        "coding:discover",
        "coding:*",
        "code:*",
    ];
    want.sort_unstable();
    assert_eq!(keys, want);
}

#[test]
fn the_standard_job_and_coding_capabilities_declare_the_serves_set_of_the_doctrine_table() {
    // The shape of `serves` is the runner schema's, owned by golden_validate.rs.
    use serde_json::json;
    let runner = standard_runner();
    let expected = [
        (
            "advise",
            json!({"outputKind": "decision", "mutates": false}),
        ),
        ("execute", json!({"outputKind": "change", "mutates": true})),
        ("review", json!({"outputKind": "finding", "mutates": false})),
        (
            "docs:write",
            json!({"outputKind": "change", "domain": "docs", "mutates": true}),
        ),
        (
            "code:implement",
            json!({"outputKind": "change", "domain": "code", "mutates": true}),
        ),
        (
            "code:review",
            json!({"outputKind": "finding", "domain": "code", "mutates": false}),
        ),
        (
            "code:test",
            json!({"outputKind": "verification", "domain": "code"}),
        ),
        (
            "code:debug",
            json!({"outputKind": "finding", "domain": "code"}),
        ),
        (
            "code:refactor",
            json!({"outputKind": "change", "domain": "code", "mutates": true, "behaviorPreserving": true}),
        ),
    ];
    for (name, serves) in expected {
        assert_eq!(
            runner["capabilities"][name]["serves"], serves,
            "{name}.serves"
        );
    }
}
