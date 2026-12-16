use std::ffi::OsStr;
use std::io;
use std::process::Command;

use serde::Deserialize;

#[derive(Debug)]
pub enum LayoutError {
    Io(io::Error),
    ExitStatus(String),
    Parse(serde_json::Error),
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LayoutError::Io(err) => write!(f, "herdr CLI spawn failed: {err}"),
            LayoutError::ExitStatus(detail) => write!(f, "herdr CLI exited non-zero: {detail}"),
            LayoutError::Parse(err) => write!(f, "herdr CLI output parse failed: {err}"),
        }
    }
}

impl std::error::Error for LayoutError {}

impl From<io::Error> for LayoutError {
    fn from(err: io::Error) -> Self {
        LayoutError::Io(err)
    }
}

#[derive(Debug, Clone, Deserialize)]
struct TabRow {
    tab_id: String,
    label: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TabListEnvelope {
    result: TabListResult,
}

#[derive(Debug, Deserialize)]
struct TabListResult {
    tabs: Vec<TabRow>,
}

/// Parses `herdr tab list --workspace <id>`'s real response shape
/// (captured live).
fn parse_tab_list(json: &str) -> Result<Vec<TabRow>, serde_json::Error> {
    let envelope: TabListEnvelope = serde_json::from_str(json)?;
    Ok(envelope.result.tabs)
}

/// Resolve the herdr binary the same way the plugin docs recommend:
/// `HERDR_BIN_PATH`, injected into every plugin runtime command, falling
/// back to a bare `herdr` (PATH lookup) outside a live herdr session.
pub fn herdr_bin() -> String {
    std::env::var("HERDR_BIN_PATH").unwrap_or_else(|_| "herdr".into())
}

fn run_herdr<S: AsRef<OsStr>>(herdr_bin: &str, args: &[S]) -> Result<String, LayoutError> {
    let output = Command::new(herdr_bin).args(args).output()?;
    if !output.status.success() {
        return Err(LayoutError::ExitStatus(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[derive(Debug, Deserialize)]
struct TabGetEnvelope {
    result: TabGetResult,
}

#[derive(Debug, Deserialize)]
struct TabGetResult {
    tab: TabRow,
}

/// Renames the tab identified by `tab_id` to `fg:cockpit` if it isn't
/// already (tsk-1q3 D2) — the dashboard's own responsibility, not an
/// operator convention. Reads the tab's current label via `tab get`
/// first so an already-correctly-labeled tab is never renamed twice.
pub fn ensure_cockpit_label(herdr_bin: &str, tab_id: &str) -> Result<(), LayoutError> {
    let stdout = run_herdr(herdr_bin, &["tab", "get", tab_id])?;
    let envelope: TabGetEnvelope = serde_json::from_str(&stdout).map_err(LayoutError::Parse)?;
    if envelope.result.tab.label.as_deref() == Some("fg:cockpit") {
        return Ok(());
    }
    run_herdr(herdr_bin, &["tab", "rename", tab_id, "fg:cockpit"])?;
    Ok(())
}

/// Finds an existing `fg:cockpit` tab in `workspace_id` other than
/// `own_tab_id` and hands off to it -- focuses it, then closes
/// `own_tab_id` (tsk-3i3 D2/D3). `placement = "tab"`
/// (`herdr-plugin.toml`) means `own_tab_id` is always a brand-new tab
/// herdr just created for this launch, never the operator's pre-existing
/// tab, so closing it here never loses anything the operator was using.
/// When no other `fg:cockpit` tab exists yet, labels `own_tab_id` itself
/// instead (the same rename `ensure_cockpit_label` already does).
/// Returns `true` when this call handed off to an existing tab and closed
/// its own -- the caller must stop there and never render the dashboard.
pub fn ensure_cockpit_tab(herdr_bin: &str, workspace_id: &str, own_tab_id: &str) -> Result<bool, LayoutError> {
    let stdout = run_herdr(herdr_bin, &["tab", "list", "--workspace", workspace_id])?;
    let tabs = parse_tab_list(&stdout).map_err(LayoutError::Parse)?;

    if let Some(existing) = find_other_cockpit_tab(&tabs, own_tab_id) {
        run_herdr(herdr_bin, &["tab", "focus", existing.as_str()])?;
        run_herdr(herdr_bin, &["tab", "close", own_tab_id])?;
        return Ok(true);
    }

    ensure_cockpit_label(herdr_bin, own_tab_id)?;
    Ok(false)
}

/// Pure decision `ensure_cockpit_tab` dispatches on: the `tab_id` of a
/// tab already labeled `fg:cockpit` other than `own_tab_id`, if any. Kept
/// separate from the live herdr calls so it stays unit-testable against a
/// `tab list` fixture.
fn find_other_cockpit_tab(tabs: &[TabRow], own_tab_id: &str) -> Option<String> {
    tabs.iter()
        .find(|tab| tab.tab_id != own_tab_id && tab.label.as_deref() == Some("fg:cockpit"))
        .map(|tab| tab.tab_id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Captured live: `herdr tab list --workspace wS`.
    const TAB_LIST_FIXTURE: &str = r#"{"id":"cli:tab:list","result":{"tabs":[
        {"agent_status":"idle","focused":false,"label":"workers-3","number":8,"pane_count":3,"tab_id":"wS:t8","workspace_id":"wS"},
        {"agent_status":"working","focused":true,"label":"fg:workers-1","number":13,"pane_count":2,"tab_id":"wS:tD","workspace_id":"wS"},
        {"agent_status":"idle","focused":false,"label":"fg:workers-2","number":14,"pane_count":4,"tab_id":"wS:tE","workspace_id":"wS"}
    ],"type":"tab_list"}}"#;

    // Same shape as TAB_LIST_FIXTURE, plus a tab already labeled
    // `fg:cockpit` -- a prior cockpit launch's own tab.
    const TAB_LIST_WITH_COCKPIT_FIXTURE: &str = r#"{"id":"cli:tab:list","result":{"tabs":[
        {"agent_status":"idle","focused":false,"label":"workers-3","number":8,"pane_count":3,"tab_id":"wS:t8","workspace_id":"wS"},
        {"agent_status":"idle","focused":false,"label":"fg:cockpit","number":9,"pane_count":4,"tab_id":"wS:tC","workspace_id":"wS"}
    ],"type":"tab_list"}}"#;

    // Captured live: `herdr tab get <tab_id>`.
    const TAB_GET_FIXTURE: &str = r#"{"id":"cli:tab:get","result":{"tab":{"agent_status":"working","focused":false,"label":"3","number":14,"pane_count":2,"tab_id":"wS:tE","workspace_id":"wS"},"type":"tab_info"}}"#;

    #[test]
    fn cockpit_label_parses_real_tab_get_response() {
        let envelope: TabGetEnvelope =
            serde_json::from_str(TAB_GET_FIXTURE).expect("fixture should parse");
        assert_eq!(envelope.result.tab.label.as_deref(), Some("3"));
        assert_ne!(envelope.result.tab.label.as_deref(), Some("fg:cockpit"));
    }

    #[test]
    fn find_other_cockpit_tab_finds_the_existing_one() {
        let tabs = parse_tab_list(TAB_LIST_WITH_COCKPIT_FIXTURE).expect("fixture should parse");
        // Our own fresh tab (wS:tF) is not in this fixture at all --
        // exactly what a brand-new `placement = "tab"` launch looks like.
        assert_eq!(
            find_other_cockpit_tab(&tabs, "wS:tF"),
            Some("wS:tC".to_string())
        );
    }

    #[test]
    fn find_other_cockpit_tab_excludes_its_own_tab_id() {
        let tabs = parse_tab_list(TAB_LIST_WITH_COCKPIT_FIXTURE).expect("fixture should parse");
        assert_eq!(find_other_cockpit_tab(&tabs, "wS:tC"), None);
    }

    #[test]
    fn find_other_cockpit_tab_returns_none_when_none_exists() {
        let tabs = parse_tab_list(TAB_LIST_FIXTURE).expect("fixture should parse");
        assert_eq!(find_other_cockpit_tab(&tabs, "wS:tF"), None);
    }
}
