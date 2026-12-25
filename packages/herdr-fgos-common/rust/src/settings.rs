// The herdr web dashboard's own toggle, read from the effective config (`fgos_config`: project
// file over the machine's global file over the bundled standard).

use serde::de::DeserializeOwned;
use serde::Deserialize;
use std::path::Path;

/// tsk-48w (D14 of docs/history/herdr-web-dashboard-plan-realignment/
/// CONTEXT.md, carrying forward D10 of the original cluster's own
/// `CONTEXT.md`): this toggle deliberately fails **open** --
/// `static_serving` defaults `true`. It answers "does the machine already
/// running the gateway also serve the web bundle it already carries",
/// which the cluster's own product decision wants ON out of the box so
/// the dashboard needs no setup step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WebDashboardSettings {
    pub static_serving: bool,
}

impl Default for WebDashboardSettings {
    fn default() -> Self {
        WebDashboardSettings {
            static_serving: true,
        }
    }
}

/// The `key` section of the effective config of the project at `root` (the main fgOS checkout the
/// caller already resolved, never re-resolved here). A refusal of the config, a section that does
/// not fit `T`, or an unreadable environment all resolve to `T::default()`: the documented outcome
/// of each settings type (static serving on).
fn read<T: DeserializeOwned + Default>(
    root: &Path,
    key: &str,
    lookup: impl Fn(&str) -> Option<String>,
) -> T {
    fgos_config::machine::project_snapshot(root, lookup)
        .ok()
        .and_then(|snapshot| serde_json::from_value(snapshot.value[key].clone()).ok())
        .unwrap_or_default()
}

fn environment(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// The `herdrWebDashboard` toggle; fails open (see `WebDashboardSettings`).
pub fn read_web_dashboard_settings(root: &Path) -> WebDashboardSettings {
    read(root, "herdrWebDashboard", environment)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project at `root` and a home beside it: `files` are `(path under the temp dir, text)`.
    fn lay(
        tag: &str,
        files: &[(&str, &str)],
    ) -> (std::path::PathBuf, impl Fn(&str) -> Option<String>) {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("herdr-settings-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, text) in files {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        std::fs::create_dir_all(dir.join("home")).unwrap();
        let home = dir.join("home").to_string_lossy().into_owned();
        (dir.join("project"), move |name: &str| {
            (name == fgos_config::machine::HOME_VAR).then(|| home.clone())
        })
    }

    fn web(tag: &str, config: Option<&str>) -> WebDashboardSettings {
        let files: Vec<_> = config
            .map(|c| ("project/.fgos/config.yaml", c))
            .into_iter()
            .collect();
        let (root, lookup) = lay(tag, &files);
        read(&root, "herdrWebDashboard", lookup)
    }

    const BROKEN: &str = "herdrWebDashboard: [unclosed\n";

    #[test]
    fn web_dashboard_settings_missing_file_defaults_static_serving_on() {
        assert!(web("w-missing", None).static_serving);
    }

    #[test]
    fn web_dashboard_settings_refused_config_defaults_static_serving_on() {
        assert!(web("w-broken", Some(BROKEN)).static_serving);
    }

    #[test]
    fn web_dashboard_settings_explicit_false_is_honored() {
        let got = web(
            "w-false",
            Some("herdrWebDashboard:\n  staticServing: false\n"),
        );
        assert!(!got.static_serving);
    }
}
