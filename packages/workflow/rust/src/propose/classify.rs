//! What kind of slice a set of write paths makes, and the rigor it carries.
//!
//! The table is data (the case's domain keeps it as `slice-kinds.yaml`); this module only reads it and applies it.
//! Each write path takes the matching rule with the highest rigor, the slice takes its highest-rigor path (the
//! first listed rule wins a tie), and an agent may raise the result with a reason but never lower it. A kind that
//! needs the owner first is returned with `dispatch: false`: the caller asks before launching any seat.
//!
//! A directory or a glob names files this module cannot see. Without `list_files` it judges them by the rules
//! anchored under them and reports them in `unresolvedScopes`, so the caller must expand them (the proposal refuses
//! to go on while one is left); with `list_files` every file below the scope is classified too, which is how a rule
//! such as "any .sql file" reaches a parent directory.

use std::path::Path;

use serde_json::{json, Map, Value};

use super::{has_text, is_text, rank, Refused};
use crate::definition::guide::RIGOR_ORDER;

const TABLE_VERSION: f64 = 1.0;

/// The lowest rigor a table may give each kind. A table edit cannot quietly classify these low.
const KIND_FLOORS: [(&str, &str); 5] = [
    ("contract", "high"),
    ("platform", "high"),
    ("irreversible", "critical"),
    ("code", "standard"),
    ("test", "standard"),
];

fn invalid(message: String) -> Refused {
    Refused::new("slice-table-invalid", message)
}

/// One rule of the table: its fields as written, its place in the list and its patterns as segments.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub id: String,
    pub kind: String,
    pub rigor: String,
    pub capability: Option<String>,
    pub pattern: Option<String>,
    pub ask_owner_first: bool,
    pub follow_up: Option<Value>,
    pub order: usize,
    pub globs: Vec<Vec<String>>,
    /// The rule as the table wrote it, which [`SliceTable::to_json`] gives back.
    pub raw: Map<String, Value>,
}

/// A checked slice table.
#[derive(Debug, Clone, PartialEq)]
pub struct SliceTable {
    pub version: u64,
    pub default_rule_id: String,
    pub single_run_max_paths: u64,
    pub single_run_max_rigor: String,
    pub rules: Vec<Rule>,
}

fn text_of<'a>(value: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn rule_of(raw: &Map<String, Value>, order: usize) -> Rule {
    let text = |key| text_of(raw, key).map(str::to_string);
    let patterns: Vec<String> = raw
        .get("match")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    Rule {
        id: text("id").unwrap_or_default(),
        kind: text("kind").unwrap_or_default(),
        rigor: text("rigor").unwrap_or_default(),
        capability: text("capability"),
        pattern: text("pattern"),
        ask_owner_first: raw.get("askOwnerFirst") == Some(&Value::Bool(true)),
        follow_up: raw.get("followUp").filter(|v| !v.is_null()).cloned(),
        order,
        globs: patterns
            .iter()
            .map(|glob| glob.split('/').map(str::to_string).collect())
            .collect(),
        raw: raw.clone(),
    }
}

fn whole_number(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .filter(|n| n.fract() == 0.0 && n.is_finite())
}

fn validate_rule(rule: &Value, index: usize, ids: &mut Vec<String>) -> Result<(), Refused> {
    let place = format!("slice-kinds rule {}", index + 1);
    let Some(map) = rule.as_object().filter(|m| is_text(m.get("id"))) else {
        return Err(invalid(format!("{place} needs an id")));
    };
    let id = text_of(map, "id").unwrap_or_default();
    if ids.iter().any(|known| known == id) {
        return Err(invalid(format!("{place}: id \"{id}\" is used twice")));
    }
    ids.push(id.to_string());
    let named = format!("{place} (\"{id}\")");
    if !is_text(map.get("kind")) {
        return Err(invalid(format!("{named} needs a kind")));
    }
    let rigor = text_of(map, "rigor").filter(|r| RIGOR_ORDER.contains(r));
    let Some(rigor) = rigor else {
        return Err(invalid(format!(
            "{named}: rigor must be one of {}",
            RIGOR_ORDER.join(", ")
        )));
    };
    let patterns_ok = map
        .get("match")
        .and_then(Value::as_array)
        .is_some_and(|list| !list.is_empty() && list.iter().all(|p| is_text(Some(p))));
    if !patterns_ok {
        return Err(invalid(format!(
            "{named} needs a list of path patterns in match"
        )));
    }
    let kind = text_of(map, "kind").unwrap_or_default();
    if let Some((_, floor)) = KIND_FLOORS.iter().find(|(k, _)| *k == kind) {
        if rank(Some(rigor)) < rank(Some(floor)) {
            return Err(invalid(format!(
                "{named}: kind {kind} cannot be below {floor}"
            )));
        }
    }
    if map.get("askOwnerFirst") == Some(&Value::Bool(true)) {
        if rigor != "critical" || map.contains_key("capability") || map.contains_key("pattern") {
            return Err(invalid(format!(
                "{named}: an ask-owner-first kind is critical and names no capability or pattern"
            )));
        }
    } else {
        if kind == "irreversible" {
            return Err(invalid(format!(
                "{named}: an irreversible kind must ask the owner first"
            )));
        }
        if !(is_text(map.get("capability")) && is_text(map.get("pattern"))) {
            return Err(invalid(format!(
                "{named} needs a capability and a pattern, or askOwnerFirst"
            )));
        }
    }
    if let Some(follow_up) = map.get("followUp") {
        if !(is_text(follow_up.get("capability")) && is_text(follow_up.get("pattern"))) {
            return Err(invalid(format!(
                "{named}: followUp needs a capability and a pattern"
            )));
        }
    }
    Ok(())
}

impl SliceTable {
    /// Read and check a table from its text. A table with an unknown version, a missing or low default, a kind
    /// below its floor, a missing protected kind or a malformed rule is refused by name, so a bad edit cannot
    /// quietly classify slices low.
    pub fn parse(text: &str, file: &str) -> Result<Self, Refused> {
        let raw = crate::definition::units::parse_yaml(text, file).map_err(|refusal| {
            Refused::new(
                "slice-table-invalid",
                crate::definition::units::yaml_refusal_text(&refusal, file),
            )
        })?;
        Self::from_raw(&raw)
    }

    /// Check a table already read into a value.
    pub fn from_raw(raw: &Value) -> Result<Self, Refused> {
        if raw.get("version").and_then(Value::as_f64) != Some(TABLE_VERSION) {
            return Err(invalid(format!(
                "slice-kinds version must be {TABLE_VERSION}"
            )));
        }
        let default_kind = raw.get("default").and_then(|d| d.get("kind"));
        if !is_text(default_kind) {
            return Err(invalid("slice-kinds needs a default kind".into()));
        }
        let default_kind = default_kind.and_then(Value::as_str).unwrap_or_default();
        let rules = raw
            .get("rules")
            .and_then(Value::as_array)
            .filter(|rules| !rules.is_empty())
            .ok_or_else(|| invalid("slice-kinds needs rules".into()))?;
        let mut ids = Vec::new();
        for (index, rule) in rules.iter().enumerate() {
            validate_rule(rule, index, &mut ids)?;
        }
        let kind_of = |rule: &Value| rule.get("kind").and_then(Value::as_str).map(str::to_string);
        for kind in ["contract", "platform", "irreversible"] {
            if !rules
                .iter()
                .any(|rule| kind_of(rule).as_deref() == Some(kind))
            {
                return Err(invalid(format!("slice-kinds needs a rule of kind {kind}")));
            }
        }
        let Some(default_rule) = rules
            .iter()
            .find(|rule| kind_of(rule).as_deref() == Some(default_kind))
        else {
            return Err(invalid(format!(
                "slice-kinds default kind \"{default_kind}\" has no rule"
            )));
        };
        if rank(default_rule.get("rigor").and_then(Value::as_str)) < rank(Some("standard")) {
            return Err(invalid("the default kind cannot be below standard".into()));
        }
        let request = raw.get("request").filter(|r| !r.is_null());
        let max_paths = whole_number(request.and_then(|r| r.get("singleRunMaxPaths")))
            .filter(|n| *n >= 1.0)
            .ok_or_else(|| {
                invalid(
                    "slice-kinds request.singleRunMaxPaths must be a whole number of at least 1"
                        .into(),
                )
            })?;
        let max_rigor = request
            .and_then(|r| r.get("singleRunMaxRigor"))
            .and_then(Value::as_str)
            .filter(|r| RIGOR_ORDER.contains(r) && rank(Some(r)) >= rank(Some("standard")));
        let Some(max_rigor) = max_rigor else {
            let allowed: Vec<&str> = RIGOR_ORDER
                .iter()
                .copied()
                .filter(|r| rank(Some(r)) >= rank(Some("standard")))
                .collect();
            return Err(invalid(format!(
                "slice-kinds request.singleRunMaxRigor must be one of {}",
                allowed.join(", ")
            )));
        };
        Ok(Self {
            version: 1,
            default_rule_id: default_rule
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            single_run_max_paths: max_paths as u64,
            single_run_max_rigor: max_rigor.to_string(),
            rules: rules
                .iter()
                .enumerate()
                .map(|(order, rule)| rule_of(rule.as_object().expect("checked above"), order))
                .collect(),
        })
    }

    /// A table as [`SliceTable::to_json`] writes it, read back without the checks (a caller that adjusts a checked
    /// table, such as a test narrowing its request section).
    pub fn from_json(value: &Value) -> Self {
        let request = &value["request"];
        Self {
            version: value["version"].as_u64().unwrap_or(1),
            default_rule_id: value["defaultRuleId"].as_str().unwrap_or_default().into(),
            single_run_max_paths: request["singleRunMaxPaths"].as_u64().unwrap_or(1),
            single_run_max_rigor: request["singleRunMaxRigor"]
                .as_str()
                .unwrap_or_default()
                .into(),
            rules: value["rules"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(order, rule)| {
                    let mut raw = rule.as_object().cloned().unwrap_or_default();
                    raw.remove("order");
                    raw.remove("globs");
                    rule_of(&raw, order)
                })
                .collect(),
        }
    }

    /// The table as JSON: the rules as written plus their `order` and `globs`.
    pub fn to_json(&self) -> Value {
        let rules: Vec<Value> = self
            .rules
            .iter()
            .map(|rule| {
                let mut out = rule.raw.clone();
                out.insert("order".into(), json!(rule.order));
                out.insert("globs".into(), json!(rule.globs));
                Value::Object(out)
            })
            .collect();
        json!({
            "version": self.version,
            "defaultRuleId": self.default_rule_id,
            "request": {
                "singleRunMaxPaths": self.single_run_max_paths,
                "singleRunMaxRigor": self.single_run_max_rigor,
            },
            "rules": rules,
        })
    }

    fn default_rule(&self) -> &Rule {
        self.rules
            .iter()
            .find(|rule| rule.id == self.default_rule_id)
            .expect("a checked table has its default rule")
    }
}

/// The slice table of one domain of the payload at `payload_root` (`domains/<domain>/slice-kinds.yaml`). A domain
/// that keeps no slice table is refused by name: the table of another domain is never used in its place.
pub fn slice_table_for(payload_root: &Path, domain: &str) -> Result<SliceTable, Refused> {
    let path = payload_root
        .join("domains")
        .join(domain)
        .join("slice-kinds.yaml");
    let missing = || {
        Refused::new(
            "slice-table-missing",
            format!("domain \"{domain}\" declares no slice table (slice-kinds.yaml), so its slices cannot be classified"),
        )
    };
    if domain.is_empty() || domain.contains(['/', '\\']) || domain.starts_with('.') {
        return Err(missing());
    }
    let text = std::fs::read_to_string(&path).map_err(|_| missing())?;
    SliceTable::parse(&text, &path.to_string_lossy())
}

/// The repository files under a directory or glob.
pub type ListFiles<'a> = &'a dyn Fn(&str) -> Vec<String>;

/// A write path read as segments: `scope_like` when it may name a directory (or a glob), `glob` when it has a
/// wildcard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Write {
    pub path: String,
    pub segments: Vec<String>,
    pub glob: bool,
    pub scope_like: bool,
}

fn write_of(segments: Vec<String>, scope_like: bool) -> Write {
    let glob = segments.iter().any(|s| s.contains('*'));
    Write {
        path: segments.join("/"),
        segments,
        glob,
        scope_like: scope_like || glob,
    }
}

/// Whether a last segment reads as a file name: a dot after a character that is no dot, with something after it.
fn looks_like_file(last: &str) -> bool {
    let chars: Vec<char> = last.chars().collect();
    (1..chars.len().saturating_sub(1)).any(|k| chars[k] == '.' && chars[k - 1] != '.')
}

/// One write path as the write-scope reader reads it (no `//` or `.` segments, no trailing slash), so a path it
/// would refuse is refused here by name. `.` is the whole repository, read as the glob `**`.
pub fn normalize_write(raw: &str) -> Result<Write, Refused> {
    if !has_text(raw) {
        return Err(Refused::new(
            "slice-write-invalid",
            "a slice write path must be a non-empty string",
        ));
    }
    let trimmed = raw.trim();
    if trimmed.split('/').all(|s| s.is_empty() || s == ".") {
        return Ok(write_of(vec!["**".into()], false));
    }
    let entry = fgos_write_scope::canonicalize(raw).map_err(|e| {
        Refused::new(
            "slice-write-invalid",
            format!("slice write path \"{raw}\" is refused: {e}"),
        )
    })?;
    let last = entry.rsplit('/').next().unwrap_or_default();
    let scope_like = trimmed.ends_with('/') || !looks_like_file(last);
    Ok(write_of(
        entry.split('/').map(str::to_string).collect(),
        scope_like,
    ))
}

/// Does `rule` cover this write? A file is matched by its path; a glob by the files it can name (a rule that
/// starts with `**` joins in only when the glob has no `**` of its own or starts with one, so `docs/**` is not
/// every `.sql` file); a path that could be a directory also covers every rule anchored below it.
fn rule_covers(rule: &Rule, write: &Write) -> bool {
    let any_dir = |glob: &Vec<String>| glob.first().is_some_and(|s| s == "**");
    let joins = |glob: &Vec<String>| {
        !(write.glob
            && any_dir(glob)
            && write.segments.first().is_some_and(|s| s != "**")
            && write.segments.iter().any(|s| s == "**"))
    };
    if rule
        .globs
        .iter()
        .any(|glob| joins(glob) && fgos_write_scope::globs_meet(glob, &write.segments))
    {
        return true;
    }
    if write.glob {
        return false;
    }
    let mut below = write.segments.clone();
    below.push("**".into());
    rule.globs
        .iter()
        .any(|glob| !any_dir(glob) && fgos_write_scope::globs_meet(glob, &below))
}

fn classify_path<'t>(table: &'t SliceTable, write: &Write) -> (&'t Rule, bool) {
    let mut best: Option<&Rule> = None;
    for rule in &table.rules {
        if !rule_covers(rule, write) {
            continue;
        }
        if best.is_none_or(|b| rank(Some(&rule.rigor)) > rank(Some(&b.rigor))) {
            best = Some(rule);
        }
    }
    match best {
        Some(rule) => (rule, false),
        None => (table.default_rule(), true),
    }
}

/// Classify one writing slice from its write paths: `{ kind, ruleId, capability, pattern, followUp, rigor,
/// tableRigor, raised, askOwnerFirst, dispatch, unresolvedScopes, paths }`.
///
/// `raise` is an agent's raise (`{ rigor, reason }`): it needs a reason and may not lower the table. `list_files`
/// answers the repository files under a directory or glob; with it every such file is classified as well,
/// without it the scope is reported in `unresolvedScopes`.
pub fn classify_slice(
    writes: &[String],
    raise: Option<&Value>,
    list_files: Option<ListFiles<'_>>,
    table: &SliceTable,
) -> Result<Value, Refused> {
    if writes.is_empty() {
        return Err(Refused::new(
            "slice-writes-missing",
            "a writing slice needs at least one write path",
        ));
    }
    let normalized = writes
        .iter()
        .map(|raw| normalize_write(raw))
        .collect::<Result<Vec<_>, _>>()?;
    let mut unresolved: Vec<String> = Vec::new();
    let mut judged: Vec<(Write, &Rule, bool)> = Vec::new();
    for write in normalized {
        let (rule, by_default) = classify_path(table, &write);
        let scope = if write.path == "**" {
            ".".to_string()
        } else {
            write.path.clone()
        };
        let scope_like = write.scope_like;
        judged.push((write, rule, by_default));
        if !scope_like {
            continue;
        }
        let Some(list) = list_files else {
            unresolved.push(scope);
            continue;
        };
        for file in list(&scope) {
            let member = write_of(file.split('/').map(str::to_string).collect(), false);
            let (rule, by_default) = classify_path(table, &member);
            judged.push((member, rule, by_default));
        }
    }

    let mut top = &judged[0];
    for entry in &judged {
        let better = rank(Some(&entry.1.rigor)) - rank(Some(&top.1.rigor));
        if better > 0 || (better == 0 && entry.1.order < top.1.order) {
            top = entry;
        }
    }
    let rule = top.1;

    let mut rigor = rule.rigor.clone();
    let mut raised = Value::Null;
    if let Some(raise) = raise.filter(|r| !r.is_null()) {
        let wanted = raise
            .get("rigor")
            .and_then(Value::as_str)
            .filter(|r| RIGOR_ORDER.contains(r));
        let Some(wanted) = wanted else {
            return Err(Refused::new(
                "slice-raise-invalid",
                format!("a raise must name a rigor of {}", RIGOR_ORDER.join(", ")),
            ));
        };
        if !is_text(raise.get("reason")) {
            return Err(Refused::new(
                "slice-raise-needs-reason",
                "a raise needs a reason",
            ));
        }
        if rank(Some(wanted)) < rank(Some(&rule.rigor)) {
            return Err(Refused::new(
                "slice-rigor-below-table",
                format!(
                    "the slice is {} by its paths; a raise cannot lower it to {wanted}",
                    rule.rigor
                ),
            ));
        }
        if rank(Some(wanted)) > rank(Some(&rule.rigor)) {
            rigor = wanted.to_string();
            let reason = raise["reason"].as_str().unwrap_or_default().trim();
            raised = json!({ "rigor": wanted, "reason": reason });
        }
    }

    let ask = rule.ask_owner_first;
    let paths: Vec<Value> = judged
        .iter()
        .map(|(write, rule, by_default)| {
            json!({ "path": write.path, "ruleId": rule.id, "byDefault": by_default })
        })
        .collect();
    Ok(json!({
        "kind": rule.kind,
        "ruleId": rule.id,
        "capability": if ask { Value::Null } else { json!(rule.capability) },
        "pattern": if ask { Value::Null } else { json!(rule.pattern) },
        "followUp": if ask { Value::Null } else { rule.follow_up.clone().unwrap_or(Value::Null) },
        "rigor": rigor,
        "tableRigor": rule.rigor,
        "raised": raised,
        "askOwnerFirst": ask,
        "dispatch": !ask,
        "unresolvedScopes": unresolved,
        "paths": paths,
    }))
}
