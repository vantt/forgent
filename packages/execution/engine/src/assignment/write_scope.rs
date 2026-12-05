//! The one reader of a declared write scope is `fgos-write-scope`; this is the assignment's door onto it, in the
//! names the dispatch code used. Nothing here interprets a scope.

pub use fgos_write_scope::ScopeError as WriteScopeError;

/// The run-state store is never inside any declared scope, even a bare `**` (the check lives in `matches`).
pub fn canonicalize_write_entry(raw: &str) -> Result<String, WriteScopeError> {
    fgos_write_scope::canonicalize(raw)
}

/// Canonicalizes every entry, drops duplicates, keeps first-seen order.
pub fn canonicalize_writes(list: &[String]) -> Result<Vec<String>, WriteScopeError> {
    fgos_write_scope::canonicalize_all(list)
}

/// Whether a repo-relative path lies in a scope. A path of the run-state store (`.fgos`) is inside only when the scope
/// lists it literally; a wildcard never reaches it.
pub fn matches_write_scope(rel_path: &str, scope: &[String]) -> Result<bool, WriteScopeError> {
    if rel_path == ".fgos" || rel_path.starts_with(".fgos/") {
        fgos_write_scope::matches_including_store(rel_path.as_bytes(), scope)
    } else {
        fgos_write_scope::matches(rel_path.as_bytes(), scope)
    }
}

/// Splits paths into those inside and those outside a scope, each in input order.
pub fn partition_paths(
    paths: &[String],
    scope: &[String],
) -> Result<(Vec<String>, Vec<String>), WriteScopeError> {
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for path in paths {
        if matches_write_scope(path, scope)? {
            inside.push(path.clone());
        } else {
            outside.push(path.clone());
        }
    }
    Ok((inside, outside))
}

/// Whether two declared scopes can touch one path. Conservative on purpose: a glob entry is read by its literal
/// leading segments.
pub fn write_scopes_overlap(a: &[String], b: &[String]) -> Result<bool, WriteScopeError> {
    fgos_write_scope::scopes_overlap(a, b)
}

/// Widens a scope with the render targets of the generated sources it touches.
pub fn expand_generated(
    writes: &[String],
    generated: &[(String, Vec<String>)],
) -> Result<Vec<String>, WriteScopeError> {
    fgos_write_scope::expand(writes, generated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_literally_declared_store_file_is_inside_and_other_store_paths_stay_outside() {
        let scope = vec!["src/**".to_owned(), ".fgos/config.yaml".to_owned()];
        let paths = vec![
            "src/a.rs".to_owned(),
            ".fgos/config.yaml".to_owned(),
            ".fgos/other.yaml".to_owned(),
        ];
        let (inside, outside) = partition_paths(&paths, &scope).unwrap();
        assert_eq!(inside, ["src/a.rs", ".fgos/config.yaml"]);
        assert_eq!(outside, [".fgos/other.yaml"]);
        let wild = vec![".fgos/**".to_owned()];
        assert!(!matches_write_scope(".fgos/other.yaml", &wild).unwrap());
    }
}
