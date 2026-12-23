//! Kind declarations (ODC-D6): shared kinds in `core/choice/kinds.yaml`, a domain's own under `choiceKinds:` of
//! `domains/<name>/registry.yaml`, and the shared option builders of the kinds that have one.
use fgos_yaml_doc::{parse, Profile};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const DEFAULT_THRESHOLD: f64 = 0.6;

/// The `intent` options, after the intent rule of `core/skills/fgos-clarifying/SKILL.md`.
const INTENT_OPTIONS: [(&str, &str); 2] = [
    (
        "clear",
        "The goal of the text can be understood as written, even if details are unspecified.",
    ),
    (
        "unclear",
        "The goal itself cannot be determined from the text; a person must be asked what is wanted.",
    ),
];

// The options of the four row kinds. An id is the value fact it writes; `apps/fgos/tests/choose_verb.rs` pins
// the ids to the sets of the work-item value model, which this crate does not depend on.
const MISSION_OPTIONS: [(&str, &str); 3] = [
    (
        "project",
        "Builds a capability that another project uses through fgOS (mission 1).",
    ),
    (
        "workflow",
        "Serves a business workflow that fgOS runs for someone (mission 2).",
    ),
    (
        "self",
        "Only helps the fgOS team develop fgOS itself (mission 3).",
    ),
];

const TIER_OPTIONS: [(&str, &str); 4] = [
    (
        "ship-faster",
        "Lets a project that uses fgOS ship faster: less guessing, friction or waiting.",
    ),
    (
        "release-humans",
        "Frees a person from watching or answering: the system judges and runs itself.",
    ),
    (
        "dod",
        "Makes a result reproducibly verifiable or documents it with evidence.",
    ),
    (
        "polish",
        "Improves something already past its bar without opening new scope.",
    ),
];

/// One option per effort size: three options keep the model's probability concentrated; the nine-option
/// effort-risk pair of the first version never reached the threshold (p-zsfhrpi7y4).
const EFFORT_OPTIONS: [(&str, &str); 3] = [
    ("S", "small, hours."),
    ("M", "medium, a day or two."),
    ("L", "large, several days."),
];

const RISK_OPTIONS: [(&str, &str); 3] = [
    ("low", "low risk, easy to reverse."),
    ("medium", "medium risk, touches shared code."),
    (
        "high",
        "high risk, touches a locked law, state or many readers.",
    ),
];

fn fixed_options(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(id, meaning)| ((*id).to_owned(), (*meaning).to_owned()))
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kind {
    pub name: String,
    pub instructions: String,
    pub threshold: f64,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindsError(pub String);

impl std::fmt::Display for KindsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone)]
pub struct Kinds {
    payload: PathBuf,
    by_name: BTreeMap<String, Kind>,
}

fn read_yaml(path: &Path) -> Result<Value, KindsError> {
    let bytes = std::fs::read(path).map_err(|e| KindsError(format!("{}: {e}", path.display())))?;
    let name = path.display().to_string();
    parse(&bytes, Profile::Tool, &name)
        .and_then(|doc| doc.to_json())
        .map_err(|r| KindsError(format!("{name}: {r:?}")))
}

fn kind_from(name: &str, value: &Value, source: &str) -> Result<Kind, KindsError> {
    let bad = |what: &str| KindsError(format!("{source}: kind {name}: {what}"));
    let map = value.as_object().ok_or_else(|| bad("not a mapping"))?;
    let instructions = map
        .get("instructions")
        .and_then(Value::as_str)
        .ok_or_else(|| bad("instructions missing"))?
        .trim()
        .to_owned();
    let threshold = match map.get("threshold") {
        None => DEFAULT_THRESHOLD,
        Some(v) => v
            .as_f64()
            .filter(|t| (0.0..=1.0).contains(t))
            .ok_or_else(|| bad("threshold must be a number in 0..1"))?,
    };
    let enabled = match map.get("enabled") {
        None => true,
        Some(v) => v
            .as_bool()
            .ok_or_else(|| bad("enabled must be true or false"))?,
    };
    Ok(Kind {
        name: name.to_owned(),
        instructions,
        threshold,
        enabled,
    })
}

impl Kinds {
    /// The shared kinds of `<payload>/core/choice/kinds.yaml` plus every `choiceKinds:` of
    /// `<payload>/domains/<name>/registry.yaml`. A domain kind named like a shared one, or like another
    /// domain's, is refused and named.
    pub fn load(payload: &Path) -> Result<Kinds, KindsError> {
        let mut kinds = Kinds {
            payload: payload.to_owned(),
            by_name: BTreeMap::new(),
        };
        let shared_file = payload.join("core/choice/kinds.yaml");
        let shared = read_yaml(&shared_file)?;
        let shared_source = shared_file.display().to_string();
        for (name, value) in shared
            .get("kinds")
            .and_then(Value::as_object)
            .ok_or_else(|| KindsError(format!("{shared_source}: `kinds` missing")))?
        {
            kinds
                .by_name
                .insert(name.clone(), kind_from(name, value, &shared_source)?);
        }
        let mut domains: Vec<_> = domain_dirs(payload)?;
        domains.sort();
        for domain in domains {
            let registry = payload.join("domains").join(&domain).join("registry.yaml");
            if !registry.is_file() {
                continue;
            }
            let source = registry.display().to_string();
            let doc = read_yaml(&registry)?;
            let Some(declared) = doc.get("choiceKinds") else {
                continue;
            };
            let declared = declared
                .as_object()
                .ok_or_else(|| KindsError(format!("{source}: `choiceKinds` is not a mapping")))?;
            for (name, value) in declared {
                if kinds.by_name.contains_key(name) {
                    return Err(KindsError(format!(
                        "{source}: kind {name} is already declared; a kind name is declared once"
                    )));
                }
                kinds
                    .by_name
                    .insert(name.clone(), kind_from(name, value, &source)?);
            }
        }
        Ok(kinds)
    }

    pub fn get(&self, name: &str) -> Option<&Kind> {
        self.by_name.get(name)
    }

    /// The options of `kind` for a question that passed none: its builder's (ODC-D6: one shared builder function
    /// per kind, read fresh per call), `None` for a kind without a builder.
    pub fn options_for(&self, kind: &Kind) -> Result<Option<BTreeMap<String, String>>, KindsError> {
        match kind.name.as_str() {
            "domain" => domain_options(&self.payload).map(Some),
            "intent" => Ok(Some(fixed_options(&INTENT_OPTIONS))),
            "row-mission" => Ok(Some(fixed_options(&MISSION_OPTIONS))),
            "row-tier" => Ok(Some(fixed_options(&TIER_OPTIONS))),
            "row-effort" => Ok(Some(fixed_options(&EFFORT_OPTIONS))),
            "row-risk" => Ok(Some(fixed_options(&RISK_OPTIONS))),
            _ => Ok(None),
        }
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(String::as_str)
    }
}

fn domain_dirs(payload: &Path) -> Result<Vec<String>, KindsError> {
    let dir = payload.join("domains");
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(KindsError(format!("{}: {e}", dir.display()))),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| KindsError(format!("{}: {e}", dir.display())))?;
        if entry.path().is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                names.push(name.to_owned());
            }
        }
    }
    Ok(names)
}

/// Every `domains/<name>/` directory: the first `# ` heading of its `AGENTS.md` is the meaning, the directory
/// name when it has none.
fn domain_options(payload: &Path) -> Result<BTreeMap<String, String>, KindsError> {
    let mut options = BTreeMap::new();
    for name in domain_dirs(payload)? {
        let agents = payload.join("domains").join(&name).join("AGENTS.md");
        let heading = std::fs::read_to_string(&agents).ok().and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("# ").map(|h| h.trim().to_owned()))
        });
        options.insert(
            name.clone(),
            heading.filter(|h| !h.is_empty()).unwrap_or(name),
        );
    }
    Ok(options)
}
