//! The smallness rules of a `lane: fast` plan, the one copy: at most `maxPhases` phases and `maxFiles` code paths,
//! every code path a concrete file off the guarded paths, no `plans/` path outside the plan's own directory, no
//! `declare:` row in the Authority map and no Beyond-the-rule table. Code paths are the footprint entries outside the
//! plan's own `plans/<dir>/` and outside the generated files (`verify.regenerate.files`); a formatter glob there
//! (`<dir>/**/*.rs`) rewrites hand-written sources, so it exempts none. Pure over the plan text and what the caller
//! read (the generated files, what the project holds at a path): it makes no host call, because the backlog
//! checkpoint asks it while holding the work-item write lock.

use super::read::{
    authority_map_lines, cells, model_row_tokens, phase_table, table_and_prose, unattended_run,
    vocabulary, PhaseTable,
};
use std::path::Path;

/// What the project root holds at a repo-relative code path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    File,
    Dir,
    Missing,
}

/// What `project` holds at the repo-relative `entry`; an entry that could leave the project is `Missing`.
pub fn path_kind(project: &Path, entry: &str) -> PathKind {
    if entry.is_empty()
        || entry.starts_with('/')
        || entry.contains(['\\', '\0'])
        || entry.split('/').any(|seg| seg == "..")
    {
        return PathKind::Missing;
    }
    match std::fs::metadata(project.join(entry)) {
        Ok(meta) if meta.is_dir() => PathKind::Dir,
        Ok(_) => PathKind::File,
        Err(_) => PathKind::Missing,
    }
}

/// Every smallness rule a `lane: fast` plan breaks, one message each, worded for `fast-lane-not-small: <message>`.
/// `own` is the plan's directory name, `footprint` its frontmatter footprint (`None` when it is not a list of
/// strings), `body` the text after the frontmatter.
pub fn broken_rules(
    own: &str,
    footprint: Option<&[String]>,
    body: &str,
    generated: &[String],
    path_kind: &dyn Fn(&str) -> PathKind,
) -> Vec<String> {
    let rules = &vocabulary().fast_lane;
    let mut broken = Vec::new();
    if let PhaseTable::One { rows, .. } = phase_table(body) {
        if rows.len() > rules.max_phases {
            broken.push(format!(
                "{} phases (maxPhases is {})",
                rows.len(),
                rules.max_phases
            ));
        }
    }
    if let Some(footprint) = footprint {
        broken.extend(footprint_rules(own, footprint, generated, path_kind));
    }
    for row in map_rows(body) {
        for token in model_row_tokens(row.get(1).map_or("", String::as_str)) {
            if token
                .get(..8)
                .is_some_and(|head| head.eq_ignore_ascii_case("declare:"))
            {
                broken.push(format!(
                    "the Authority map declares a new component, door or contract ({token})"
                ));
            }
        }
    }
    if let Some(beyond) = unattended_run(body).and_then(|section| section.beyond_the_rule) {
        let (rows, _) = table_and_prose(&beyond);
        if !rows.is_empty() {
            broken.push(format!(
                "Beyond the rule is a table of {} row(s), not None.",
                rows.len()
            ));
        }
    }
    broken
}

/// The table rows of the Authority map, header and separator dropped.
fn map_rows(body: &str) -> Vec<Vec<String>> {
    authority_map_lines(body)
        .unwrap_or_default()
        .iter()
        .filter(|l| l.trim_start().starts_with('|'))
        .map(|l| cells(l))
        .skip(2)
        .collect()
}

fn footprint_rules(
    own: &str,
    footprint: &[String],
    generated: &[String],
    path_kind: &dyn Fn(&str) -> PathKind,
) -> Vec<String> {
    let rules = &vocabulary().fast_lane;
    let own = format!("plans/{own}");
    let generated: Vec<String> = generated
        .iter()
        .filter(|g| !g.ends_with("/**/*.rs"))
        .cloned()
        .collect();
    let matches = |path: &str, scope: &[String]| {
        fgos_write_scope::matches(path.as_bytes(), scope).unwrap_or(false)
    };
    let mut broken = Vec::new();
    let mut code = 0;
    for raw in footprint {
        let entry = match fgos_write_scope::canonicalize(raw) {
            Ok(entry) => entry,
            Err(why) => {
                broken.push(format!("{raw} is not a valid footprint entry: {why}"));
                continue;
            }
        };
        if entry == own || entry.starts_with(&format!("{own}/")) {
            continue;
        }
        if entry == "plans" || entry.starts_with("plans/") {
            broken.push(format!("{raw} is a plans/ path outside {own}/"));
            continue;
        }
        let glob = entry.contains('*');
        if generated.iter().any(|g| g == &entry) || (!glob && matches(&entry, &generated)) {
            continue;
        }
        code += 1;
        if let Some(why) = not_a_concrete_file(raw, &entry, glob, path_kind) {
            broken.push(why);
        }
    }
    if code > rules.max_files {
        broken.push(format!(
            "{code} code paths (maxFiles is {})",
            rules.max_files
        ));
    }
    broken
}

/// Why one code path breaks a rule: a glob, a guarded path, a directory or a missing path with no extension.
fn not_a_concrete_file(
    raw: &str,
    entry: &str,
    glob: bool,
    path_kind: &dyn Fn(&str) -> PathKind,
) -> Option<String> {
    if glob {
        return Some(format!("{raw} is a glob code path"));
    }
    let guarded = &vocabulary().fast_lane.guarded;
    if fgos_write_scope::matches_including_store(entry.as_bytes(), guarded).unwrap_or(false) {
        return Some(format!("{raw} matches a guarded path"));
    }
    let directory = || format!("{raw} is a directory (code paths must name concrete files)");
    if raw.trim().ends_with('/') {
        return Some(directory());
    }
    match path_kind(entry) {
        PathKind::Dir => Some(directory()),
        PathKind::File => None,
        PathKind::Missing => {
            let last = entry.rsplit('/').next().unwrap_or(entry);
            (last == "." || last == ".." || !last.contains('.')).then(|| {
                format!(
                    "{raw} has no extension and does not exist (code paths must name concrete files)"
                )
            })
        }
    }
}
