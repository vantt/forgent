//! Opt-in live eval of the `domain` kind against the real service. Every test here is `#[ignore]`: the owner runs
//! `cargo test -p fgos-choice-clef --test live_eval -- --ignored --nocapture` where the two Clef values are in a
//! secrets source (environment, the project secrets file or the global one). It reads backlog rows whose `domain`
//! fact is set through `fgos backlog` (the door every reader uses), asks `domain` of each title at the kind's
//! threshold (0.6) and prints right / wrong / silent. With either value found nowhere it panics, naming the places
//! searched and no value: an eval that cannot reach the service never passes empty.
use fgos_choice::kinds::Kinds;
use fgos_choice::testing::MemoryLog;
use fgos_choice::{choose, ChooseRequest, Outcome};
use fgos_choice_clef::{missing_report, Clef, Settings};
use std::path::PathBuf;
use std::process::Command;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn fgos(args: &[&str]) -> serde_json::Value {
    let bin = std::env::var("FGOS_BIN").unwrap_or_else(|_| "fgos".to_owned());
    let output = Command::new(bin)
        .args(args)
        .arg("--json")
        .current_dir(repo())
        .output()
        .expect("the fgos binary must run (set FGOS_BIN to name it)");
    assert!(output.status.success(), "fgos {args:?} failed");
    serde_json::from_slice(&output.stdout).expect("fgos --json answer")
}

/// `(id, title, domain)` of up to `limit` open rows whose `domain` fact is set.
fn rows_with_a_domain(limit: usize) -> Vec<(String, String, String)> {
    let order = fgos(&["backlog", "query", "order"]);
    let ids: Vec<String> = order["data"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|item| item["id"].as_str().map(str::to_owned))
        .collect();
    let mut rows = Vec::new();
    for id in ids {
        if rows.len() >= limit {
            break;
        }
        let shown = fgos(&["backlog", "show", &id]);
        let data = &shown["data"];
        let (title, domain) = (data["title"].as_str(), data["domain"].as_str());
        if let (Some(title), Some(domain)) = (title, domain.filter(|d| !d.is_empty())) {
            rows.push((id, title.to_owned(), domain.to_owned()));
        }
    }
    rows
}

#[test]
#[ignore = "live: calls the real Clef service with the owner's secrets"]
fn the_domain_kind_over_rows_with_a_known_domain_reports_right_wrong_and_silent_at_threshold_0_6() {
    let root = fgos_config::secrets_seam::main_checkout_root(&repo()).unwrap_or_else(repo);
    let Some(model) = Clef::from_project(&root, Settings::default()) else {
        panic!(
            "the live eval needs the Clef account id and token; they resolve from nowhere: {}. Put FGOS_CLEF_ACCOUNT_ID and FGOS_CLEF_TOKEN in the environment, the project secrets file or the global secrets file.",
            missing_report(&root).join("; ")
        );
    };
    let kinds = Kinds::load(&repo()).unwrap();
    let limit = std::env::var("FGOS_CHOICE_EVAL_LIMIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let rows = rows_with_a_domain(limit);
    assert!(
        !rows.is_empty(),
        "no backlog row carries a domain fact: nothing to evaluate"
    );

    let (mut right, mut wrong, mut silent) = (0usize, 0usize, 0usize);
    for (id, title, domain) in &rows {
        let request: ChooseRequest = serde_json::from_value(serde_json::json!({
            "job": "live-eval",
            "state": {"text": title},
            "questions": {"d": {"kind": "domain"}}
        }))
        .unwrap();
        let answered = choose(&request, &kinds, Some(&model), &MemoryLog::default()).unwrap();
        match &answered.answers["d"] {
            Outcome::Chose { choice, .. } if choice == domain => right += 1,
            Outcome::Chose { choice, .. } => {
                wrong += 1;
                println!("wrong {id}: chose {choice}, row says {domain}");
            }
            _ => silent += 1,
        }
    }
    let total = rows.len();
    println!(
        "domain @0.6 over {total} rows: right {right}, wrong {wrong}, silent {silent} (silent rate {:.0}%)",
        100.0 * silent as f64 / total as f64
    );
}
