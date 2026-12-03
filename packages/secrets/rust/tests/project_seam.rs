#![cfg(all(unix, feature = "project-config"))]
// The seam where Config feeds Secrets: a project's `secrets.declarations` become the redaction set a writer masks with.
use fgos_secrets::{project_redaction_with, Registry};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

struct Machine {
    base: PathBuf,
}
impl Machine {
    fn new(tag: &str) -> Self {
        let base = std::env::temp_dir().join(format!("fgos-seam-{tag}-{}", std::process::id()));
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
        fs::set_permissions(&global, fs::Permissions::from_mode(0o600)).unwrap();
    }
    fn project_file(&self, line: &str) {
        let file = self.root().join(".fgos/secrets.local.env");
        fs::write(&file, format!("{line}\n")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    }
}
impl Drop for Machine {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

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
fn a_project_with_no_readable_config_or_declarations_masks_nothing_and_does_not_fail() {
    let m = Machine::new("none");
    let none = project_redaction_with(&m.root(), &m.env());
    assert_eq!(none.mask("anything"), "anything");
    let no_home = project_redaction_with(&m.root(), &HashMap::new());
    assert_eq!(no_home.mask("anything"), "anything");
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
