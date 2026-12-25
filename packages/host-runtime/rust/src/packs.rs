//! A domain pack's manifest, `domains/<name>/pack.yaml` (contract `domain-pack.v1`,
//! `packages/host-runtime/contracts/domain-pack.v1.json`): the pack's binary, its verbs in the verb manifest's entry
//! shape (help text, sub-commands and their flags), the head permission rows it adds, the config key that lists the
//! files it regenerates before land and its plan model (which files are its plans and which verb checks them). Every shape rule lives here, once: the host reads it for the pack lane, help, the
//! permission table and the land door, the pack binary reads its own embedded copy to parse its flags. Fail closed: a manifest that breaks a rule is refused by name, never partly used.

use crate::cli_args::GLOBAL_FLAGS;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// The contract a pack manifest declares.
pub const CONTRACT: &str = "domain-pack.v1";

/// The keys a pack's permission row may carry: a pack row is always forwarded, never `node`/`native`, never appends
/// argv and never targets a session.
const ROW_KEYS: [&str; 5] = ["prefix", "decision", "read", "refuseFlags", "ticket"];

/// The decisions a row may take.
const DECISIONS: [&str; 3] = ["allow", "ask", "deny"];

/// The loaded manifest of one pack.
#[derive(Debug, Clone, PartialEq)]
pub struct PackManifest {
    pub name: String,
    pub version: String,
    /// The binary's name, without a platform suffix (`fgos-coding`).
    pub binary: String,
    /// One entry per verb, in the verb manifest's entry shape.
    pub verbs: Vec<Value>,
    /// Head permission rows by persona.
    pub permissions: BTreeMap<String, Vec<Value>>,
    /// The config path whose value lists the files and globs the domain regenerates before land
    /// (`verify.regenerate.files` for the coding pack); `None` when the pack regenerates nothing.
    pub generated_files: Option<String>,
    /// The pack's plan model (`planModel`): which files are its plans, the `contract:` id they carry and the verb
    /// that checks their content; `None` when the pack has no plans.
    pub plan_model: Option<PlanModelDecl>,
}

/// A pack's declared plan model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanModelDecl {
    /// The id a plan's frontmatter `contract:` carries.
    pub contract: String,
    /// One repository-relative path glob whose first segment is literal.
    pub files: String,
    /// The words of the pack's check verb: a verb the pack declares, then its sub-command if it has one.
    pub check: Vec<String>,
}

/// Why a manifest is refused: a stable code and the reason in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackRefusal {
    pub code: &'static str,
    pub detail: String,
}

impl std::fmt::Display for PackRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

fn invalid(detail: impl Into<String>) -> PackRefusal {
    PackRefusal {
        code: "pack-manifest-invalid",
        detail: detail.into(),
    }
}

/// Whether `word` is a lowercase word: `[a-z][a-z0-9-]*`.
pub fn is_word(word: &str) -> bool {
    let mut chars = word.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The path of pack `name`'s manifest under a payload root (or a checkout): `domains/<name>/pack.yaml`.
pub fn manifest_path(root: &Path, name: &str) -> std::path::PathBuf {
    root.join("domains").join(name).join("pack.yaml")
}

/// Loads pack `name`'s manifest from `<root>/domains/<name>/pack.yaml`. `personas` are the personas a permission row
/// may name. The name is checked before it is joined to a path.
pub fn load(root: &Path, name: &str, personas: &[&str]) -> Result<PackManifest, PackRefusal> {
    if !is_word(name) {
        return Err(invalid(format!(
            "pack name '{name}' is not a lowercase word"
        )));
    }
    let path = manifest_path(root, name);
    let text = std::fs::read_to_string(&path).map_err(|error| PackRefusal {
        code: "pack-manifest-missing",
        detail: format!("{}: {error}", path.display()),
    })?;
    parse(&text, name, personas)
}

/// Reads a manifest's text as pack `name`'s manifest.
pub fn parse(text: &str, name: &str, personas: &[&str]) -> Result<PackManifest, PackRefusal> {
    if !is_word(name) {
        return Err(invalid(format!(
            "pack name '{name}' is not a lowercase word"
        )));
    }
    let doc = fgos_yaml_doc::parse(text.as_bytes(), fgos_yaml_doc::Profile::Tool, "pack.yaml")
        .and_then(|doc| doc.to_json())
        .map_err(|refusal| invalid(refusal.to_string()))?;
    let Value::Object(doc) = doc else {
        return Err(invalid("the manifest is not a mapping"));
    };
    for key in doc.keys() {
        if ![
            "contract",
            "name",
            "version",
            "binary",
            "verbs",
            "permissions",
            "generatedFiles",
            "planModel",
        ]
        .contains(&key.as_str())
        {
            return Err(invalid(format!("unknown key '{key}'")));
        }
    }
    let text_of = |key: &str| -> Result<String, PackRefusal> {
        doc.get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| invalid(format!("'{key}' must be a string")))
    };
    let contract = text_of("contract")?;
    if contract != CONTRACT {
        return Err(invalid(format!(
            "contract is '{contract}', expected '{CONTRACT}'"
        )));
    }
    let declared = text_of("name")?;
    if declared != name {
        return Err(PackRefusal {
            code: "pack-name-mismatch",
            detail: format!("the manifest of pack '{name}' names '{declared}'"),
        });
    }
    let version = text_of("version")?;
    let binary = text_of("binary")?;
    if !is_word(&binary) {
        return Err(invalid(format!(
            "binary '{binary}' must be one path segment without extension"
        )));
    }
    let verbs = match doc.get("verbs") {
        Some(Value::Array(verbs)) if !verbs.is_empty() => verbs.clone(),
        _ => return Err(invalid("'verbs' must be a non-empty list")),
    };
    let mut seen = std::collections::BTreeSet::new();
    for verb in &verbs {
        let verb_name = verb
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("every verb carries a 'name'"))?;
        if !is_word(verb_name) {
            return Err(invalid(format!(
                "verb name '{verb_name}' is not a lowercase word"
            )));
        }
        if !seen.insert(verb_name.to_owned()) {
            return Err(invalid(format!("verb '{verb_name}' is declared twice")));
        }
        for key in ["invoke", "description"] {
            if !verb.get(key).is_some_and(Value::is_string) {
                return Err(invalid(format!("verb '{verb_name}' has no '{key}'")));
            }
        }
        let effect = |node: &Value, leaf: &str| match node.get("effect") {
            None => Ok(()),
            Some(Value::String(effect)) if effect == "read" || effect == "write" => Ok(()),
            Some(_) => Err(invalid(format!(
                "verb '{leaf}': 'effect' must be 'read' or 'write'"
            ))),
        };
        effect(verb, verb_name)?;
        if let Some(subs) = verb.get("subcommands") {
            let Some(subs) = subs.as_object() else {
                return Err(invalid(format!(
                    "verb '{verb_name}': 'subcommands' must be a mapping"
                )));
            };
            if let Some(bad) = subs.keys().find(|sub| !is_word(sub)) {
                return Err(invalid(format!(
                    "verb '{verb_name}': sub-command '{bad}' is not a lowercase word"
                )));
            }
            for (sub, node) in subs {
                effect(node, &format!("{verb_name} {sub}"))?;
            }
        }
    }
    let permissions = match doc.get("permissions") {
        None => BTreeMap::new(),
        Some(Value::Object(by_persona)) => {
            let mut rows = BTreeMap::new();
            for (persona, list) in by_persona {
                if !personas.contains(&persona.as_str()) {
                    return Err(invalid(format!("unknown persona '{persona}'")));
                }
                let Value::Array(list) = list else {
                    return Err(invalid(format!(
                        "permissions.{persona} must be a list of rows"
                    )));
                };
                for row in list {
                    check_row(name, persona, row)?;
                }
                rows.insert(persona.clone(), list.clone());
            }
            rows
        }
        Some(_) => {
            return Err(invalid(
                "'permissions' must be a mapping of persona to rows",
            ))
        }
    };
    let generated_files = match doc.get("generatedFiles") {
        None => None,
        Some(Value::String(path)) if !path.trim().is_empty() => Some(path.clone()),
        Some(_) => return Err(invalid("'generatedFiles' must be a non-empty config path")),
    };
    let mut manifest = PackManifest {
        name: declared,
        version,
        binary,
        verbs,
        permissions,
        generated_files,
        plan_model: None,
    };
    manifest.plan_model = match doc.get("planModel") {
        None => None,
        Some(model) => Some(plan_model(&manifest, model)?),
    };
    Ok(manifest)
}

/// The `planModel` mapping: exactly `contract`, `files` and `check`, each a non-empty string. `files` is a
/// repository-relative glob (no `..`, no backslash, `**` only as a whole segment) whose first segment is literal, so
/// a pack cannot claim the whole tree; `check` names a verb of this pack and, when that verb has sub-commands, one of
/// them.
fn plan_model(manifest: &PackManifest, model: &Value) -> Result<PlanModelDecl, PackRefusal> {
    let bad = |why: String| invalid(format!("'planModel' {why}"));
    let Value::Object(model) = model else {
        return Err(bad("must be a mapping of contract, files and check".into()));
    };
    if let Some(key) = model
        .keys()
        .find(|key| !["contract", "files", "check"].contains(&key.as_str()))
    {
        return Err(bad(format!("has an unknown key '{key}'")));
    }
    let text = |key: &str| match model.get(key) {
        Some(Value::String(text)) if !text.trim().is_empty() && text.trim() == text => {
            Ok(text.clone())
        }
        _ => Err(bad(format!("'{key}' must be a non-empty string"))),
    };
    let (contract, files, check) = (text("contract")?, text("files")?, text("check")?);
    let segments: Vec<&str> = files.split('/').collect();
    let wild = |segment: &str| segment.contains(['*', '?', '[', '{']);
    if files.starts_with('/')
        || files.contains(['\\', '\0'])
        || segments
            .iter()
            .any(|s| s.is_empty() || *s == "." || *s == ".." || (s.contains("**") && *s != "**"))
        || wild(segments[0])
    {
        return Err(bad(format!(
            "files '{files}' must be a repository-relative glob whose first segment is literal"
        )));
    }
    let check: Vec<String> = check.split(' ').map(str::to_owned).collect();
    let fits = match check.as_slice() {
        [verb] => manifest.entry(verb).is_some() && manifest.subs(verb).is_empty(),
        [verb, sub] => manifest.has(verb, sub),
        _ => false,
    };
    if !fits {
        return Err(bad(format!(
            "check '{}' must name a verb of pack '{}' and its sub-command, if it has any",
            check.join(" "),
            manifest.name
        )));
    }
    Ok(PlanModelDecl {
        contract,
        files,
        check,
    })
}

/// One permission row: only the keys a pack row may carry, a known decision, and a prefix of at least two
/// non-empty words starting with the pack's name.
fn check_row(name: &str, persona: &str, row: &Value) -> Result<(), PackRefusal> {
    let Value::Object(row) = row else {
        return Err(invalid(format!(
            "permissions.{persona}: a row is a mapping"
        )));
    };
    if let Some(key) = row.keys().find(|key| !ROW_KEYS.contains(&key.as_str())) {
        return Err(invalid(format!(
            "permissions.{persona}: a pack row may not carry '{key}'"
        )));
    }
    let prefix = row
        .get("prefix")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("permissions.{persona}: a row has no prefix")))?;
    let words: Vec<&str> = prefix.split(' ').collect();
    if words.len() < 2 || words.iter().any(|word| word.is_empty()) || words[0] != name {
        return Err(PackRefusal {
            code: "pack-row-outside-namespace",
            detail: format!(
                "permissions.{persona}: prefix '{prefix}' must be '{name} <verb> ...', words separated by one space"
            ),
        });
    }
    let decision = match row.get("decision").and_then(Value::as_str) {
        Some(decision) if DECISIONS.contains(&decision) => decision,
        _ => {
            return Err(invalid(format!(
                "permissions.{persona}: row '{prefix}' needs a decision of allow, ask or deny"
            )))
        }
    };
    match row.get("ticket") {
        Some(ticket) if decision != "allow" || !is_ticket(ticket) => Err(invalid(format!(
            "permissions.{persona}: row '{prefix}': 'ticket' stands only on an allow row, as {{flags: [<name>...]}} with flag names without dashes"
        ))),
        _ => Ok(()),
    }
}

/// The `ticket` key of a row: exactly `flags`, a list of flag names. `worktree` and `json` are the window's own.
fn is_ticket(ticket: &Value) -> bool {
    ticket.as_object().is_some_and(|ticket| {
        ticket.len() == 1
            && ticket
                .get("flags")
                .and_then(Value::as_array)
                .is_some_and(|flags| {
                    flags.iter().all(|flag| {
                        flag.as_str()
                            .is_some_and(|f| is_word(f) && f != "worktree" && f != "json")
                    })
                })
    })
}

impl PackManifest {
    /// The entry of `verb`, if the pack declares it.
    pub fn entry(&self, verb: &str) -> Option<&Value> {
        self.verbs
            .iter()
            .find(|entry| entry.get("name").and_then(Value::as_str) == Some(verb))
    }

    /// The verb names, in the manifest's order.
    pub fn verb_names(&self) -> Vec<&str> {
        self.verbs
            .iter()
            .filter_map(|entry| entry.get("name").and_then(Value::as_str))
            .collect()
    }

    /// The sub-commands of `verb`, in the manifest's order (empty for a verb without sub-commands).
    pub fn subs(&self, verb: &str) -> Vec<&str> {
        self.entry(verb)
            .and_then(|entry| entry.get("subcommands"))
            .and_then(Value::as_object)
            .map(|subs| subs.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// Whether `verb` declares sub-command `sub`.
    pub fn has(&self, verb: &str, sub: &str) -> bool {
        self.subs(verb).contains(&sub)
    }

    /// The leaves declared `effect: read`, each as the words after `fgos`: the pack's name, the verb and, when the
    /// verb has sub-commands, one of them. A leaf without `effect` counts as `write`.
    pub fn read_leaves(&self) -> Vec<Vec<String>> {
        let reads = |node: &Value| node.get("effect").and_then(Value::as_str) == Some("read");
        let mut leaves = Vec::new();
        for entry in &self.verbs {
            let Some(verb) = entry.get("name").and_then(Value::as_str) else {
                continue;
            };
            let words = [self.name.clone(), verb.to_owned()];
            match entry.get("subcommands").and_then(Value::as_object) {
                Some(subs) => {
                    leaves.extend(subs.iter().filter(|(_, node)| reads(node)).map(|(sub, _)| {
                        let mut leaf = words.to_vec();
                        leaf.push(sub.clone());
                        leaf
                    }))
                }
                None if reads(entry) => leaves.push(words.to_vec()),
                None => {}
            }
        }
        leaves
    }

    /// The flags `verb sub` accepts: the global ones, then every parameter the sub-command (or, with `sub` `None`,
    /// the verb) declares, in the manifest's order.
    pub fn flags(&self, verb: &str, sub: Option<&str>) -> Vec<String> {
        let entry = self.entry(verb);
        let params = match sub {
            Some(sub) => entry
                .and_then(|entry| entry.get("subcommands"))
                .and_then(|subs| subs.get(sub)),
            None => entry,
        }
        .and_then(|node| node.get("parameters"))
        .and_then(|params| params.get("properties"))
        .and_then(Value::as_object);
        let positional: Vec<&str> = match sub {
            Some(_) => Vec::new(),
            None => vec!["sub"],
        };
        GLOBAL_FLAGS
            .iter()
            .map(|flag| (*flag).to_owned())
            .chain(
                params
                    .into_iter()
                    .flat_map(|props| props.keys())
                    .filter(|key| !positional.contains(&key.as_str()))
                    .cloned(),
            )
            .collect()
    }
}
