//! The files of a space directory, made ready before its index opens: the profile with the space's threshold, the
//! pack files, the recorded corpus root or the mirror, and the digest that starts the index over when the
//! declaration behind it changed.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use pkm_core::search as pkm;
use sha2::{Digest, Sha256};

use crate::error::SearchError;
use crate::inputs::{Corpus, Pack, SpaceInputs};
use crate::layout::SpaceDir;
use crate::mirror;
use crate::options::database_only;
use crate::space::{ProfileKind, Space, SpaceId};

/// How long a running worker gets to release an index that must start over.
const START_OVER_STOP_WAIT: Duration = Duration::from_secs(10);

/// A space directory ready to be opened.
pub(crate) struct Prepared {
    pub(crate) dir: SpaceDir,
    /// The directory the index reads: the caller's tree, or the mirror.
    pub(crate) corpus_root: PathBuf,
}

/// Makes the directory of `space` hold what `inputs` hands in, and starts its index over when the declaration
/// changed. Writes only what differs.
pub(crate) fn prepare(space: &SpaceId, inputs: &SpaceInputs<'_>) -> Result<Prepared, SearchError> {
    let decl = space.space();
    if inputs.corpus.kind() != decl.corpus.kind {
        return Err(SearchError::CorpusMismatch {
            space: space.clone(),
            declared: decl.corpus.kind,
            given: inputs.corpus.kind(),
        });
    }
    let profile = compose_profile(decl, inputs.profile)?;
    for pack in inputs.packs {
        check_pack_name(pack.file_name)?;
    }
    let dir = SpaceDir::of(inputs.project_root, space);
    fs::create_dir_all(dir.path()).map_err(|e| SearchError::io(dir.path(), e))?;
    let corpus_root = match inputs.corpus {
        Corpus::Tree(root) => {
            if !root.is_dir() {
                return Err(SearchError::InvalidInput(format!(
                    "the corpus of search space {space} is not a directory: {}",
                    root.display()
                )));
            }
            let root = std::path::absolute(root).map_err(|e| SearchError::io(root, e))?;
            refuse_ignored_tree(space, &root)?;
            write_if_changed(&dir.corpus_root(), root.to_string_lossy().as_bytes())?;
            root
        }
        Corpus::Mirror(files) => {
            mirror::sync(&dir.tree(), files)?;
            dir.tree()
        }
    };
    let digest = declaration_digest(decl, &profile, inputs.packs);
    let stored = fs::read_to_string(dir.digest()).ok();
    if stored.as_deref() != Some(digest.as_str()) || recorded_for_another_root(&dir, &corpus_root) {
        start_over(space, &dir)?;
    }
    write_if_changed(&dir.profile(), profile.as_bytes())?;
    for pack in inputs.packs {
        write_if_changed(&dir.path().join(pack.file_name), pack.text.as_bytes())?;
    }
    // Last, so a call that died half-way starts over again next time.
    write_if_changed(&dir.digest(), digest.as_bytes())?;
    Ok(Prepared { dir, corpus_root })
}

/// Whether the search index of `dir` was recorded for a corpus root other than `corpus_root`.
///
/// The index keeps the root it was built for in `owner.json` beside its database and refuses every other root on
/// each start without ever reporting itself broken, so a wait on it would only run out (a project directory that
/// moved, an index left by another layout). Such an index starts over instead. An unreadable record is the index's
/// own to replace.
pub(crate) fn recorded_for_another_root(dir: &SpaceDir, corpus_root: &Path) -> bool {
    let Ok(text) = fs::read_to_string(dir.search_dir().join("owner.json")) else {
        return false;
    };
    let recorded = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|owner| owner.get("vault")?.as_str().map(PathBuf::from));
    let actual = fs::canonicalize(corpus_root).unwrap_or_else(|_| corpus_root.to_path_buf());
    // Compared as directories, not as text: the index records its root in its own spelling (normalised Unicode),
    // which can differ from the spelling the file system gives back for the same directory.
    recorded.is_some_and(|recorded| fs::canonicalize(&recorded).map_or(true, |dir| dir != actual))
}

/// A directory name no ignore rule names by itself: it is ignored only when everything under the root is.
const IGNORE_PROBE: &str = "fgos-search-space-ignore-probe/";

/// Refuses a tree corpus that lies wholly inside a path its git repository ignores.
///
/// The search index leaves out every file the enclosing repository ignores (its `.gitignore` files and
/// `info/exclude`), so such a corpus would index nothing and answer with no hits, silently. A corpus that must be
/// read wherever it lies is handed in as a mirror, which is its own ignore boundary.
fn refuse_ignored_tree(space: &SpaceId, root: &Path) -> Result<(), SearchError> {
    use pkm_core::vault::{SearchRules, Selection};
    let selector = Selection::Search(SearchRules::default())
        .compile(root)
        .map_err(|e| SearchError::io(root, e))?;
    if selector.is_ignored(IGNORE_PROBE) {
        return Err(SearchError::InvalidInput(format!(
            "the corpus of search space {space} ({}) lies inside a path its git repository ignores, so the search \
             index would hold none of it [corpus-git-ignored]",
            root.display()
        )));
    }
    Ok(())
}

/// The corpus root of a space that was opened before: the recorded tree, or the mirror. `None` when it never was.
pub(crate) fn recorded_corpus_root(space: &SpaceId, dir: &SpaceDir) -> Option<PathBuf> {
    match space.space().corpus.kind {
        crate::space::CorpusKind::Mirror => dir.tree().is_dir().then(|| dir.tree()),
        crate::space::CorpusKind::Tree => fs::read_to_string(dir.corpus_root())
            .ok()
            .map(|text| PathBuf::from(text.trim_end_matches(['\r', '\n'])))
            .filter(|root| root.is_dir()),
    }
}

/// The owner's profile with the space's threshold appended. The declaration file is the one source of the number,
/// so a profile that declares the section itself is refused.
pub(crate) fn compose_profile(space: &Space, text: &str) -> Result<String, SearchError> {
    let Some(threshold) = &space.threshold else {
        return Ok(text.to_owned());
    };
    if text.lines().any(|line| line.starts_with("audit:")) {
        return Err(SearchError::InvalidInput(format!(
            "the profile of search space {} declares `audit:` itself; its threshold ({}) comes from the space \
             declaration, which writes that section [profile-declares-threshold]",
            space.id, threshold.value
        )));
    }
    let mut out = text.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!(
        "# Written by fgOS from the declaration of search space {}; the declaration is the source of this number.\n\
         audit:\n  implicit: {{min: {}}}\n",
        space.id, threshold.value
    ));
    Ok(out)
}

fn check_pack_name(name: &str) -> Result<(), SearchError> {
    let plain = !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\'])
        && Path::new(name).file_name().is_some_and(|n| n == name)
        && !SpaceDir::is_reserved(name);
    if plain {
        Ok(())
    } else {
        Err(SearchError::InvalidInput(format!(
            "pack file name \"{name}\" is not a plain file name a space directory can hold [pack-name]"
        )))
    }
}

/// The digest of what decides the shape of the index and that the index cannot reconcile by itself: every pack
/// (how a file is cut into units), and the profile when the space declares it fixed.
pub(crate) fn declaration_digest(space: &Space, profile: &str, packs: &[Pack<'_>]) -> String {
    let mut sorted: Vec<&Pack<'_>> = packs.iter().collect();
    sorted.sort_by_key(|pack| pack.file_name);
    let mut hash = Sha256::new();
    let mut part = |label: &str, bytes: &[u8]| {
        hash.update(label.as_bytes());
        hash.update([0]);
        hash.update((bytes.len() as u64).to_be_bytes());
        hash.update(bytes);
    };
    if space.corpus.profile == ProfileKind::Fixed {
        part("profile", profile.as_bytes());
    }
    for pack in sorted {
        part(pack.file_name, pack.text.as_bytes());
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("{digest}\n")
}

/// Removes the index of the space (its own database files, at their fixed names) so the next open builds it again.
/// A running worker is asked to stop first. The profile, packs, mirror and log are kept.
fn start_over(space: &SpaceId, dir: &SpaceDir) -> Result<(), SearchError> {
    if dir.search_db().exists() {
        let stopped = pkm::stop_worker(dir.path(), &database_only(dir), START_OVER_STOP_WAIT)
            .map_err(SearchError::Failed)?;
        if matches!(
            stopped,
            pkm::StopResult::TimedOut | pkm::StopResult::NotWritable
        ) {
            return Err(SearchError::Busy(space.clone()));
        }
    }
    for file in dir.graph_files() {
        remove_file_if_present(&file)?;
    }
    let search = dir.search_dir();
    match fs::symlink_metadata(&search) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SearchError::io(&search, e)),
        // A link in place of the directory is removed as a name; nothing behind it is touched.
        Ok(meta) if !meta.is_dir() => remove_file_if_present(&search),
        Ok(_) => fs::remove_dir_all(&search).map_err(|e| SearchError::io(&search, e)),
    }
}

fn remove_file_if_present(path: &Path) -> Result<(), SearchError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SearchError::io(path, e)),
    }
}

/// Writes `bytes` to `path` unless it already holds them, through a temporary name beside it, so a reader never
/// sees a half-written file and an unchanged file keeps its modification time. Returns whether it wrote.
pub(crate) fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<bool, SearchError> {
    if fs::read(path).ok().as_deref() == Some(bytes) {
        return Ok(false);
    }
    let mut temp = path.as_os_str().to_owned();
    temp.push(format!(".{}.tmp", std::process::id()));
    let temp = PathBuf::from(temp);
    let written = fs::write(&temp, bytes).and_then(|()| fs::rename(&temp, path));
    if let Err(e) = written {
        let _ = fs::remove_file(&temp);
        return Err(SearchError::io(path, e));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::{DOC_LOCATE, ROWS, RULES};

    fn space(id: &str) -> &'static Space {
        SpaceId::parse(id).unwrap().space()
    }

    #[test]
    fn the_threshold_of_the_declaration_is_appended_to_the_profile_and_a_profile_declaring_it_is_refused(
    ) {
        let composed = compose_profile(space(RULES), "profile: x\nformat: 1").unwrap();
        assert!(
            composed.starts_with("profile: x\nformat: 1\n#"),
            "{composed}"
        );
        assert!(
            composed.ends_with("audit:\n  implicit: {min: 0.93}\n"),
            "{composed}"
        );
        let own = compose_profile(space(RULES), "profile: x\naudit:\n  implicit: {min: 0.5}\n");
        assert!(
            matches!(&own, Err(SearchError::InvalidInput(why)) if why.contains("[profile-declares-threshold]")),
            "{own:?}"
        );
        // A space without a threshold hands the owner's text through untouched.
        let text = "profile: docs\naudit:\n  implicit: {min: 0.5}\n";
        assert_eq!(compose_profile(space(DOC_LOCATE), text).unwrap(), text);
    }

    #[test]
    fn the_digest_covers_every_pack_and_the_profile_only_where_the_space_declares_it_fixed() {
        let pack = |text: &'static str| Pack {
            file_name: "a.yaml",
            text,
        };
        let fixed = space(ROWS);
        let base = declaration_digest(fixed, "p", &[pack("one")]);
        assert_eq!(base, declaration_digest(fixed, "p", &[pack("one")]));
        assert_ne!(base, declaration_digest(fixed, "p", &[pack("two")]));
        assert_ne!(base, declaration_digest(fixed, "q", &[pack("one")]));
        let rendered = space(DOC_LOCATE);
        assert_eq!(
            declaration_digest(rendered, "p", &[]),
            declaration_digest(rendered, "q", &[]),
            "a rendered profile changes with the corpus; the index reconciles that itself"
        );
        assert_ne!(
            declaration_digest(rendered, "p", &[]),
            declaration_digest(rendered, "p", &[pack("one")])
        );
        // Two packs cannot be confused with one whose text holds the other's name.
        let two = [
            Pack {
                file_name: "a.yaml",
                text: "x",
            },
            Pack {
                file_name: "b.yaml",
                text: "y",
            },
        ];
        let swapped = [two[1], two[0]];
        assert_eq!(
            declaration_digest(fixed, "p", &two),
            declaration_digest(fixed, "p", &swapped)
        );
    }

    #[test]
    fn a_pack_file_name_with_a_directory_a_leading_dot_or_a_name_of_the_space_directory_is_refused()
    {
        assert!(check_pack_name("ace.yaml").is_ok());
        for bad in [
            "",
            "../x.yaml",
            "a/b.yaml",
            ".hidden",
            "profile.yaml",
            "graph.db",
            "graph.db-wal",
            "tree",
            "search",
        ] {
            assert!(check_pack_name(bad).is_err(), "{bad}");
        }
    }
}
