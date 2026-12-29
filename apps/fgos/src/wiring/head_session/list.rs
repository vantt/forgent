//! `session list`: a read-only join of Identity's live holders with the placement records of the project's head
//! lineages. Identity owns who is live; a placement owns a sleeping or retired head. A live holder wins over a
//! sleeping or retired record, and a live head with no placement (a lead started by hand under its short role) still
//! appears from Identity.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Map, Value};

use fgos_session_host::{placement, rotation::handoff};

/// The rows of `session list` for the project at `root`, sorted by role.
pub fn list(root: &Path) -> Result<Vec<Value>, String> {
    let (state, _) = fgos_holder_lock::state_root();
    let unavailable = |r: fgos_identity::Refusal| {
        format!(
            "identity-unavailable: Identity did not list sessions: {}: {}",
            r.reason, r.detail
        )
    };
    let project = fgos_identity::project_info(&state, root).map_err(unavailable)?;
    let listed = fgos_identity::directory::list(
        &state,
        Some(&project.id),
        false,
        &fgos_process::facts::judge_here,
        None,
    )
    .map_err(unavailable)?;
    let sessions = serde_json::to_value(listed.sessions)
        .map_err(|e| format!("identity-unavailable: Identity returned no sessions list: {e}"))?;
    let lineages = lineages_dir(&root.join(".fgos"))?;
    let mut rows = join(
        sessions.as_array().map(Vec::as_slice).unwrap_or_default(),
        &lineages,
    )?;
    // What a live head's running ticket is waiting on, so a quiet head is told apart from a stopped one.
    let now = wall_now_ms();
    for row in &mut rows {
        if row["state"] != "live" {
            continue;
        }
        let role = row["role"].as_str().unwrap_or_default();
        if let Some(waiting) = fgos_run_supervisor::head_ticket::waiting_line(root, role, now) {
            row["waiting"] = json!(waiting);
        }
    }
    Ok(rows)
}

fn wall_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or_default()
}

/// The folder every lineage folder sits in, spelled by the lineage door.
fn lineages_dir(fgos_dir: &Path) -> Result<std::path::PathBuf, String> {
    let one = handoff::lineage_dir(fgos_dir, "lead", "list").map_err(|e| e.to_string())?;
    Ok(one.parent().map(Path::to_path_buf).unwrap_or(one))
}

/// The join of Identity's `sessions` (its `identity list` records) with the lineage folders under `lineages`.
pub fn join(sessions: &[Value], lineages: &Path) -> Result<Vec<Value>, String> {
    // Identity lists unknown liveness too: it is not proof a holder ended. Remote entries are not local holders.
    let mut holders: BTreeMap<String, &Value> = BTreeMap::new();
    for session in sessions {
        if matches!(session["liveness"].as_str(), Some("remote" | "dead")) {
            continue;
        }
        for role in session["roles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if role.starts_with("head:") || role.starts_with("lead:") {
                holders.insert(role.to_owned(), session);
            }
        }
    }
    let mut names: Vec<String> = match std::fs::read_dir(lineages) {
        Ok(entries) => entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("{}: {e}", lineages.display())),
    };
    names.sort();
    let mut rows: BTreeMap<String, Value> = BTreeMap::new();
    for name in names {
        let Some(record) = placement::read(&lineages.join(&name)).map_err(|e| e.to_string())?
        else {
            continue;
        };
        let Some(role) = record["role"]
            .as_str()
            .filter(|r| !r.is_empty())
            .map(str::to_owned)
        else {
            continue;
        };
        let holder = holders.get(&role).copied().or_else(|| {
            holders.values().copied().find(|s| {
                let head = &s["ids"]["head"];
                matches!((head["persona"].as_str(), head["name"].as_str()), (Some(p), Some(n)) if format!("{p}-{n}") == name)
            })
        });
        let state = match (holder, record["retiredReason"].as_str()) {
            (Some(_), _) => "live",
            (None, Some("sleep")) => "sleeping",
            (None, _) => "retired",
        };
        let mut row = Map::new();
        row.insert("role".into(), json!(role));
        // A field the record lacks is left out, as the Node join left it.
        if let Some(persona) = record.get("persona") {
            row.insert("persona".into(), persona.clone());
        }
        row.insert("state".into(), json!(state));
        if let Some(started) = record.get("startedAt") {
            row.insert("startedAt".into(), started.clone());
        }
        if let Some(account) = leased_account(record["runDir"].as_str()) {
            row.insert("account".into(), json!(account));
        }
        if truthy(&record["activationId"]) {
            row.insert("activationId".into(), record["activationId"].clone());
        }
        if holder.is_none() {
            for key in ["wakeAt", "plan", "phase", "retiredAt"] {
                if !record[key].is_null() {
                    row.insert(key.into(), record[key].clone());
                }
            }
        }
        rows.insert(role, Value::Object(row));
        if let Some(held) = holder {
            holders.retain(|_, s| !std::ptr::eq(*s, held));
        }
    }
    // Heads without a placement (and hand-started short-role leads) still appear from Identity.
    for (role, session) in holders {
        let mut row = json!({
            "role": role,
            "persona": session["ids"]["head"]["persona"].as_str(),
            "state": "live",
        });
        if let Some(registered) = session.get("registeredAt") {
            row["startedAt"] = registered.clone();
        }
        rows.insert(role, row);
    }
    Ok(rows.into_values().collect())
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => false,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
        _ => true,
    }
}

/// The provider account a head's run leased, `provider/accountId`, from the run's selection record; `None` when it
/// holds none or the record cannot be read.
fn leased_account(run_dir: Option<&str>) -> Option<String> {
    let run_dir = run_dir.filter(|d| !d.is_empty())?;
    let text = std::fs::read(Path::new(run_dir).join("provider-capacity-selection.json")).ok()?;
    let selection: Value = serde_json::from_slice(&text).ok()?;
    if selection["status"].as_str() != Some("selected") {
        return None;
    }
    let provider = selection["provider"].as_str().filter(|s| !s.is_empty())?;
    let account = selection["accountId"].as_str().filter(|s| !s.is_empty())?;
    Some(format!("{provider}/{account}"))
}

/// One line per head for the human answer.
pub fn text(rows: &[Value]) -> String {
    if rows.is_empty() {
        return "no heads".to_owned();
    }
    rows.iter()
        .map(|row| {
            let mut line = format!(
                "{} {}",
                row["role"].as_str().unwrap_or_default(),
                row["state"].as_str().unwrap_or_default()
            );
            if let Some(waiting) = row["waiting"].as_str() {
                line.push_str(&format!(" · {waiting}"));
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lineage(root: &Path, name: &str, record: Value) {
        placement::write(&root.join(name), &record).unwrap();
    }

    #[test]
    fn a_live_holder_wins_a_sleeping_or_retired_record_and_a_head_without_a_placement_comes_from_identity(
    ) {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-head-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let run = root.join("run");
        std::fs::create_dir_all(&run).unwrap();
        std::fs::write(
            run.join("provider-capacity-selection.json"),
            r#"{"status":"selected","provider":"claude","accountId":"a1"}"#,
        )
        .unwrap();
        let key = json!({"host": "terminal", "key": "k"});
        lineage(
            &root,
            "secretary-miu",
            json!({"role": "head:secretary-miu", "persona": "secretary", "placement": key,
            "startedAt": "s1", "runDir": run, "activationId": "act", "retiredAt": "r", "retiredReason": "sleep", "wakeAt": "w"}),
        );
        lineage(
            &root,
            "shaper-a",
            json!({"role": "head:shaper-a", "persona": "shaper", "placement": key,
            "startedAt": "s2", "retiredReason": "sleep", "wakeAt": "w2", "plan": "plans/x", "phase": "01", "retiredAt": "r2"}),
        );
        lineage(
            &root,
            "shaper-b",
            json!({"role": "head:shaper-b", "persona": "shaper", "placement": key,
            "startedAt": "s3", "retiredAt": "r3", "retiredReason": "done"}),
        );
        lineage(&root, "planner-x", json!({"role": "head:planner-x"}));
        let sessions = [
            // Held by its role.
            json!({"liveness": "alive", "roles": ["head:secretary-miu"], "registeredAt": "t0"}),
            // A lead started by hand under its short role, with no placement.
            json!({"liveness": "unknown", "roles": ["lead:ABC"], "ids": {"head": {"persona": "lead"}}, "registeredAt": "t1"}),
            // A remote or dead holder is no local holder.
            json!({"liveness": "remote", "roles": ["head:shaper-b"]}),
            json!({"liveness": "dead", "roles": ["head:shaper-a"]}),
        ];
        let rows = join(&sessions, &root).unwrap();
        assert_eq!(
            rows,
            vec![
                json!({"role": "head:secretary-miu", "persona": "secretary", "state": "live", "startedAt": "s1",
                    "account": "claude/a1", "activationId": "act"}),
                json!({"role": "head:shaper-a", "persona": "shaper", "state": "sleeping", "startedAt": "s2",
                    "wakeAt": "w2", "plan": "plans/x", "phase": "01", "retiredAt": "r2"}),
                json!({"role": "head:shaper-b", "persona": "shaper", "state": "retired", "startedAt": "s3",
                    "retiredAt": "r3"}),
                json!({"role": "lead:ABC", "persona": "lead", "state": "live", "startedAt": "t1"}),
            ]
        );
        // A live holder found by its head ids, not its role, is consumed by that lineage and listed once.
        let by_ids = [
            json!({"liveness": "alive", "roles": ["head:shaper-b-2"], "ids": {"head": {"persona": "shaper", "name": "b"}}}),
        ];
        let rows = join(&by_ids, &root).unwrap();
        assert_eq!(rows.iter().filter(|r| r["state"] == "live").count(), 1);
        assert_eq!(
            rows.iter().find(|r| r["role"] == "head:shaper-b").unwrap()["state"],
            "live"
        );
        assert_eq!(join(&[], &root.join("none")).unwrap(), Vec::<Value>::new());
        let _ = std::fs::remove_dir_all(&root);
    }
}
