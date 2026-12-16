//! The plan lint: a read-only check of a plan's own text against the planning-capability doctrine
//! (`core/skills/_shared/planning-capability-awareness.md`). Text in, units and findings out; nothing is read from
//! the machine but through [`LintHost`], and nothing is written.
//!
//! Two shapes are read. A plan (`plan.md`, any other markdown) carries `- unit: ... / capability: <name>` blocks and
//! a `## Product Gates` table (`docs/how-to/author-a-plan-loop-track.md`); each is checked for a capability line, its
//! canonical shape, a hedge, a duplicate and a plan-time pin. A phase file carries YAML unit blocks (under a
//! `## Units` heading when it has one), each validated as a Unit, then checked across units for a duplicate id, a
//! dependency cycle and overlapping writes between units no dependency orders. A fenced code block is example text
//! in both and is never read; a heading ends whatever block or table is open.
//!
//! Every finding carries `severity: hard|warn`; a hard one makes the answer not `ok`. With a cell id the answer is
//! scoped to the units whose id (a plan unit's first word, a gates row's cell) is that id, and refuses with
//! `capability.undeclared` when none is.

use crate::hosts::CrateUnitHost;
use crate::unit::validate_unit;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap, HashSet};

/// What the lint asks of the machine and the runner config.
pub trait LintHost {
    /// Whether a capability is a tool ability whose tool is not present.
    fn unserved(&self, capability: &str) -> bool;
    /// Whether a pattern name is one a unit may run under: shipped or configured, and not reserved.
    fn known_pattern(&self, name: &str) -> bool;
}

/// The answer: `ok` when no finding is hard.
#[derive(Debug, Clone, PartialEq)]
pub struct LintReport {
    pub ok: bool,
    pub units: Vec<Value>,
    pub findings: Vec<Value>,
}

impl LintReport {
    pub fn to_json(&self) -> Value {
        json!({ "ok": self.ok, "units": self.units, "findings": self.findings })
    }
}

/// The plan-time pins of a unit block: a plan never names its executor; execution-time decide does.
const PIN_KEYS: [&str; 7] = [
    "executor",
    "provider",
    "model",
    "tier",
    "prefer",
    "invocation",
    "actors",
];
/// The fields a YAML unit block may not carry (the pins and `overrides`).
const DISALLOWED_UNIT_FIELDS: [&str; 8] = [
    "executor",
    "provider",
    "model",
    "tier",
    "invocation",
    "actors",
    "prefer",
    "overrides",
];

// ---- line shapes ---------------------------------------------------------------------------------------------

/// ECMAScript whitespace (`\s` and `trim`), which the plan text was always read with.
fn space(c: char) -> bool {
    matches!(c, '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{00a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn trim(text: &str) -> &str {
    text.trim_matches(space)
}

fn skip_space(text: &str) -> &str {
    text.trim_start_matches(space)
}

/// `rest` after at least one whitespace character, else `None`.
fn after_some_space(text: &str) -> Option<&str> {
    let rest = skip_space(text);
    (rest.len() < text.len()).then_some(rest)
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// The value of a `- unit: <value>` line.
fn unit_line(line: &str) -> Option<&str> {
    let rest = skip_space(line.strip_prefix('-')?).strip_prefix("unit:")?;
    (!rest.is_empty()).then(|| trim(rest))
}

/// The value of an indented `capability: <value>` line.
fn capability_line(line: &str) -> Option<&str> {
    let rest = after_some_space(line)?.strip_prefix("capability:")?;
    (!rest.is_empty()).then(|| trim(rest))
}

/// The pin key of an indented `<pin>: <value>` line (a list bullet before it allowed), as written.
fn pin_line(line: &str) -> Option<&str> {
    let rest = after_some_space(line)?;
    let bulleted = rest.strip_prefix(['-', '*']).and_then(after_some_space);
    [bulleted, Some(rest)]
        .into_iter()
        .flatten()
        .find_map(|text| {
            PIN_KEYS.iter().find_map(|key| {
                let after = skip_space(strip_prefix_ignore_case(text, key)?);
                let value = skip_space(after.strip_prefix(':')?);
                value
                    .starts_with(|c: char| !space(c))
                    .then(|| &text[..key.len()])
            })
        })
}

/// Whether a capability is the hedge marker `unresolved` (a word, not a prefix of one).
fn is_unresolved(text: &str) -> bool {
    strip_prefix_ignore_case(text, "unresolved").is_some_and(|rest| {
        !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    })
}

/// An ATX heading: one to six `#`, then whitespace or the end of the line.
fn is_heading(line: &str) -> bool {
    let hashes = line.len() - line.trim_start_matches('#').len();
    (1..=6).contains(&hashes) && line[hashes..].chars().next().is_none_or(space)
}

/// A `## Units` heading (two or more `#`).
fn is_units_heading(line: &str) -> bool {
    let rest = line.trim_start_matches('#');
    if line.len() - rest.len() < 2 {
        return false;
    }
    after_some_space(rest)
        .and_then(|rest| strip_prefix_ignore_case(rest, "units"))
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}

/// A fence delimiter: its marker character, the run's length and what follows it.
fn fence_line(line: &str) -> Option<(char, usize, &str)> {
    let rest = skip_space(line);
    let marker = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let run = rest.len() - rest.trim_start_matches(marker).len();
    (run >= 3).then(|| (marker, run, &rest[run..]))
}

/// Tracks fenced code blocks, CommonMark's way: a fence closes only on a run of its own character at least as long
/// with nothing after it, and a backtick opener whose info string holds a backtick is not a fence.
#[derive(Default)]
struct Fences {
    open: Option<(char, usize)>,
}

enum FenceStep {
    /// The line is a delimiter, or lies inside a block: it is not plan content.
    Inert { opened: bool },
    /// The line is plan content.
    Content,
}

impl Fences {
    fn step(&mut self, line: &str) -> FenceStep {
        if let Some((marker, run, rest)) = fence_line(line) {
            if let Some((open_marker, open_run)) = self.open {
                if marker == open_marker && run >= open_run && trim(rest).is_empty() {
                    self.open = None;
                }
                return FenceStep::Inert { opened: false };
            }
            if !(marker == '`' && rest.contains('`')) {
                self.open = Some((marker, run));
                return FenceStep::Inert { opened: true };
            }
        }
        if self.open.is_some() {
            FenceStep::Inert { opened: false }
        } else {
            FenceStep::Content
        }
    }
}

/// A line split as the plan text is: on `\n`, a trailing `\r` dropped.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

fn finding(
    line: Option<usize>,
    unit: Option<&str>,
    source: Option<&str>,
    severity: &str,
    code: &str,
    message: String,
) -> Value {
    json!({ "line": line, "unit": unit, "source": source, "severity": severity, "code": code, "message": message })
}

fn report(units: Vec<Value>, findings: Vec<Value>) -> LintReport {
    let ok = !findings.iter().any(|f| f["severity"] == "hard");
    LintReport {
        ok,
        units,
        findings,
    }
}

/// The first whitespace-separated word of a label.
fn first_token(label: &str) -> &str {
    let label = trim(label);
    label.split(space).next().unwrap_or(label)
}

fn matches_cell(entry: &Value, cell: &str) -> bool {
    match entry.get("unit").and_then(Value::as_str) {
        None => false,
        Some(unit) if entry["source"] == "product-gates" => unit == cell,
        Some(unit) => first_token(unit) == cell,
    }
}

/// The answer scoped to one cell id; nothing scoped is a hard `capability.undeclared`.
fn scoped(full: LintReport, cell: Option<&str>, nothing: &str) -> LintReport {
    let Some(cell) = cell else { return full };
    let units: Vec<Value> = full
        .units
        .into_iter()
        .filter(|u| matches_cell(u, cell))
        .collect();
    let mut findings: Vec<Value> = full
        .findings
        .into_iter()
        .filter(|f| matches_cell(f, cell))
        .collect();
    if units.is_empty() {
        findings.push(finding(
            None,
            None,
            None,
            "hard",
            "capability.undeclared",
            format!("--cell \"{cell}\" matches no {nothing}"),
        ));
    }
    report(units, findings)
}

// ---- a plan --------------------------------------------------------------------------------------------------

fn table_row(line: &str) -> Option<Vec<&str>> {
    let inner = trim(line).strip_prefix('|')?.strip_suffix('|')?;
    Some(inner.split('|').map(trim).collect())
}

/// A gates data row: phase, cell, capability, and the Exit cell, whose prose may hold a `|` of its own.
fn gates_row(line: &str) -> Option<[String; 4]> {
    let inner = trim(line).strip_prefix('|')?.strip_suffix('|')?;
    let mut parts = inner.splitn(4, '|');
    let (phase, cell, capability, exit) =
        (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    Some([phase, cell, capability, exit].map(|p| trim(p).to_string()))
}

fn is_gates_header(cells: &[&str]) -> bool {
    let names = ["phase", "cell", "capability", "exit"];
    cells.len() == 4
        && cells
            .iter()
            .zip(names)
            .all(|(c, n)| c.eq_ignore_ascii_case(n))
}

fn is_separator(cells: &[&str]) -> bool {
    cells.len() == 4
        && cells.iter().all(|cell| {
            let inner = cell.strip_prefix(':').unwrap_or(cell);
            let inner = inner.strip_suffix(':').unwrap_or(inner);
            !inner.is_empty() && inner.chars().all(|c| c == '-')
        })
}

/// A Capability or Cell value written in backticks is markdown styling, not part of the value.
fn strip_backticks(text: &str) -> &str {
    let text = trim(text);
    match text.strip_prefix('`').and_then(|t| t.strip_suffix('`')) {
        Some(inner) if text.len() >= 2 => trim(inner),
        _ => text,
    }
}

fn is_name(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A generic `name` or a domain-scoped `domain:name`.
fn is_canonical(text: &str) -> bool {
    match text.split_once(':') {
        Some((domain, name)) => is_name(domain) && is_name(name),
        None => is_name(text),
    }
}

/// The capability without a trailing parenthetical.
fn without_parenthetical(text: &str) -> &str {
    let end = text.trim_end_matches(space);
    match (end.ends_with(')'), end.find('(')) {
        (true, Some(open)) => trim(&end[..open]),
        _ => trim(text),
    }
}

/// A finding whose tool ability is asked of the host once the scan is done.
enum Pending {
    Done(Value),
    Tool {
        ability: String,
        line: usize,
        unit: String,
        source: &'static str,
    },
}

struct PlanScan {
    units: Vec<Value>,
    findings: Vec<Pending>,
}

struct OpenUnit {
    unit: String,
    line: usize,
    capability: Option<(String, usize)>,
    pins: Vec<(String, usize)>,
}

impl PlanScan {
    fn push(&mut self, value: Value) {
        self.findings.push(Pending::Done(value));
    }

    fn evaluate(&mut self, raw: &str, line: usize, unit: &str, source: &'static str) {
        let text = strip_backticks(raw);
        if is_unresolved(text) {
            self.push(finding(
                Some(line),
                Some(unit),
                Some(source),
                "warn",
                "capability.unresolved",
                format!("unit \"{unit}\" capability is unresolved -- resolve before merge"),
            ));
            return;
        }
        if text.contains('(') {
            self.push(finding(
                Some(line),
                Some(unit),
                Some(source),
                "hard",
                "capability.hedged",
                format!("unit \"{unit}\" capability \"{text}\" hedges with a parenthetical -- only \"unresolved (...)\" may use one"),
            ));
        }
        let bare = without_parenthetical(text);
        if is_canonical(bare) {
            self.findings.push(Pending::Tool {
                ability: bare.to_string(),
                line,
                unit: unit.to_string(),
                source,
            });
        } else {
            self.push(finding(
                Some(line),
                Some(unit),
                Some(source),
                "hard",
                "capability.invalid-shape",
                format!("capability \"{bare}\" is not a valid canonical shape (generic \"name\" or domain-scoped \"domain:name\")"),
            ));
        }
    }

    fn close(&mut self, open: Option<OpenUnit>) {
        let Some(open) = open else { return };
        self.units.push(json!({
            "unit": open.unit,
            "capability": open.capability.as_ref().map(|(c, _)| c),
            "line": open.line,
            "source": "unit-block",
        }));
        match &open.capability {
            None => self.push(finding(
                Some(open.line),
                Some(&open.unit),
                Some("unit-block"),
                "hard",
                "capability.missing",
                format!("unit \"{}\" has no \"capability:\" line", open.unit),
            )),
            Some((capability, line)) => self.evaluate(capability, *line, &open.unit, "unit-block"),
        }
        for (key, line) in &open.pins {
            self.push(finding(
                Some(*line),
                Some(&open.unit),
                Some("unit-block"),
                "hard",
                "capability.pinned",
                format!("unit \"{}\" pins \"{key}\" -- a plan never pins executor/provider/model/tier/prefer/invocation/actors; that is execution-time decide's job", open.unit),
            ));
        }
    }
}

#[derive(PartialEq)]
enum Table {
    None,
    AwaitingSeparator,
    Active,
}

/// Lints a plan's text: its `- unit:` blocks and its Product Gates rows.
pub fn lint_plan(text: &str, cell: Option<&str>, host: &dyn LintHost) -> LintReport {
    let mut scan = PlanScan {
        units: Vec::new(),
        findings: Vec::new(),
    };
    let mut open: Option<OpenUnit> = None;
    let mut table = Table::None;
    let mut fences = Fences::default();

    for (index, line) in lines(text).enumerate() {
        let number = index + 1;
        if let FenceStep::Inert { .. } = fences.step(line) {
            continue;
        }
        if is_heading(line) {
            scan.close(open.take());
            table = Table::None;
            continue;
        }
        if let Some(cells) = table_row(line) {
            match table {
                Table::None if is_gates_header(&cells) => {
                    table = Table::AwaitingSeparator;
                    continue;
                }
                Table::AwaitingSeparator => {
                    table = if is_separator(&cells) {
                        Table::Active
                    } else {
                        Table::None
                    };
                    continue;
                }
                Table::Active => {
                    let Some([phase, cell_name, capability, _]) = gates_row(line) else {
                        table = Table::None;
                        continue;
                    };
                    let unit = strip_backticks(&cell_name).to_string();
                    scan.units.push(json!({
                        "unit": unit,
                        "capability": (!capability.is_empty()).then_some(&capability),
                        "line": number,
                        "source": "product-gates",
                        "phase": phase,
                    }));
                    if capability.is_empty() {
                        scan.push(finding(
                            Some(number),
                            Some(&unit),
                            Some("product-gates"),
                            "hard",
                            "capability.missing",
                            format!(
                                "Product Gates row for cell \"{unit}\" has no Capability value"
                            ),
                        ));
                    } else {
                        scan.evaluate(&capability, number, &unit, "product-gates");
                    }
                    continue;
                }
                Table::None => {}
            }
            // A pipe-shaped line outside an active table is no unit, capability or pin line either.
        } else {
            table = Table::None;
        }

        if let Some(unit) = unit_line(line) {
            scan.close(open.take());
            open = Some(OpenUnit {
                unit: unit.to_string(),
                line: number,
                capability: None,
                pins: Vec::new(),
            });
            continue;
        }
        let Some(current) = open.as_mut() else {
            continue;
        };
        if let Some(capability) = capability_line(line) {
            if let Some((_, first)) = &current.capability {
                let message = format!("unit \"{}\" declares \"capability:\" twice (first at line {first}) -- remove the duplicate", current.unit);
                let unit = current.unit.clone();
                scan.push(finding(
                    Some(number),
                    Some(&unit),
                    Some("unit-block"),
                    "hard",
                    "capability.duplicate",
                    message,
                ));
            } else {
                current.capability = Some((capability.to_string(), number));
            }
            continue;
        }
        if let Some(key) = pin_line(line) {
            current.pins.push((key.to_string(), number));
        }
    }
    scan.close(open.take());

    let findings = scan
        .findings
        .into_iter()
        .filter_map(|pending| match pending {
            Pending::Done(value) => Some(value),
            Pending::Tool {
                ability,
                line,
                unit,
                source,
            } => host.unserved(&ability).then(|| finding(
                Some(line),
                Some(&unit),
                Some(source),
                "hard",
                "capability.tool-unserved",
                format!("capability \"{ability}\" is a tool ability whose tool is not present -- install the tool its kind: tool executor names, or mark the unit \"unresolved\""),
            )),
        })
        .collect();
    scoped(
        report(scan.units, findings),
        cell,
        "unit block or Product Gates row",
    )
}

// ---- a phase file --------------------------------------------------------------------------------------------

struct Block {
    start: usize,
    lines: Vec<String>,
}

/// The YAML unit blocks of a phase file: under its `## Units` headings when it has one, else anywhere.
fn unit_blocks(text: &str) -> Vec<Block> {
    let all: Vec<&str> = lines(text).collect();
    let mut fences = Fences::default();
    let explicit = all
        .iter()
        .any(|line| matches!(fences.step(line), FenceStep::Content) && is_units_heading(line));

    let mut fences = Fences::default();
    let mut in_units = !explicit;
    let mut blocks = Vec::new();
    let mut current: Option<Block> = None;
    for (index, line) in all.iter().enumerate() {
        match fences.step(line) {
            FenceStep::Inert { opened } => {
                if opened {
                    blocks.extend(current.take());
                }
                continue;
            }
            FenceStep::Content => {}
        }
        if explicit && is_units_heading(line) {
            blocks.extend(current.take());
            in_units = true;
            continue;
        }
        if is_heading(line) && (in_units || !explicit) {
            blocks.extend(current.take());
            if explicit {
                in_units = false;
            }
            continue;
        }
        if !in_units {
            continue;
        }
        if unit_line(line).is_some() {
            blocks.extend(current.take());
            current = Some(Block {
                start: index + 1,
                lines: vec![line.to_string()],
            });
            continue;
        }
        if let Some(block) = current.as_mut() {
            if line.is_empty() || line.starts_with(space) {
                block.lines.push(line.to_string());
            } else {
                blocks.extend(current.take());
            }
        }
    }
    blocks.extend(current);
    blocks
}

fn parse_block(text: &str) -> Result<Value, String> {
    fgos_yaml_doc::parse(text.as_bytes(), fgos_yaml_doc::Profile::Tool, "unit block")
        .map(|document| document.value().to_json())
        .map_err(|refusal| refusal.to_string())
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn list_of<'a>(value: &'a Value, key: &str) -> Vec<&'a str> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Lints a phase file's YAML unit blocks. Fails only when a unit's writes cannot be read as write scopes.
pub fn lint_phase(
    text: &str,
    cell: Option<&str>,
    host: &dyn LintHost,
) -> Result<LintReport, String> {
    let mut units: Vec<Value> = Vec::new();
    let mut findings: Vec<Value> = Vec::new();
    let unit_finding =
        |line: usize, unit: Option<&str>, severity: &str, code: &str, message: String| {
            finding(
                Some(line),
                unit,
                Some("unit-block"),
                severity,
                code,
                message,
            )
        };

    for block in unit_blocks(text) {
        let parsed = match parse_block(&block.lines.join("\n")) {
            Ok(parsed) => parsed,
            Err(message) => {
                findings.push(unit_finding(
                    block.start,
                    None,
                    "hard",
                    "unit.syntax-error",
                    format!("failed to parse YAML unit block: {message}"),
                ));
                continue;
            }
        };
        let raw = match parsed {
            Value::Array(items) => items.into_iter().next().unwrap_or(Value::Null),
            other => other,
        };
        let Value::Object(mut raw) = raw else {
            findings.push(unit_finding(
                block.start,
                None,
                "hard",
                "unit.invalid",
                "unit block must be an object".to_string(),
            ));
            continue;
        };
        let id_value = match raw.get("id") {
            Some(Value::Null) | None => raw.get("unit"),
            some => some,
        };
        let id = id_value
            .and_then(Value::as_str)
            .map(|id| trim(id).to_string());

        for field in DISALLOWED_UNIT_FIELDS {
            let Some(key) = raw.keys().find(|k| k.eq_ignore_ascii_case(field)).cloned() else {
                continue;
            };
            let offset = block
                .lines
                .iter()
                .position(|line| {
                    let rest = skip_space(line);
                    let rest = rest
                        .strip_prefix(['-', '*'])
                        .and_then(after_some_space)
                        .and_then(|r| strip_prefix_ignore_case(r, &key))
                        .or_else(|| strip_prefix_ignore_case(rest, &key));
                    rest.is_some_and(|r| skip_space(r).starts_with(':'))
                })
                .unwrap_or(0);
            findings.push(unit_finding(
                block.start + offset,
                id.as_deref(),
                "hard",
                "capability.pinned",
                format!("unit \"{}\" pins \"{key}\" -- a plan never pins executor/provider/model/tier/prefer/invocation/actors/overrides; that is execution-time decide's job", id.as_deref().unwrap_or("null")),
            ));
            raw.remove(&key);
        }

        raw.insert(
            "id".to_string(),
            id.clone().map_or(Value::Null, Value::String),
        );
        raw.remove("unit");
        match validate_unit(&Value::Object(raw), &CrateUnitHost) {
            Ok(unit) => {
                let mut json = unit.to_json();
                if let Value::Object(map) = &mut json {
                    let unit_id = map.get("id").cloned().unwrap_or(Value::Null);
                    map.insert("unit".to_string(), unit_id);
                    map.insert("line".to_string(), json!(block.start));
                    map.insert("source".to_string(), json!("unit-block"));
                }
                units.push(json);
            }
            Err(refusal) => findings.push(unit_finding(
                block.start,
                id.as_deref(),
                "hard",
                "unit.invalid",
                refusal.message,
            )),
        }
    }

    let id_of = |u: &Value| str_of(u, "id").unwrap_or_default().to_string();
    let line_of = |u: &Value| u["line"].as_u64().unwrap_or(0) as usize;

    let mut seen: HashMap<String, usize> = HashMap::new();
    for unit in &units {
        let id = id_of(unit);
        if let Some(first) = seen.get(&id) {
            findings.push(unit_finding(
                line_of(unit),
                Some(&id),
                "hard",
                "unit.duplicate-id",
                format!("duplicate unit id \"{id}\" in phase (first declared at line {first})"),
            ));
        } else {
            seen.insert(id, line_of(unit));
        }
    }

    // The last unit of an id stands for it, as a map over the units would.
    let by_id: HashMap<String, &Value> = units.iter().map(|u| (id_of(u), u)).collect();
    findings.extend(cycles(&units, &by_id));

    let reachable: Vec<HashSet<String>> = units
        .iter()
        .map(|unit| {
            let mut set = HashSet::new();
            let mut queue: Vec<String> = list_of(unit, "dependsOn")
                .into_iter()
                .map(String::from)
                .collect();
            while let Some(dep) = queue.pop() {
                if set.insert(dep.clone()) {
                    if let Some(next) = by_id.get(&dep) {
                        queue.extend(
                            list_of(next, "dependsOn")
                                .into_iter()
                                .filter(|d| !set.contains(*d))
                                .map(String::from),
                        );
                    }
                }
            }
            set
        })
        .collect();
    for i in 0..units.len() {
        for j in i + 1..units.len() {
            let (a, b) = (&units[i], &units[j]);
            let (a_id, b_id) = (id_of(a), id_of(b));
            if reachable[i].contains(&b_id) || reachable[j].contains(&a_id) {
                continue;
            }
            'pairs: for wa in list_of(a, "writes") {
                for wb in list_of(b, "writes") {
                    let overlap =
                        fgos_write_scope::scopes_overlap(&[wa.to_string()], &[wb.to_string()])
                            .map_err(|e| {
                                format!("write scope \"{wa}\" or \"{wb}\" cannot be read: {e:?}")
                            })?;
                    if overlap {
                        findings.push(unit_finding(
                            line_of(b),
                            Some(&b_id),
                            "hard",
                            "unit.writes-collision",
                            format!("units \"{a_id}\" and \"{b_id}\" have overlapping writes (\"{wa}\" and \"{wb}\") without a dependency between them"),
                        ));
                        break 'pairs;
                    }
                }
            }
        }
    }

    for unit in &units {
        let id = id_of(unit);
        if let Some(capability) = str_of(unit, "capability").filter(|c| !c.is_empty()) {
            if is_unresolved(capability) {
                findings.push(unit_finding(
                    line_of(unit),
                    Some(&id),
                    "warn",
                    "capability.unresolved",
                    format!("unit \"{id}\" capability is unresolved -- resolve before merge"),
                ));
            } else if host.unserved(capability) {
                findings.push(unit_finding(
                    line_of(unit),
                    Some(&id),
                    "warn",
                    "capability.tool-unserved",
                    format!("unit \"{id}\" capability \"{capability}\" is a tool ability whose tool is not present"),
                ));
            }
        }
        if let Some(pattern) = str_of(unit, "pattern").filter(|p| !p.is_empty()) {
            if !host.known_pattern(pattern) {
                findings.push(unit_finding(
                    line_of(unit),
                    Some(&id),
                    "warn",
                    "pattern.unknown",
                    format!("unit \"{id}\" specifies unknown pattern \"{pattern}\""),
                ));
            }
        }
    }

    Ok(scoped(report(units, findings), cell, "unit block"))
}

/// One finding per dependency cycle among the units, found depth first in unit order.
fn cycles(units: &[Value], by_id: &HashMap<String, &Value>) -> Vec<Value> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Open,
        Done,
    }
    struct Walk<'a> {
        by_id: &'a HashMap<String, &'a Value>,
        marks: HashMap<String, Mark>,
        reported: BTreeSet<Vec<String>>,
        found: Vec<(usize, String, Vec<String>)>,
    }
    impl Walk<'_> {
        fn visit(&mut self, id: &str, path: &mut Vec<String>) {
            self.marks.insert(id.to_string(), Mark::Open);
            if let Some(unit) = self.by_id.get(id).copied() {
                for dep in list_of(unit, "dependsOn") {
                    if !self.by_id.contains_key(dep) {
                        continue;
                    }
                    match self.marks.get(dep) {
                        Some(Mark::Open) => {
                            let start = path.iter().position(|p| p == dep).unwrap_or(path.len());
                            let mut cycle: Vec<String> = path[start..].to_vec();
                            cycle.push(dep.to_string());
                            let mut key = cycle.clone();
                            key.sort();
                            if self.reported.insert(key) {
                                let line = unit["line"].as_u64().unwrap_or(0) as usize;
                                let unit_id = str_of(unit, "id").unwrap_or_default().to_string();
                                self.found.push((line, unit_id, cycle));
                            }
                        }
                        Some(Mark::Done) => {}
                        None => {
                            path.push(dep.to_string());
                            self.visit(dep, path);
                            path.pop();
                        }
                    }
                }
            }
            self.marks.insert(id.to_string(), Mark::Done);
        }
    }
    let mut walk = Walk {
        by_id,
        marks: HashMap::new(),
        reported: BTreeSet::new(),
        found: Vec::new(),
    };
    for unit in units {
        let id = str_of(unit, "id").unwrap_or_default();
        if !walk.marks.contains_key(id) {
            walk.visit(id, &mut vec![id.to_string()]);
        }
    }
    walk.found
        .into_iter()
        .map(|(line, id, cycle)| {
            finding(
                Some(line),
                Some(&id),
                Some("unit-block"),
                "hard",
                "unit.dependency-cycle",
                format!(
                    "dependency cycle detected among units: {}",
                    cycle.join(" -> ")
                ),
            )
        })
        .collect()
}

/// The catalog description of each unit's capability, added to the unit as `description` (null when none).
pub fn with_descriptions(units: &[Value], runner: &Value) -> Vec<Value> {
    units
        .iter()
        .map(|unit| {
            let mut unit = unit.clone();
            let description = unit
                .get("capability")
                .and_then(Value::as_str)
                .and_then(|c| crate::seat_resolver::capability::description_of(runner, c))
                .cloned()
                .unwrap_or(Value::Null);
            if let Value::Object(map) = &mut unit {
                map.insert("description".to_string(), description);
            }
            unit
        })
        .collect()
}

/// The readable report: each unit beside its capability and that capability's description, then the findings.
pub fn render(path: &str, ok: bool, units: &[Value], findings: &[Value]) -> String {
    let mut out = vec![
        format!("fgos plan-lint: {path}"),
        if ok {
            "OK -- no hard findings"
        } else {
            "FAILED -- hard findings present"
        }
        .to_string(),
        String::new(),
    ];
    for unit in units {
        let capability = str_of(unit, "capability").unwrap_or("(none)");
        let description = match unit.get("description") {
            Some(Value::String(text)) if !text.is_empty() => format!(" -- {text}"),
            Some(Value::Null) | None => String::new(),
            Some(Value::String(_)) => String::new(),
            Some(other) => format!(" -- {other}"),
        };
        out.push(format!(
            "[{}] {} :: {capability}{description}",
            str_of(unit, "source").unwrap_or_default(),
            str_of(unit, "unit").unwrap_or_default()
        ));
    }
    if !findings.is_empty() {
        out.push(String::new());
        out.push("Findings:".to_string());
        for f in findings {
            let line = f
                .get("line")
                .and_then(Value::as_u64)
                .map_or("-".to_string(), |l| l.to_string());
            out.push(format!(
                "  {} {} (line {line}): {}",
                str_of(f, "severity").unwrap_or_default().to_uppercase(),
                str_of(f, "code").unwrap_or_default(),
                str_of(f, "message").unwrap_or_default()
            ));
        }
    }
    format!("{}\n", out.join("\n"))
}
