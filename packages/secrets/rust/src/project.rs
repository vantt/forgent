//! The seam where Config feeds Secrets: a project's `secrets` config section becomes a [`Registry`] and a
//! [`Resolver`], and those become the [`RedactionSet`] a writer masks with.
use crate::{redaction_for, Origin, RedactionSet, Registry, Resolver, SecretSource};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

/// The project's declared secrets whose values the process environment, the project secrets file or the global
/// secrets file hold, read from the config files of the project at `root`. A config that cannot be read, a
/// declaration that cannot be parsed and a secret with no value mask nothing and never fail the caller.
pub fn project_redaction(root: &Path) -> RedactionSet {
    let env: HashMap<String, String> = std::env::vars().collect();
    project_redaction_with(root, &env)
}

/// [`project_redaction`] with the process environment given as a map.
pub fn project_redaction_with(root: &Path, env: &HashMap<String, String>) -> RedactionSet {
    let lookup = |key: &str| env.get(key).cloned();
    let Ok(snapshot) = fgos_config::machine::project_snapshot(root, lookup) else {
        return RedactionSet::new();
    };
    let section = snapshot.value.get("secrets");
    let Some(declarations) = section.and_then(|s| s.get("declarations")) else {
        return RedactionSet::new();
    };
    let (registry, _skipped) = Registry::from_config_map(declarations);
    let sources = FileSources::of(root, section, env);
    let resolver = Resolver::new(
        &registry,
        Origin::DEFAULT_ORDER.to_vec(),
        env,
        sources.project(),
        sources.global(),
    );
    redaction_for(&registry, &resolver)
}

/// The project and global secrets files `secrets.projectFile`, `secrets.globalFile` and `secrets.sources` name.
struct FileSources {
    #[cfg(unix)]
    project: Option<crate::FileSource>,
    #[cfg(unix)]
    global: Option<crate::FileSource>,
}

impl FileSources {
    #[cfg(unix)]
    fn of(root: &Path, section: Option<&serde_json::Value>, env: &HashMap<String, String>) -> Self {
        let text = |key: &str| section.and_then(|s| s.get(key)).and_then(|v| v.as_str());
        let file_enabled = match section
            .and_then(|s| s.get("sources"))
            .and_then(|v| v.as_array())
        {
            Some(list) => list.iter().any(|v| v.as_str() == Some("file")),
            None => true,
        };
        if !file_enabled {
            return Self {
                project: None,
                global: None,
            };
        }
        let project = text("projectFile")
            .and_then(contained_relative)
            .map(|rel| crate::FileSource::new(root.join(rel)));
        let global = text("globalFile").and_then(|path| {
            let home = env.get("HOME").filter(|h| !h.is_empty())?;
            let dir = Path::new(home).join(".fgos");
            let path = Path::new(path);
            Some(crate::FileSource::new(if path.is_absolute() {
                path.to_path_buf()
            } else {
                dir.join(path)
            }))
        });
        Self { project, global }
    }

    #[cfg(not(unix))]
    fn of(_: &Path, _: Option<&serde_json::Value>, _: &HashMap<String, String>) -> Self {
        Self {}
    }

    fn project(&self) -> Option<&dyn SecretSource> {
        #[cfg(unix)]
        return self.project.as_ref().map(|s| s as &dyn SecretSource);
        #[cfg(not(unix))]
        return None;
    }

    fn global(&self) -> Option<&dyn SecretSource> {
        #[cfg(unix)]
        return self.global.as_ref().map(|s| s as &dyn SecretSource);
        #[cfg(not(unix))]
        return None;
    }
}

/// A path that stays beneath the project root: relative, with no `..` and no root.
#[cfg(unix)]
fn contained_relative(path: &str) -> Option<PathBuf> {
    let path = Path::new(path);
    path.components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        .then(|| path.to_path_buf())
}
