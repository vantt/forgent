use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const PACKAGED_RULES: &str = include_str!("../../contracts/convention.rules.v1.json");

#[derive(Debug, Clone, Deserialize)]
pub struct RuleSet {
    pub contract: String,
    #[serde(rename = "errorCodes")]
    pub error_codes: Vec<String>,
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub identifiers: Vec<IdentifierRule>,
    #[serde(default, rename = "definitionFiles")]
    pub definition_files: Vec<DefinitionFileRule>,
    #[serde(default, rename = "buildDirectories")]
    pub build_directories: Vec<BuildDirectory>,
}

/// A build directory fgOS creates: a classification (`kind`), the name of the root it sits under, the path below
/// that root and properties this component stores and returns without reading. The caller resolves the root name
/// to a real directory; this component touches no filesystem.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildDirectory {
    pub kind: String,
    pub root: String,
    /// Relative, `/`-separated; the last segment may hold one `{name}` placeholder.
    pub path: String,
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
}

impl BuildDirectory {
    /// The path with `value` in place of its placeholder.
    pub fn path_for(&self, value: &str) -> String {
        match self.entry_pattern() {
            Some(("", prefix, suffix)) => {
                format!("{prefix}{value}{suffix}")
            }
            Some((parent, prefix, suffix)) => format!("{parent}/{prefix}{value}{suffix}"),
            None => self.path.clone(),
        }
    }

    /// `(parent, prefix, suffix)` of a path with a placeholder: the entries of `parent` named `prefix…suffix`.
    pub fn entry_pattern(&self) -> Option<(&str, &str, &str)> {
        let (parent, name) = self.path.rsplit_once('/').unwrap_or(("", &self.path));
        let (prefix, rest) = name.split_once('{')?;
        let (_, suffix) = rest.split_once('}')?;
        Some((parent, prefix, suffix))
    }

    /// The part of the path every entry shares: the parent of the placeholder segment, or the whole path.
    pub fn fixed_path(&self) -> &str {
        self.entry_pattern()
            .map_or(self.path.as_str(), |(parent, _, _)| parent)
    }
}

/// The declared build directory of `kind`.
///
/// # Panics
/// When the packaged rules declare no such kind.
pub fn build_directory(kind: &str) -> &'static BuildDirectory {
    packaged_rules()
        .build_directories
        .iter()
        .find(|directory| directory.kind == kind)
        .unwrap_or_else(|| panic!("packaged convention rules declare no `{kind}` build directory"))
}

/// The variable cargo reads its build directory from: the Rust side's one name for it, which the Rust toolchain
/// adapter and the gate's default environment names both take from here.
pub const CARGO_TARGET_DIR_ENV: &str = "CARGO_TARGET_DIR";

/// The variables a gate step points at its own build directories, from the value of `release.buildDirEnv`: unset
/// (anything but a list) means cargo's.
pub fn build_dir_env_names(configured: &serde_json::Value) -> Vec<String> {
    match configured.as_array() {
        Some(names) => names
            .iter()
            .filter_map(|name| name.as_str().map(String::from))
            .collect(),
        None => vec![CARGO_TARGET_DIR_ENV.to_string()],
    }
}

/// Whether `name` is an environment variable name, and so also safe as part of a directory name.
fn is_env_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The persistent directory, below the main checkout, that the branch-point run names in the variable `env`.
/// `None` when `env` is not a variable name.
pub fn branch_point_cache_directory(env: &str) -> Option<String> {
    is_env_name(env).then(|| build_directory("branch-point").path_for(env))
}

/// The directory, below the main checkout, that a step of gate seat `seat` names in the variable `env`. Seat 0 keeps
/// cargo's build in the `release` directory; every other seat and variable has its own. `None` when `env` is not a
/// variable name.
pub fn gate_seat_directory(seat: u64, env: &str) -> Option<String> {
    if !is_env_name(env) {
        return None;
    }
    if seat == 0 && env == CARGO_TARGET_DIR_ENV {
        return Some(build_directory("release").path.clone());
    }
    Some(build_directory("gate-seat").path_for(&format!("{seat}-{env}")))
}

/// The two build directories of one worktree, both of the declared `lane` kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeBuildDirectories {
    /// Where the worktree's workers build.
    pub workers: PathBuf,
    /// Where the pre-land verify of the worktree builds; no confined agent is given it.
    pub gate: PathBuf,
}

/// The build directories of the checkout at `worktree`, below the project's linked-worktrees directory
/// `worktrees`. Both paths are compared as given, so a caller passes canonical ones. The name is the checkout's
/// directory name; a checkout outside `worktrees`, or one named like a head's or a gate's directory, gets a digest
/// of its path in front, so no checkout can name another's directory. `None` when the path has no name.
pub fn worktree_build_directories(
    worktrees: &Path,
    worktree: &Path,
) -> Option<WorktreeBuildDirectories> {
    let lane = build_directory("lane");
    let name = worktree.file_name()?.to_string_lossy().into_owned();
    let reserved = |prefix: &str| name.starts_with(prefix);
    let name = if worktree.parent() != Some(worktrees) || reserved("head-") || reserved("gate-") {
        format!("{}-{name}", path_digest(worktree))
    } else {
        name
    };
    Some(WorktreeBuildDirectories {
        workers: worktrees.join(lane.path_for(&name)),
        gate: worktrees.join(lane.path_for(&format!("gate-{name}"))),
    })
}

/// FNV-1a of the path, as eight hex digits: short, and the same in every release that names these directories.
fn path_digest(path: &Path) -> String {
    let hash = path
        .to_string_lossy()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{:08x}", hash >> 32)
}

/// The file name of a definition (`wf.<name>.yaml`, `agent.<name>.yaml`): a fixed prefix and suffix
/// around a name that follows one of the identifier rules.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefinitionFileRule {
    pub id: String,
    pub prefix: String,
    pub suffix: String,
    pub name_identifier: String,
}

impl DefinitionFileRule {
    /// The name inside `file_name`, or None when the file name does not follow this rule.
    pub fn name_of<'a>(
        &self,
        file_name: &'a str,
        identifiers: &[IdentifierRule],
    ) -> Option<&'a str> {
        let name = file_name
            .strip_prefix(self.prefix.as_str())?
            .strip_suffix(self.suffix.as_str())?;
        let rule = identifiers
            .iter()
            .find(|rule| rule.id == self.name_identifier)?;
        rule.check(name).ok().map(|_| name)
    }
}

/// A name that becomes a path or ref segment: the first character, the rest, a length cap and
/// the names the layout or the runner owns.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentifierRule {
    pub id: String,
    pub first: String,
    pub rest: String,
    pub max_length: usize,
    #[serde(default)]
    pub reserved: Vec<String>,
}

impl IdentifierRule {
    /// `Err` carries the stable code: `invalid-identifier` or `reserved-identifier`.
    pub fn check(&self, value: &str) -> Result<(), &'static str> {
        let mut chars = value.chars();
        let ok = chars.next().is_some_and(|c| self.first.contains(c))
            && value.chars().count() <= self.max_length
            && chars.all(|c| self.rest.contains(c));
        if !ok {
            return Err("invalid-identifier");
        }
        if self.reserved.iter().any(|name| name == value) {
            return Err("reserved-identifier");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub id: String,
    pub kind: String,
    pub shape: RuleShape,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub plan_root_template: Option<String>,
    #[serde(default)]
    pub glob: Option<String>,
    #[serde(default)]
    pub cardinality: Option<Cardinality>,
    pub roots: Vec<String>,
    pub scope: Vec<String>,
    pub posture: Posture,
    /// A path-only refusal, not a body/authority judgment. More specific
    /// admitted placement rows can override a forbidden catch-all.
    #[serde(default)]
    pub forbidden: bool,
    #[serde(default)]
    pub cutoff: Option<String>,
    #[serde(default)]
    pub compatibility: Vec<String>,
    #[serde(default)]
    pub canonical: bool,
    #[serde(default)]
    pub metadata_exempt: bool,
    #[serde(default)]
    pub generated: bool,
    #[serde(default)]
    pub required_metadata_fields: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuleShape {
    NameTemplate,
    PlacementGlob,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cardinality {
    Singleton,
    Collection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Posture {
    Block,
    Warn,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RuleError {
    #[error("invalid-rule-json: {0}")]
    InvalidJson(String),
    #[error("invalid-rule-shape: rule '{0}' has an unsupported shape")]
    InvalidRuleShape(String),
    #[error("invalid-rule: {0}")]
    InvalidRule(String),
}

static RULES: LazyLock<RuleSet> =
    LazyLock::new(|| parse_rules(PACKAGED_RULES).expect("packaged convention rules must be valid"));

pub fn packaged_rules() -> &'static RuleSet {
    &RULES
}

/// The one root discussions live under, from the packaged `discussion` rule, without its trailing slash.
pub fn discussion_root() -> &'static str {
    static ROOT: LazyLock<String> = LazyLock::new(|| {
        packaged_rules()
            .by_kind("discussion")
            .and_then(|rule| rule.roots.first())
            .map(|root| root.trim_end_matches('/').to_owned())
            .expect("packaged convention rules carry a `discussion` rule")
    });
    &ROOT
}

pub fn parse_rules(input: &str) -> Result<RuleSet, RuleError> {
    let value: serde_json::Value =
        serde_json::from_str(input).map_err(|error| RuleError::InvalidJson(error.to_string()))?;
    if let Some(rules) = value.get("rules").and_then(serde_json::Value::as_array) {
        for (index, rule) in rules.iter().enumerate() {
            let shape = rule.get("shape").and_then(serde_json::Value::as_str);
            if !matches!(shape, Some("name-template" | "placement-glob")) {
                let id = rule
                    .get("id")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| index.to_string());
                return Err(RuleError::InvalidRuleShape(id));
            }
        }
    }
    let rules: RuleSet =
        serde_json::from_value(value).map_err(|error| RuleError::InvalidJson(error.to_string()))?;
    validate_rules(&rules)?;
    Ok(rules)
}

fn validate_rules(rules: &RuleSet) -> Result<(), RuleError> {
    if rules.contract != "convention.rules.v1" {
        return Err(RuleError::InvalidRule("unexpected contract id".into()));
    }
    let mut ids = HashSet::new();
    let mut kinds = HashMap::new();
    for rule in &rules.rules {
        if !ids.insert(rule.id.as_str()) {
            return Err(RuleError::InvalidRule(format!(
                "duplicate id '{}'",
                rule.id
            )));
        }
        if kinds
            .insert(rule.kind.as_str(), rule.shape)
            .is_some_and(|shape| shape != rule.shape || shape == RuleShape::NameTemplate)
        {
            return Err(RuleError::InvalidRule(format!(
                "kind '{}' must have one shape and at most one name template",
                rule.kind
            )));
        }
        if rule.forbidden && rule.shape != RuleShape::PlacementGlob {
            return Err(RuleError::InvalidRule(format!(
                "forbidden rule '{}' must be placement-glob",
                rule.id
            )));
        }
        match rule.shape {
            RuleShape::NameTemplate if rule.template.is_none() || rule.cardinality.is_some() => {
                return Err(RuleError::InvalidRule(format!(
                    "name-template rule '{}' has invalid fields",
                    rule.id
                )));
            }
            RuleShape::PlacementGlob if rule.glob.is_none() || rule.cardinality.is_none() => {
                return Err(RuleError::InvalidRule(format!(
                    "placement-glob rule '{}' has invalid fields",
                    rule.id
                )));
            }
            _ => {}
        }
    }
    let placement = rules
        .rules
        .iter()
        .filter(|rule| rule.shape == RuleShape::PlacementGlob)
        .collect::<Vec<_>>();
    for (index, left) in placement.iter().enumerate() {
        for right in &placement[index + 1..] {
            let left_glob = left.glob.as_deref().expect("validated placement rule");
            let right_glob = right.glob.as_deref().expect("validated placement rule");
            if glob_specificity(left_glob) == glob_specificity(right_glob)
                && globs_overlap(left_glob, right_glob)
            {
                return Err(RuleError::InvalidRule(format!(
                    "placement rules '{}' and '{}' overlap at equal specificity",
                    left.id, right.id
                )));
            }
        }
    }
    validate_build_directories(&rules.build_directories)
}

fn validate_build_directories(directories: &[BuildDirectory]) -> Result<(), RuleError> {
    let mut kinds = HashSet::new();
    for directory in directories {
        let segments: Vec<&str> = directory.path.split('/').collect();
        let relative = segments
            .iter()
            .all(|s| !s.is_empty() && *s != "." && *s != ".." && !s.contains(['\\', ':']));
        let braces = |s: &&str| (s.matches('{').count(), s.matches('}').count());
        let placeholder = match segments.split_last() {
            Some((last, parents)) => {
                parents.iter().all(|s| braces(s) == (0, 0))
                    && (braces(last) == (0, 0)
                        || braces(last) == (1, 1) && last.find('{') < last.find('}'))
            }
            None => false,
        };
        if !kinds.insert(directory.kind.as_str())
            || directory.kind.is_empty()
            || directory.root.is_empty()
            || !relative
            || !placeholder
        {
            return Err(RuleError::InvalidRule(format!(
                "build directory '{}' has invalid fields",
                directory.kind
            )));
        }
    }
    Ok(())
}

pub(crate) fn glob_specificity(glob: &str) -> Vec<u8> {
    glob.split('/')
        .map(|segment| match segment {
            "**" => 0,
            "*" => 1,
            value if value.contains('<') && value.contains('>') => 2,
            _ => 3,
        })
        .collect()
}

fn globs_overlap(left: &str, right: &str) -> bool {
    let left = left.split('/').collect::<Vec<_>>();
    let right = right.split('/').collect::<Vec<_>>();
    let mut pending = VecDeque::from([(0, 0)]);
    let mut visited = HashSet::new();
    while let Some((left_index, right_index)) = pending.pop_front() {
        if !visited.insert((left_index, right_index)) {
            continue;
        }
        if left_index == left.len() && right_index == right.len() {
            return true;
        }
        if left.get(left_index) == Some(&"**") {
            pending.push_back((left_index + 1, right_index));
        }
        if right.get(right_index) == Some(&"**") {
            pending.push_back((left_index, right_index + 1));
        }
        let (Some(left_segment), Some(right_segment)) =
            (left.get(left_index), right.get(right_index))
        else {
            continue;
        };
        if segments_can_match(left_segment, right_segment) {
            let next_left = left_index + usize::from(*left_segment != "**");
            let next_right = right_index + usize::from(*right_segment != "**");
            if (next_left, next_right) != (left_index, right_index) {
                pending.push_back((next_left, next_right));
            }
        }
    }
    false
}

fn segments_can_match(left: &str, right: &str) -> bool {
    is_wildcard(left) || is_wildcard(right) || left == right
}

fn is_wildcard(segment: &str) -> bool {
    matches!(segment, "*" | "**")
        || (segment.contains('<') && segment.contains('>') && segment.len() > 2)
}

impl RuleSet {
    pub fn by_kind(&self, kind: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.kind == kind)
    }

    pub fn identifier(&self, id: &str) -> Option<&IdentifierRule> {
        self.identifiers.iter().find(|rule| rule.id == id)
    }

    pub fn definition_file(&self, id: &str) -> Option<&DefinitionFileRule> {
        self.definition_files.iter().find(|rule| rule.id == id)
    }

    pub fn placement_rules(&self) -> impl Iterator<Item = &Rule> {
        self.rules
            .iter()
            .filter(|rule| rule.shape == RuleShape::PlacementGlob)
    }
}

#[cfg(test)]
mod tests {
    use super::discussion_root;

    #[test]
    fn discussion_root_is_the_packaged_rule_root_without_its_trailing_slash() {
        assert_eq!(discussion_root(), "plans/discussions");
    }
}
