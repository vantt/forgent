//! The mirror corpus: a tree under the space directory that holds exactly the files a caller hands in. This module
//! is the only code that deletes there, and it deletes nowhere else: every path it touches is the tree joined with
//! plain path components, and it never follows a link.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::SearchError;
use crate::inputs::MirrorFile;
use crate::prepare::write_if_changed;

/// An empty directory at the root of the mirror that makes the mirror its own ignore boundary.
///
/// The search index leaves out every file the enclosing git repository ignores, and it finds that repository by
/// walking up to the first directory that holds this name. The mirror lives under `.fgos/runtime/`, which every
/// fgOS project ignores, so without the boundary a mirror inside a real project would index nothing, silently. The
/// index stops its walk here and reads no ignore rule above the mirror. Git itself does not take an empty directory
/// of this name for a repository.
const GIT_BOUNDARY: &str = ".git";

/// Makes `tree` hold exactly `files`: a file whose bytes differ is rewritten (so the index refreshes only what
/// moved), a file that is no longer listed is deleted. Every path is checked before anything is written.
pub(crate) fn sync(tree: &Path, files: &[MirrorFile<'_>]) -> Result<(), SearchError> {
    let mut keep: BTreeSet<PathBuf> = BTreeSet::new();
    for file in files {
        keep.insert(relative(file.path)?);
    }
    match fs::symlink_metadata(tree) {
        Ok(meta) if !meta.is_dir() => {
            return Err(SearchError::Io {
                path: tree.display().to_string(),
                error: "the mirror tree is not a directory of its own".to_owned(),
            });
        }
        Ok(_) => {}
        Err(_) => fs::create_dir_all(tree).map_err(|e| SearchError::io(tree, e))?,
    }
    let boundary = tree.join(GIT_BOUNDARY);
    if !boundary.is_dir() {
        fs::create_dir(&boundary).map_err(|e| SearchError::io(&boundary, e))?;
    }
    for file in files {
        let full = tree.join(relative(file.path)?);
        if let Some(parent) = full.parent() {
            make_dirs_inside(tree, parent)?;
        }
        write_if_changed(&full, file.bytes)?;
    }
    prune(tree, Path::new(""), &keep)
}

/// `path` as plain components under the tree; a path that could leave it is refused.
fn relative(path: &str) -> Result<PathBuf, SearchError> {
    let rel = Path::new(path);
    let plain = !path.is_empty()
        && !path.contains('\\')
        && rel
            .components()
            .all(|part| matches!(part, Component::Normal(name) if name != GIT_BOUNDARY));
    if plain {
        Ok(rel.components().collect())
    } else {
        Err(SearchError::InvalidInput(format!(
            "mirror path \"{path}\" is not a plain relative path [mirror-path]"
        )))
    }
}

/// Creates the directories from `tree` down to `dir`, refusing one that exists as a link: a link would lead a
/// write or a delete out of the tree.
fn make_dirs_inside(tree: &Path, dir: &Path) -> Result<(), SearchError> {
    let rest = dir
        .strip_prefix(tree)
        .map_err(|e| SearchError::io(dir, e))?;
    let mut at = tree.to_path_buf();
    for part in rest.components() {
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => {
                // A file or a link where a directory must be: it is not listed (a listed path is a file), so it goes.
                fs::remove_file(&at).map_err(|e| SearchError::io(&at, e))?;
                fs::create_dir(&at).map_err(|e| SearchError::io(&at, e))?;
            }
            Err(_) => fs::create_dir(&at).map_err(|e| SearchError::io(&at, e))?,
        }
    }
    Ok(())
}

/// Deletes every file and link under `tree/rel` that `keep` does not list. A link is removed as a name and never
/// entered; directories stay.
fn prune(tree: &Path, rel: &Path, keep: &BTreeSet<PathBuf>) -> Result<(), SearchError> {
    let dir = tree.join(rel);
    let entries = fs::read_dir(&dir).map_err(|e| SearchError::io(&dir, e))?;
    for entry in entries.flatten() {
        let child = rel.join(entry.file_name());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if child != Path::new(GIT_BOUNDARY) {
                prune(tree, &child, keep)?;
            }
        } else if !keep.contains(&child) {
            let path = entry.path();
            fs::remove_file(&path).map_err(|e| SearchError::io(&path, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mirror_path_that_is_absolute_empty_or_holds_a_dot_segment_is_refused() {
        assert_eq!(
            relative("plans/backlog/p-1.md").unwrap(),
            Path::new("plans/backlog/p-1.md")
        );
        for bad in [
            "",
            "/etc/passwd",
            "../x.md",
            "a/../../x.md",
            "./a.md",
            "a\\b.md",
            ".git/a.md",
            "a/.git/b.md",
        ] {
            assert!(
                matches!(relative(bad), Err(SearchError::InvalidInput(why)) if why.contains("[mirror-path]")),
                "{bad}"
            );
        }
    }
}
