//! The seam where Config feeds Secrets: a project's `secrets` config section becomes a [`Registry`] and a
//! [`Resolver`], and those become the [`RedactionSet`] a writer masks with.
#[cfg(unix)]
use crate::machine::global_dir;
use crate::machine::project_snapshot;
use fgos_secrets::{
    redaction_for, Origin, RedactionSet, Registry, ResolveError, Resolver, SecretSource,
    SecretValue,
};
use std::collections::HashMap;
#[cfg(unix)]
use std::path::Component;
use std::path::{Path, PathBuf};

/// The main-checkout root that owns the secrets config and the untracked local secrets file, found from `start`:
/// a Git common directory (`<root>/.git`), a checkout root whose `.git` is that directory, or a linked worktree
/// root whose `.git` file points at `<root>/.git/worktrees/<name>`. `None` when `start` belongs to no such checkout
/// (a bare repository, a plain directory). The one rule append and friction share.
pub fn main_checkout_root(start: &Path) -> Option<PathBuf> {
    let common = if start.file_name() == Some(".git".as_ref()) {
        start.to_path_buf()
    } else {
        let dot = start.join(".git");
        if dot.is_dir() {
            dot
        } else {
            let text = std::fs::read_to_string(&dot).ok()?;
            let gitdir = start.join(text.trim().strip_prefix("gitdir:")?.trim());
            let link = std::fs::read_to_string(gitdir.join("commondir")).ok()?;
            gitdir.join(link.trim())
        }
    };
    let common = common.canonicalize().ok()?;
    if common.file_name() != Some(".git".as_ref()) {
        return None;
    }
    common.parent().map(Path::to_path_buf)
}

/// The project's declared secrets whose values the process environment, the project secrets file or the global
/// secrets file hold, read from the config files of the project at `root`. A config that cannot be read, a
/// declaration that cannot be parsed and a secret with no value mask nothing and never fail the caller.
pub fn project_redaction(root: &Path) -> RedactionSet {
    let env: HashMap<String, String> = std::env::vars().collect();
    project_redaction_with(root, &env)
}

/// [`project_redaction`] with the process environment given as a map.
pub fn project_redaction_with(root: &Path, env: &HashMap<String, String>) -> RedactionSet {
    with_resolver(root, env, |registry, resolver| {
        redaction_for(registry, resolver)
    })
    .unwrap_or_else(RedactionSet::new)
}

/// The value of declared secret `name` for `consumer` alone, found by the resolver's order (environment, project
/// file, global file) from the config files of the project at `root`. A name no config declares, a consumer the
/// declaration does not list and a value found nowhere are each refused by name; no error text holds a value.
/// The one door through which a component outside Secrets reads a secret value.
pub fn resolve_for(root: &Path, name: &str, consumer: &str) -> Result<SecretValue, ResolveError> {
    let env: HashMap<String, String> = std::env::vars().collect();
    resolve_for_with(root, name, consumer, &env)
}

/// [`resolve_for`] with the process environment given as a map.
pub fn resolve_for_with(
    root: &Path,
    name: &str,
    consumer: &str,
    env: &HashMap<String, String>,
) -> Result<SecretValue, ResolveError> {
    with_resolver(root, env, |_, resolver| {
        resolver.resolve(name, consumer).map(|found| found.value)
    })
    .unwrap_or_else(|| {
        Err(ResolveError::NotDeclared {
            name: name.to_owned(),
        })
    })
}

/// Runs `use_it` over the registry and resolver the project's `secrets` config makes; `None` when the config cannot
/// be read or declares nothing. The one place the seam builds them (redaction and resolve share it).
fn with_resolver<T>(
    root: &Path,
    env: &HashMap<String, String>,
    use_it: impl FnOnce(&Registry, &Resolver) -> T,
) -> Option<T> {
    let lookup = |key: &str| env.get(key).cloned();
    let snapshot = project_snapshot(root, lookup).ok()?;
    let section = snapshot.value.get("secrets");
    let declarations = section.and_then(|s| s.get("declarations"))?;
    let (registry, _skipped) = Registry::from_config_map(declarations);
    let sources = FileSources::of(root, section, env);
    let resolver = Resolver::new(
        &registry,
        Origin::DEFAULT_ORDER.to_vec(),
        env,
        sources.project(),
        sources.global(),
    );
    Some(use_it(&registry, &resolver))
}

/// The project and global secrets files `secrets.projectFile`, `secrets.globalFile` and `secrets.sources` name.
/// Secrets reads a file source only where it can judge the owner and the mode (Unix); elsewhere a secret held only in
/// such a file is not masked, and the environment alone feeds the set.
struct FileSources {
    #[cfg(unix)]
    project: Option<fgos_secrets::FileSource>,
    #[cfg(unix)]
    global: Option<fgos_secrets::FileSource>,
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
            .map(|rel| fgos_secrets::FileSource::new(root.join(rel)));
        let global = text("globalFile").and_then(|path| {
            let dir = global_dir(|key| env.get(key).cloned())?;
            let path = Path::new(path);
            Some(fgos_secrets::FileSource::new(if path.is_absolute() {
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

#[cfg(test)]
mod tests {
    use super::{project_redaction_with, resolve_for_with};
    use fgos_secrets::Registry;
    use fgos_secrets::ResolveError;
    use serde_json::json;
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;

    /// The mode a secrets file must have; a platform with no mode bits has nothing to set.
    fn private(file: &std::path::Path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(file, fs::Permissions::from_mode(0o600)).unwrap();
        }
        #[cfg(not(unix))]
        let _ = file;
    }

    struct Machine {
        base: PathBuf,
    }
    impl Machine {
        fn new(tag: &str) -> Self {
            let base = fgos_process::test_support::temp_dir()
                .join(format!("fgos-seam-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&base);
            fs::create_dir_all(base.join("home/.fgos")).unwrap();
            fs::create_dir_all(base.join("project/.fgos")).unwrap();
            Self { base }
        }
        fn root(&self) -> PathBuf {
            self.base.join("project")
        }
        fn env(&self) -> HashMap<String, String> {
            HashMap::from([(
                "HOME".to_owned(),
                self.base.join("home").to_string_lossy().into_owned(),
            )])
        }
        fn declare(&self, names: &[&str]) {
            let mut text = String::from("secrets:\n  declarations:\n");
            for name in names {
                text.push_str(&format!(
                    "    {name}:\n      source: file\n      consumers: [probe]\n"
                ));
            }
            let global = self.base.join("home/.fgos/config.yaml");
            fs::write(&global, text).unwrap();
            private(&global);
        }
        #[cfg(unix)]
        fn project_file(&self, line: &str) {
            let file = self.root().join(".fgos/secrets.local.env");
            fs::write(&file, format!("{line}\n")).unwrap();
            private(&file);
        }
    }
    impl Drop for Machine {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_declared_secret_held_only_in_the_project_file_is_masked_without_being_exported() {
        let m = Machine::new("file");
        m.declare(&["EXAMPLE_KEY", "UNSET_KEY"]);
        m.project_file("EXAMPLE_KEY=fake-file-value-0001");
        let set = project_redaction_with(&m.root(), &m.env());
        assert!(!set
            .mask("used fake-file-value-0001 here")
            .contains("fake-file-value-0001"));
        // A declaration with no value masks nothing beyond itself and fails nothing.
        assert_eq!(set.mask("plain text"), "plain text");
    }

    #[cfg(unix)]
    #[test]
    fn the_environment_value_wins_over_the_project_file_as_the_resolver_orders_them() {
        let m = Machine::new("env");
        m.declare(&["EXAMPLE_KEY"]);
        m.project_file("EXAMPLE_KEY=fake-file-value-0002");
        let mut env = m.env();
        env.insert("EXAMPLE_KEY".into(), "fake-env-value-0003".into());
        let set = project_redaction_with(&m.root(), &env);
        assert!(!set.mask("fake-env-value-0003").contains("fake-env-value"));
        assert!(set.mask("fake-file-value-0002").contains("fake-file-value"));
    }

    #[test]
    fn a_declared_secret_held_in_the_environment_is_masked_from_the_declaring_config() {
        let m = Machine::new("envonly");
        m.declare(&["EXAMPLE_KEY"]);
        let mut env = m.env();
        env.insert("EXAMPLE_KEY".into(), "fake-env-value-0004".into());
        let set = project_redaction_with(&m.root(), &env);
        assert!(!set
            .mask("used fake-env-value-0004 here")
            .contains("fake-env-value"));
        assert_eq!(set.mask("plain text"), "plain text");
    }

    #[cfg(unix)]
    #[test]
    fn a_declared_secret_resolves_for_its_consumer_only_and_no_error_holds_a_value() {
        let m = Machine::new("resolve");
        m.declare(&["EXAMPLE_KEY", "UNSET_KEY"]);
        m.project_file("EXAMPLE_KEY=fake-file-value-0005");
        let env = m.env();
        let got = resolve_for_with(&m.root(), "EXAMPLE_KEY", "probe", &env).unwrap();
        assert_eq!(got.expose(), "fake-file-value-0005");
        let refused = resolve_for_with(&m.root(), "EXAMPLE_KEY", "other", &env).unwrap_err();
        assert!(matches!(refused, ResolveError::ConsumerRefused { .. }));
        let undeclared = resolve_for_with(&m.root(), "NOT_DECLARED", "probe", &env).unwrap_err();
        assert!(matches!(undeclared, ResolveError::NotDeclared { .. }));
        let unresolved = resolve_for_with(&m.root(), "UNSET_KEY", "probe", &env).unwrap_err();
        assert!(matches!(unresolved, ResolveError::Unresolved { .. }));
        for error in [refused, undeclared, unresolved] {
            assert!(!error.to_string().contains("fake-file-value-0005"));
        }
    }

    #[test]
    fn a_project_with_no_declarations_refuses_a_resolve_as_not_declared() {
        let m = Machine::new("resolve-none");
        let error = resolve_for_with(&m.root(), "EXAMPLE_KEY", "probe", &m.env()).unwrap_err();
        assert!(matches!(error, ResolveError::NotDeclared { .. }));
    }

    #[test]
    fn a_project_with_no_readable_config_or_declarations_masks_nothing_and_does_not_fail() {
        let m = Machine::new("none");
        let none = project_redaction_with(&m.root(), &m.env());
        assert_eq!(none.mask("anything"), "anything");
        let no_home = project_redaction_with(&m.root(), &HashMap::new());
        assert_eq!(no_home.mask("anything"), "anything");
    }

    #[test]
    fn a_linked_worktree_resolves_to_the_main_checkout_root_and_a_plain_directory_to_none() {
        let m = Machine::new("root");
        let git = |args: &[&str], dir: &std::path::Path| {
            let ok = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        let main = m.root();
        git(&["init", "-q"], &main);
        git(
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "x",
            ],
            &main,
        );
        let linked = m.base.join("linked");
        git(&["worktree", "add", "-q", linked.to_str().unwrap()], &main);
        let want = main.canonicalize().unwrap();
        assert_eq!(super::main_checkout_root(&main), Some(want.clone()));
        assert_eq!(super::main_checkout_root(&linked), Some(want.clone()));
        assert_eq!(super::main_checkout_root(&main.join(".git")), Some(want));
        assert_eq!(super::main_checkout_root(&m.base.join("home")), None);
    }

    #[test]
    fn a_config_map_turns_into_declarations_and_names_each_entry_it_leaves_out() {
        let (registry, skipped) = Registry::from_config_map(&json!({
            "GOOD_ONE": {"source": "file", "consumers": ["probe"]},
            "bad name": {"source": "file", "consumers": ["probe"]},
            "UNKNOWN_FIELD": {"source": "file", "consumers": [], "value": "no"},
            "NOT_AN_OBJECT": 3,
            "NO_REDACT": {"source": "file", "consumers": [], "redact": false}
        }));
        assert!(registry.get("GOOD_ONE").is_some());
        assert_eq!(registry.iter().count(), 1);
        assert_eq!(skipped.len(), 4);
    }
}
