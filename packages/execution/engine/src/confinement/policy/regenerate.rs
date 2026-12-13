//! Confined worker permission for the effective `land.regenerate.run` chain, gated by
//! `runner.confinement.regenerateChain`.
//!
//! Never hardcodes the command: reads both the toggle and `land.regenerate.run` from the effective project
//! configuration at launch time, and grants nothing beyond that single command string.

use std::path::Path;

use serde_json::{json, Value};

/// The effective `land.regenerate.run` command string when `runner.confinement.regenerateChain` is `true`;
/// `None` when the switch is off (the standard default), absent, or no command is configured.
pub fn regenerate_chain_command(fgos_dir: &str) -> Option<String> {
    let root = Path::new(fgos_dir).parent()?;
    let snapshot =
        fgos_config::machine::project_snapshot(root, |key| std::env::var(key).ok()).ok()?;
    if snapshot
        .value
        .pointer("/runner/confinement/regenerateChain")
        != Some(&Value::Bool(true))
    {
        return None;
    }
    snapshot
        .value
        .pointer("/land/regenerate/run")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Appends `Bash(<run_command>)` to `--allowedTools` in `args` when `run_command` is present, leaving all
/// other arguments unchanged and adding nothing else.
pub fn allow_regenerate_chain_in_args(args: &[String], run_command: Option<&str>) -> Vec<String> {
    let Some(run_cmd) = run_command.map(str::trim).filter(|s| !s.is_empty()) else {
        return args.to_vec();
    };
    let Some(idx) = args.iter().position(|a| a == "--allowedTools") else {
        return args.to_vec();
    };
    let Some(existing) = args.get(idx + 1) else {
        return args.to_vec();
    };
    let entry = format!("Bash({run_cmd})");
    let already_present = existing.split(',').any(|item| item == entry)
        || args[idx + 1..]
            .iter()
            .take_while(|a| !a.starts_with('-'))
            .any(|a| a == &entry);
    let mut out = args.to_vec();
    if already_present {
        return out;
    }
    if run_cmd.contains(',') {
        out.insert(idx + 2, entry);
    } else if existing.is_empty() {
        out[idx + 1] = entry;
    } else {
        out[idx + 1] = format!("{existing},{entry}");
    }
    out
}

/// Updates `args` and `argsTemplate` on a resolved command object when `runner.confinement.regenerateChain`
/// is enabled for `fgos_dir`'s project.
pub fn apply_regenerate_chain_to_resolved_command(resolved: &mut Value, fgos_dir: Option<&Path>) {
    let Some(dir) = fgos_dir.and_then(|p| p.to_str()) else {
        return;
    };
    let Some(cmd) = regenerate_chain_command(dir) else {
        return;
    };
    for key in ["args", "argsTemplate"] {
        let Some(items) = resolved.get(key).and_then(Value::as_array) else {
            continue;
        };
        let current: Vec<String> = items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        if current.len() == items.len() {
            let updated = allow_regenerate_chain_in_args(&current, Some(&cmd));
            if updated != current {
                resolved[key] = json!(updated);
            }
        }
    }
}
