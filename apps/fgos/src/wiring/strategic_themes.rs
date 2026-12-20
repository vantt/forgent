//! The project's strategic theme list, read for the work-item door. The file is the one `fgos convention path --kind
//! strategic-themes` names; its YAML frontmatter holds `strategicThemes` as `docs/platform/project-direction/spec.md`
//! and `contracts/strategic-themes.v1.json` define. The door never fails a write that names no theme: a missing or
//! malformed file only refuses a theme.

use std::path::Path;

use fgos_convention::{ConventionOperation, ConventionRequest};

/// One theme of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub id: String,
    pub active: bool,
}

/// The themes of the project at `root`, in file order; `None` when the file cannot be resolved, read or parsed.
pub fn read(root: &Path) -> Option<Vec<Theme>> {
    let answer = fgos_convention::provider::dispatch(&ConventionRequest {
        operation: ConventionOperation::Path,
        kind: Some("strategic-themes".to_owned()),
        artifact_type: None,
        slug: Some("x".to_owned()),
        at: None,
        plan: None,
        paths: Vec::new(),
        all: false,
        root: root.to_path_buf(),
    })
    .ok()?;
    let relative = answer.get("path")?.as_str()?;
    let text = std::fs::read_to_string(root.join(relative)).ok()?;
    parse(&text)
}

/// The themes in the frontmatter of `text`.
pub fn parse(text: &str) -> Option<Vec<Theme>> {
    let front = text.strip_prefix("---\n")?.split("\n---").next()?;
    let document = fgos_yaml_doc::parse(
        front.as_bytes(),
        fgos_yaml_doc::Profile::Tool,
        "strategic-themes.md",
    )
    .ok()?;
    let json = document.to_json().ok()?;
    json.get("strategicThemes")?
        .as_array()?
        .iter()
        .map(|t| {
            Some(Theme {
                id: t.get("id")?.as_str()?.to_owned(),
                active: t.get("status")?.as_str()? == "active",
            })
        })
        .collect()
}

/// The ids of every theme on the list.
pub fn ids(themes: &[Theme]) -> Vec<String> {
    themes.iter().map(|t| t.id.clone()).collect()
}

/// The ids of the active themes.
pub fn active_ids(themes: &[Theme]) -> Vec<String> {
    themes
        .iter()
        .filter(|t| t.active)
        .map(|t| t.id.clone())
        .collect()
}
