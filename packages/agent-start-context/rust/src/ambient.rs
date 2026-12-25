//! Switching off what an agent CLI loads by itself (docs/platform/agent-start-context/spec.md section 3.4). How each
//! CLI is told is declared data: the `switchOff` block of its row in `instruction-readers.v1`, which the host passes
//! in. This module turns that block into the exclusion of one start and lays it over the launch arguments; it names no
//! CLI and no setting, and does no I/O.

use serde_json::{Map, Value};

/// The token of a declared string that stands for each folder above the project root.
const ANCESTOR: &str = "{ancestor}";

/// What one start switches off.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaunchExclusion {
    /// The flag whose value is the CLI's inline JSON settings; set when `settings` is not empty.
    pub settings_flag: Option<String>,
    /// Settings laid over the invocation's own.
    pub settings: Map<String, Value>,
    /// Global arguments put before the invocation's own.
    pub args: Vec<String>,
}

impl LaunchExclusion {
    pub fn is_empty(&self) -> bool {
        self.settings.is_empty() && self.args.is_empty()
    }
}

/// The exclusion of a start of `agent_cli` by the rows of `readers` (`instruction-readers.v1`). `ancestors` are the
/// folders above the project root, nearest first. A CLI with no row, or no `switchOff`, excludes nothing.
pub fn exclusion(readers: &Value, agent_cli: &str, ancestors: &[String]) -> LaunchExclusion {
    let block = &readers["cli"][agent_cli]["switchOff"];
    let mut out = LaunchExclusion::default();
    for source in block["sources"].as_array().into_iter().flatten() {
        for (key, value) in source["settings"].as_object().into_iter().flatten() {
            lay(&mut out.settings, key, expand(value, ancestors));
        }
        out.args.extend(
            source["args"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a.as_str().map(str::to_owned)),
        );
    }
    if !out.settings.is_empty() {
        out.settings_flag = block["settingsFlag"].as_str().map(str::to_owned);
    }
    out
}

/// A list holding `{ancestor}` entries, one per folder above the project root; any other value unchanged.
fn expand(value: &Value, ancestors: &[String]) -> Value {
    let Some(list) = value.as_array() else {
        return value.clone();
    };
    let mut out = Vec::new();
    for item in list {
        match item.as_str() {
            Some(text) if text.contains(ANCESTOR) => out.extend(
                ancestors
                    .iter()
                    .map(|dir| Value::String(text.replace(ANCESTOR, dir.trim_end_matches('/')))),
            ),
            _ => out.push(item.clone()),
        }
    }
    Value::Array(out)
}

/// One setting laid over the others: lists join, any other value replaces.
fn lay(into: &mut Map<String, Value>, key: &str, value: Value) {
    match (into.get_mut(key), value) {
        (Some(Value::Array(have)), Value::Array(more)) => {
            for item in more {
                if !have.contains(&item) {
                    have.push(item);
                }
            }
        }
        (_, value) => {
            into.insert(key.to_owned(), value);
        }
    }
}

/// `args` with the exclusion laid over them. Refused when the invocation passes settings this cannot be merged into
/// (a file path, say): a second flag would not be known to win, so the sources would stay on unnoticed.
pub fn apply(exclusion: &LaunchExclusion, args: &[Value]) -> Result<Vec<Value>, String> {
    let mut out: Vec<Value> = exclusion
        .args
        .iter()
        .map(|a| Value::String(a.clone()))
        .collect();
    let already = args
        .windows(out.len().max(1))
        .any(|window| window == out.as_slice());
    if already {
        out.clear();
    }
    out.extend(args.iter().cloned());
    if !exclusion.settings.is_empty() {
        let flag = exclusion
            .settings_flag
            .as_deref()
            .ok_or("the declared settings name no settingsFlag")?;
        merge_settings(&mut out, flag, &exclusion.settings)?;
    }
    Ok(out)
}

/// Lays `settings` into the JSON of `flag` (`<flag> <json>` or `<flag>=<json>`), adding the flag when absent.
pub fn merge_settings(
    args: &mut Vec<Value>,
    flag: &str,
    settings: &Map<String, Value>,
) -> Result<(), String> {
    let joined = format!("{flag}=");
    let merged = |current: Option<Value>| -> Result<String, String> {
        let mut map = match current {
            Some(Value::Object(map)) => map,
            Some(Value::String(raw)) => serde_json::from_str::<Map<String, Value>>(&raw)
                .map_err(|_| format!("the value of {flag} is not inline JSON"))?,
            _ => return Err(format!("the value of {flag} is not inline JSON")),
        };
        for (key, value) in settings {
            lay(&mut map, key, value.clone());
        }
        Ok(Value::Object(map).to_string())
    };
    let at = args.iter().position(|a| {
        a.as_str()
            .is_some_and(|s| s == flag || s.starts_with(&joined))
    });
    match at {
        Some(i) => match args[i].as_str().and_then(|s| s.strip_prefix(&joined)) {
            Some(raw) => {
                let raw = Value::String(raw.to_owned());
                args[i] = Value::String(format!("{joined}{}", merged(Some(raw))?));
            }
            None => {
                let value = merged(args.get(i + 1).cloned())?;
                args[i + 1] = Value::String(value);
            }
        },
        None => {
            args.push(Value::String(flag.to_owned()));
            args.push(Value::String(merged(Some(Value::Object(Map::new())))?));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rows() -> Value {
        json!({ "cli": {
            "a": { "switchOff": { "settingsFlag": "--settings", "sources": [
                { "settings": { "off": true } },
                { "settings": { "skip": ["{ancestor}/X.md"] } },
            ] } },
            "b": { "switchOff": { "sources": [ { "args": ["--disable", "apps"] } ] } },
        } })
    }

    fn dirs() -> Vec<String> {
        vec!["/p/q".into(), "/".into()]
    }

    /// A start switches off exactly what its CLI's row declares, once per folder above the project, and keeps the
    /// invocation's own settings.
    #[test]
    fn a_start_lays_the_declared_switches_over_the_invocation() {
        let a = exclusion(&rows(), "a", &dirs());
        let args = [json!("--settings"), json!("{\"skip\":[\"/own\"],\"k\":1}")];
        let out = apply(&a, &args).unwrap();
        let settings: Value = serde_json::from_str(out[1].as_str().unwrap()).unwrap();
        assert_eq!(
            settings,
            json!({ "off": true, "skip": ["/own", "/p/q/X.md", "/X.md"], "k": 1 })
        );
        let added = apply(&a, &[json!("-p")]).unwrap();
        assert_eq!(added[1], json!("--settings"));

        let b = exclusion(&rows(), "b", &dirs());
        let once = apply(&b, &[json!("exec")]).unwrap();
        assert_eq!(once, [json!("--disable"), json!("apps"), json!("exec")]);
        assert_eq!(apply(&b, &once).unwrap(), once);

        assert!(exclusion(&rows(), "none", &dirs()).is_empty());
        assert!(apply(&a, &[json!("--settings"), json!("file.json")]).is_err());
    }
}
