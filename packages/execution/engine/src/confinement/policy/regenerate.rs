//! Confined worker permission for the effective `verify.regenerate.run` chain, gated by
//! `runner.confinement.regenerateChain`.
//!
//! Never hardcodes the command: reads both the toggle and `verify.regenerate.run` from the effective project
//! configuration at launch time, and grants nothing beyond that single command string.

use std::path::Path;

use serde_json::{json, Value};

/// The effective `verify.regenerate.run` command string when `runner.confinement.regenerateChain` is `true`;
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
        .pointer("/verify/regenerate/run")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Splits a shell `&&` chain into trimmed non-empty command segments, ignoring `&&` inside single or double
/// quotes. Claude Code checks each `&&` segment of a compound command against `--allowedTools` separately, so each
/// segment needs its own `Bash(<segment>)` entry.
fn split_and_segments(command: &str) -> Vec<&str> {
    let bytes = command.as_bytes();
    let mut segments = Vec::new();
    let mut start = 0;
    let mut i = 0;
    let mut in_single = false;
    let mut in_double = false;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && !in_single && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if b == b'\'' && !in_double {
            in_single = !in_single;
            i += 1;
            continue;
        }
        if b == b'"' && !in_single {
            in_double = !in_double;
            i += 1;
            continue;
        }
        if !in_single && !in_double && i + 1 < bytes.len() && b == b'&' && bytes[i + 1] == b'&' {
            let segment = command[start..i].trim();
            if !segment.is_empty() {
                segments.push(segment);
            }
            i += 2;
            start = i;
            continue;
        }
        i += 1;
    }
    let tail = command[start..].trim();
    if !tail.is_empty() {
        segments.push(tail);
    }
    segments
}

/// Appends one `Bash(<segment>)` per `&&` segment of `run_command` to `--allowedTools` in `args` when
/// `run_command` is present, leaving all other arguments unchanged and adding nothing else.
pub fn allow_regenerate_chain_in_args(args: &[String], run_command: Option<&str>) -> Vec<String> {
    let Some(run_cmd) = run_command.map(str::trim).filter(|s| !s.is_empty()) else {
        return args.to_vec();
    };
    let Some(idx) = args.iter().position(|a| a == "--allowedTools") else {
        return args.to_vec();
    };
    if args.get(idx + 1).is_none() {
        return args.to_vec();
    }
    let mut out = args.to_vec();
    let mut extra_inserted = 0;
    for segment in split_and_segments(run_cmd) {
        let entry = format!("Bash({segment})");
        let existing = &out[idx + 1];
        let already_present = existing.split(',').any(|item| item == entry)
            || out[idx + 1..]
                .iter()
                .take_while(|a| !a.starts_with('-'))
                .any(|a| a == &entry);
        if already_present {
            continue;
        }
        if segment.contains(',') {
            out.insert(idx + 2 + extra_inserted, entry);
            extra_inserted += 1;
        } else if existing.is_empty() {
            out[idx + 1] = entry;
        } else {
            out[idx + 1] = format!("{existing},{entry}");
        }
    }
    out
}

/// Updates `args` and `argsTemplate` on a resolved command object for a write seat when
/// `runner.confinement.regenerateChain` is enabled for `fgos_dir`'s project. Read-only seats are left unchanged.
pub fn apply_regenerate_chain_to_resolved_command(
    resolved: &mut Value,
    fgos_dir: Option<&Path>,
    write_seat: bool,
) {
    if !write_seat {
        return;
    }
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
