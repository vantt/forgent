//! The head permission table: which `fgos` argv a head persona may run, ask the owner about, or never run.
//!
//! The table is data (`packages/session-host/contracts/head-permissions.v1.json`), compiled in and read only here.
//! The run supervisor resolves the caller's persona from its digest-protected envelope and asks [`decide`]; the
//! sandbox cannot change the answer. Personas inherit (`head < supervisor < secretary`; lead, planner and shaper are
//! `head` plus their own rows). The longest matching prefix wins and the strictest decision wins a tie. When the
//! persona has no matching row, a read of the table's `closedReads` is refused, any other verb declared
//! `effect: read` (command manifest or domain pack) is allowed, and everything else is `ask`. An allowed read the
//! persona has no row for runs in its own cage, never on the host, when no persona has a row for it or the table lists
//! it in `cageReads` ([`runs_in_cage`]). A domain pack adds its own rows and read verbs from its `pack.yaml` through
//! [`install_pack_loader`]; they join the table when it is built and decide like its rows.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde_json::Value;

const TABLE: &str = include_str!("../../contracts/head-permissions.v1.json");
const MANIFEST: &str = include_str!("../../../host-runtime/contracts/command-manifest.json");
const ROUTES: &str = include_str!("../../../host-runtime/contracts/command-routes.json");

/// The reason of the rule [`decide`] makes for a declared read the persona has no row for.
const READ_REASON: &str = "a declared read runs for every head";

/// What a persona's rule says about an argv.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Decision {
    Allow,
    Ask,
    Deny,
}

impl Decision {
    pub fn as_str(self) -> &'static str {
        match self {
            Decision::Allow => "allow",
            Decision::Ask => "ask",
            Decision::Deny => "deny",
        }
    }
}

/// Who runs an allowed verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// The run supervisor execs the host `fgos` with the argv (the forwarder).
    Forward,
    /// A policy verb: the supervisor runs it as a host route child (`internal head-relay` or `internal head-questions`).
    Node,
    /// The run supervisor answers itself (`session bind session`, `session write`, `session save`).
    Native,
}

/// One row of the table, as the persona sees it after inheritance.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub prefix: Vec<String>,
    pub decision: Decision,
    pub policy: Policy,
    /// A rotation successor may use this verb before it holds the role.
    pub read: bool,
    /// Argv the forwarder adds after the caller's own.
    pub append: Vec<String>,
    /// Flags the caller may not pass to this verb.
    pub refuse_flags: Vec<String>,
    /// A flag's allowed values; a flag not named is unrestricted.
    pub args: BTreeMap<String, Vec<String>>,
    /// A flag's largest whole-number value.
    pub limits: BTreeMap<String, u64>,
    /// The argv index of a session target (a role, handle or slot key) the forwarder checks.
    pub target_at: Option<usize>,
    /// Why the row is there when the table made it rather than read it: the deny that stands for a domain pack whose
    /// rows were refused (`pack-rows-invalid: ...`), or the allow of a declared read.
    pub reason: Option<String>,
    /// Set on a domain pack's ticket row (`ticket: {flags}`): the verb outlives the bound of a forwarded verb, so the
    /// supervisor runs it as a ticket in a linked worktree the caller names, and the caller may pass `--worktree` and
    /// these flags (no dashes), each with a value, and nothing else. No compiled row carries it.
    pub ticket: Option<Vec<String>>,
}

/// The cage size of a persona: project paths it may write, whether it binds the mailbox or the peer sessions, and
/// the drafts name of its project-transcripts read (`Some(persona)` when its row says `transcripts: true`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cage {
    pub writes: Vec<String>,
    pub mailbox: bool,
    pub peers: bool,
    pub transcripts: Option<String>,
    /// The linked worktree the persona's row declares for its bound task.
    pub worktree: Option<CageWorktree>,
    /// The seat's shared build target is bound writable.
    pub build_target: bool,
}

/// A persona's declared worktree: `<project>-worktrees/<dir>` on `branch`, both templates over the bound task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CageWorktree {
    pub dir: String,
    pub branch: String,
    /// The head runs inside it and its `writes` are relative to it. Without it the head stays in the project and the
    /// whole worktree is writable.
    pub session: bool,
}

impl CageWorktree {
    /// The directory name and branch for the task whose directory is `task_dir`: `{dir}` is that name, `{slug}` the
    /// name without its leading `YYMMDD-HHMM-`.
    pub fn for_task(&self, task_dir: &str) -> (String, String) {
        let b = task_dir.as_bytes();
        let dated = b.len() > 12
            && b[..6].iter().all(u8::is_ascii_digit)
            && b[6] == b'-'
            && b[7..11].iter().all(u8::is_ascii_digit)
            && b[11] == b'-';
        let slug = if dated { &task_dir[12..] } else { task_dir };
        let fill = |t: &str| t.replace("{dir}", task_dir).replace("{slug}", slug);
        (fill(&self.dir), fill(&self.branch))
    }
}

fn worktree_of(value: &Value) -> Option<CageWorktree> {
    Some(CageWorktree {
        dir: value["dir"].as_str()?.to_owned(),
        branch: value["branch"].as_str()?.to_owned(),
        session: value["session"].as_bool().unwrap_or(false),
    })
}

/// The answer for one argv.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub decision: Decision,
    /// The row that decided; `None` when no row matched and the argv is no declared read (`ask`, or `deny` for a
    /// closed read: `read-not-granted`). A declared read the persona has no row for carries a rule made for it.
    pub rule: Option<Rule>,
}

struct Persona {
    cage: Cage,
    rules: Vec<Rule>,
}

struct Table {
    personas: BTreeMap<String, Persona>,
    refused_flags: Vec<String>,
    protected_config_paths: Vec<String>,
    closed_reads: Vec<Vec<String>>,
    cage_reads: Vec<Vec<String>>,
    /// Every leaf declared `effect: read`, as its words after `fgos`.
    reads: BTreeSet<Vec<String>>,
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

fn rule_of(row: &Value) -> Rule {
    let decision = match row["decision"].as_str() {
        Some("allow") => Decision::Allow,
        Some("deny") => Decision::Deny,
        _ => Decision::Ask,
    };
    let policy = match row["policy"].as_str() {
        Some("node") => Policy::Node,
        Some("native") => Policy::Native,
        _ => Policy::Forward,
    };
    Rule {
        prefix: row["prefix"]
            .as_str()
            .unwrap_or_default()
            .split(' ')
            .filter(|w| !w.is_empty())
            .map(String::from)
            .collect(),
        decision,
        policy,
        read: row["read"].as_bool().unwrap_or(false),
        append: strings(&row["append"]),
        refuse_flags: strings(&row["refuseFlags"]),
        args: row["args"]
            .as_object()
            .map(|flags| flags.iter().map(|(k, v)| (k.clone(), strings(v))).collect())
            .unwrap_or_default(),
        limits: row["limits"]
            .as_object()
            .map(|flags| {
                flags
                    .iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_u64()?)))
                    .collect()
            })
            .unwrap_or_default(),
        target_at: row["targetAt"].as_u64().map(|at| at as usize),
        reason: None,
        ticket: None,
    }
}

/// The head permission rows one domain pack declares in its `pack.yaml`, by persona, and its read verbs.
#[derive(Debug, Clone, PartialEq)]
pub struct PackRows {
    pub pack: String,
    pub rows: BTreeMap<String, Vec<Value>>,
    /// The words of each leaf the pack declares `effect: read`, the pack's name first.
    pub reads: Vec<Vec<String>>,
}

/// Reads the rows of every pack the running release ships: one result per pack, so a failure is pinned to that
/// pack's prefix.
pub type PackLoader = fn() -> Vec<(String, Result<PackRows, String>)>;

static PACK_LOADER: OnceLock<PackLoader> = OnceLock::new();

/// Installs the reader of the packs' rows. The host calls it first thing in `main`, before any route (so the run
/// supervisor's request socket sees the rows too); the table reads it once, the first time it is used. A second call
/// is ignored, and without one the table is the compiled one alone.
pub fn install_pack_loader(loader: PackLoader) {
    let _ = PACK_LOADER.set(loader);
}

/// The first words of the core verbs: every command of the manifest but the lanes the packs are reached through.
fn core_commands() -> BTreeSet<String> {
    let manifest: Value = serde_json::from_str(MANIFEST).expect("the command manifest parses");
    let routes: Value = serde_json::from_str(ROUTES).expect("command-routes.json parses");
    manifest["commands"]
        .as_array()
        .expect("commands is an array")
        .iter()
        .filter_map(|command| command["name"].as_str())
        .filter(|name| routes[*name]["pack"].is_null())
        .map(String::from)
        .collect()
}

/// Whether one prefix equals, extends or is extended by another: a pack row may never stand over a compiled row.
fn prefixes_meet(a: &[String], b: &[String]) -> bool {
    let shorter = a.len().min(b.len());
    a[..shorter] == b[..shorter]
}

/// The rows the packs add, by persona. A pack row is always forwarded. A pack whose rows could not be read, name a
/// persona the table lacks, or stand over a compiled row, or whose read leaves stand over a compiled row or a core
/// verb, adds none of its rows: one denying row over its whole prefix takes their place on the base persona, so every
/// persona inherits the deny. The read leaves of an accepted pack join `reads`.
fn pack_rules(
    raw: &serde_json::Map<String, Value>,
    reads: &mut BTreeSet<Vec<String>>,
) -> BTreeMap<String, Vec<Rule>> {
    let Some(loader) = PACK_LOADER.get() else {
        return BTreeMap::new();
    };
    let compiled: Vec<Rule> = raw
        .values()
        .flat_map(|persona| persona["rules"].as_array().into_iter().flatten())
        .map(rule_of)
        .collect();
    let core_commands = core_commands();
    let mut by_persona: BTreeMap<String, Vec<Rule>> = BTreeMap::new();
    for (pack, loaded) in loader() {
        let accepted = loaded.and_then(|loaded| {
            let mut rules = Vec::new();
            for (persona, rows) in &loaded.rows {
                if !raw.contains_key(persona) {
                    return Err(format!("unknown persona '{persona}'"));
                }
                for row in rows {
                    let rule = Rule {
                        policy: Policy::Forward,
                        ticket: row.get("ticket").map(|ticket| strings(&ticket["flags"])),
                        ..rule_of(row)
                    };
                    if rule.prefix.first() != Some(&pack) || rule.prefix.len() < 2 {
                        return Err(format!(
                            "row '{}' is outside the pack's prefix",
                            rule.prefix.join(" ")
                        ));
                    }
                    if let Some(core) = compiled
                        .iter()
                        .find(|core| prefixes_meet(&core.prefix, &rule.prefix))
                    {
                        return Err(format!(
                            "row '{}' stands over the compiled row '{}'",
                            rule.prefix.join(" "),
                            core.prefix.join(" ")
                        ));
                    }
                    rules.push((persona.clone(), rule));
                }
            }
            let outside = |leaf: &&Vec<String>| leaf.first() != Some(&pack) || leaf.len() < 2;
            if let Some(leaf) = loaded.reads.iter().find(outside) {
                return Err(format!(
                    "read verb '{}' is outside the pack's prefix",
                    leaf.join(" ")
                ));
            }
            for leaf in &loaded.reads {
                if let Some(core) = compiled
                    .iter()
                    .find(|core| prefixes_meet(&core.prefix, leaf))
                {
                    return Err(format!(
                        "read verb '{}' stands over the compiled row '{}'",
                        leaf.join(" "),
                        core.prefix.join(" ")
                    ));
                }
                if let Some(core) = leaf.first().filter(|word| core_commands.contains(*word)) {
                    return Err(format!(
                        "read verb '{}' stands over the core verb '{core}'",
                        leaf.join(" ")
                    ));
                }
            }
            Ok((rules, loaded.reads))
        });
        match accepted {
            Ok((rules, leaves)) => {
                reads.extend(leaves);
                for (persona, rule) in rules {
                    by_persona.entry(persona).or_default().push(rule);
                }
            }
            Err(detail) => by_persona.entry(BASE.to_owned()).or_default().push(Rule {
                prefix: vec![pack.clone()],
                decision: Decision::Deny,
                policy: Policy::Forward,
                read: false,
                append: Vec::new(),
                refuse_flags: Vec::new(),
                args: BTreeMap::new(),
                limits: BTreeMap::new(),
                target_at: None,
                reason: Some(format!("pack-rows-invalid: {pack}: {detail}")),
                ticket: None,
            }),
        }
    }
    by_persona
}

/// The leaves the command manifest declares `effect: read`, each as its words after `fgos`.
fn manifest_reads() -> BTreeSet<Vec<String>> {
    let doc: Value = serde_json::from_str(MANIFEST).expect("the command manifest parses");
    let read = |node: &Value| node["effect"].as_str() == Some("read");
    let mut reads = BTreeSet::new();
    for command in doc["commands"].as_array().expect("commands is an array") {
        let name = command["name"].as_str().unwrap_or_default().to_owned();
        match command["subcommands"].as_object() {
            Some(subs) => reads.extend(
                subs.iter()
                    .filter(|(_, node)| read(node))
                    .map(|(sub, _)| vec![name.clone(), sub.clone()]),
            ),
            None if read(command) => {
                reads.insert(vec![name]);
            }
            None => {}
        }
    }
    reads
}

/// The compiled table. A table that does not parse is a build fault; the contract test keeps it parseable.
fn table() -> &'static Table {
    static LOADED: OnceLock<Table> = OnceLock::new();
    LOADED.get_or_init(|| {
        let doc: Value = serde_json::from_str(TABLE).expect("head-permissions.v1.json parses");
        let raw = doc["personas"].as_object().expect("personas is an object");
        let mut reads = manifest_reads();
        let packs = pack_rules(raw, &mut reads);
        let mut personas = BTreeMap::new();
        for name in raw.keys() {
            // Walk from the root ancestor down so a child's row replaces the inherited row of the same prefix.
            let mut chain = vec![name.as_str()];
            while let Some(parent) = raw[*chain.last().expect("non-empty")]["inherits"].as_str() {
                chain.push(parent);
            }
            let mut rules: Vec<Rule> = Vec::new();
            let mut cage = Cage {
                writes: vec![],
                mailbox: false,
                peers: false,
                transcripts: None,
                worktree: None,
                build_target: false,
            };
            for level in chain.iter().rev() {
                let row = &raw[*level];
                let own = row["rules"].as_array().into_iter().flatten().map(rule_of);
                let from_packs = packs.get(*level).into_iter().flatten().cloned();
                for rule in own.chain(from_packs) {
                    rules.retain(|have| have.prefix != rule.prefix);
                    rules.push(rule);
                }
                cage = Cage {
                    writes: strings(&row["writes"]),
                    mailbox: row["mailbox"].as_bool().unwrap_or(false),
                    peers: row["peers"].as_bool().unwrap_or(false),
                    transcripts: (row["transcripts"].as_bool() == Some(true)).then(|| name.clone()),
                    worktree: worktree_of(&row["worktree"]),
                    build_target: row["buildTarget"].as_bool().unwrap_or(false),
                };
            }
            personas.insert(name.clone(), Persona { cage, rules });
        }
        let listed = |key: &str| -> Vec<Vec<String>> {
            doc[key]
                .as_array()
                .unwrap_or_else(|| panic!("{key} is an array"))
                .iter()
                .map(|row| rule_of(row).prefix)
                .collect()
        };
        Table {
            personas,
            refused_flags: strings(&doc["refusedFlags"]),
            protected_config_paths: strings(&doc["protectedConfigPaths"]),
            closed_reads: listed("closedReads"),
            cage_reads: listed("cageReads"),
            reads,
        }
    })
}

/// Whether `persona` is one the table names.
pub fn knows(persona: &str) -> bool {
    table().personas.contains_key(persona)
}

/// The persona every other one inherits: the rows all heads share. It is the base of the table, not a head a role can name.
const BASE: &str = "head";

/// The persona names a head can hold (the table's personas but its base).
pub fn personas() -> Vec<&'static str> {
    table()
        .personas
        .keys()
        .map(String::as_str)
        .filter(|name| *name != BASE)
        .collect()
}

/// Every persona the compiled table names, its base included: what a pack's row may name. Read from the contract
/// alone, so a pack loader may ask it while the table is still being built.
pub fn compiled_personas() -> Vec<String> {
    let doc: Value = serde_json::from_str(TABLE).expect("head-permissions.v1.json parses");
    doc["personas"]
        .as_object()
        .map(|personas| personas.keys().cloned().collect())
        .unwrap_or_default()
}

/// The table's cage of `persona`; `None` for a persona the table does not name (it holds nothing).
fn cage_of(persona: &str) -> Option<Cage> {
    table().personas.get(persona).map(|p| p.cage.clone())
}

/// Why a head's cage was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CageRefusal {
    /// A lead was named without its plan directory (or with one that is not a single directory name), so it has
    /// nothing to write.
    PlanNotFound(String),
}

impl CageRefusal {
    pub fn code(&self) -> &'static str {
        match self {
            CageRefusal::PlanNotFound(_) => "plan-not-found",
        }
    }
}

impl std::fmt::Display for CageRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CageRefusal::PlanNotFound(why) => write!(f, "{why}"),
        }
    }
}

/// The cage a head of `persona` is launched with: the table's cage, except that a `lead` writes exactly its own plan
/// directory `plans/<plan_dir>` (the table gives it no writes, since the table reads no files) and is refused
/// `plan-not-found` without one. A persona the table does not name holds nothing. `plan_dir` is read only for a lead.
pub fn head_cage(persona: &str, plan_dir: Option<&str>) -> Result<Cage, CageRefusal> {
    let Some(cage) = cage_of(persona) else {
        return Ok(Cage {
            writes: vec![],
            mailbox: false,
            peers: false,
            transcripts: None,
            worktree: None,
            build_target: false,
        });
    };
    if persona != "lead" {
        return Ok(cage);
    }
    match plan_dir {
        Some(dir) if !dir.is_empty() && dir != "." && dir != ".." && !dir.contains(['/', '\\']) => {
            // The plan directory, then whatever the table grants every lead.
            let mut writes = vec![format!("plans/{dir}")];
            writes.extend(cage.writes.iter().cloned());
            Ok(Cage { writes, ..cage })
        }
        _ => Err(CageRefusal::PlanNotFound(format!(
            "head:lead has no plan directory ({plan_dir:?}), so it has nothing to write"
        ))),
    }
}

/// The flags no persona may pass: they change the project root, the cwd or the environment of the call.
pub fn refused_flags() -> &'static [String] {
    &table().refused_flags
}

/// The config key paths `config patch` may never touch through the window: a `*` segment is any one key, and an edit
/// above or below a listed path is refused alike.
pub fn protected_config_paths() -> &'static [String] {
    &table().protected_config_paths
}

/// Whether `word` is a long flag word (`--name`): the window reads the `--name=value` spelling too, which the host's own
/// grammar does not, so a refused or required flag cannot be named in a spelling the table does not see.
pub fn is_long_flag(word: &str) -> bool {
    word.strip_prefix('-')
        .is_some_and(|rest| rest.starts_with('-'))
}

/// Whether the argv word `word` spells the table word `want`: equal, or `want=value` for a long flag word. The one
/// place the window compares an argv word to a flag, for the rows here and the refusals of the forwarder.
pub fn spells(word: &str, want: &str) -> bool {
    word == want
        || (is_long_flag(want)
            && word
                .strip_prefix(want)
                .is_some_and(|rest| rest.starts_with('=')))
}

/// The positional words the host reads from `argv`, read by the host's own argument parser, so a verb word is decided
/// on what the host will run, wherever flags stand.
fn host_positionals(argv: &[String]) -> Vec<String> {
    let tokens: Vec<std::ffi::OsString> = argv.iter().map(std::ffi::OsString::from).collect();
    // Every token is a `String`, so the parser's only refusal (a non-UTF-8 token) cannot occur.
    fgos_host_runtime::cli_args::parse_args(&tokens)
        .map(|parsed| parsed.positional)
        .unwrap_or_default()
}

fn matches(rule: &Rule, argv: &[String], positional: &[String]) -> bool {
    if rule.prefix.is_empty() {
        return false;
    }
    let mut verb = 0;
    for want in &rule.prefix {
        if is_long_flag(want) {
            if !argv.iter().any(|w| spells(w, want)) {
                return false;
            }
        } else {
            if positional.get(verb).map(String::as_str) != Some(want.as_str()) {
                return false;
            }
            verb += 1;
        }
    }
    true
}

/// The declared read `positional` names: the longest leaf of the manifest or of a pack that its leading words spell.
fn read_leaf(positional: &[String]) -> Option<&'static [String]> {
    (1..=positional.len())
        .rev()
        .find_map(|words| table().reads.get(&positional[..words]))
        .map(Vec::as_slice)
}

/// Whether the words after `fgos` name a leaf the command manifest or a pack declares `effect: read`.
pub fn is_declared_read(argv: &[String]) -> bool {
    read_leaf(&host_positionals(argv)).is_some()
}

/// The rule made for a declared read the persona has no row for: it runs the way the row the argv is routed by says,
/// else it is forwarded.
fn read_rule(leaf: &[String], argv: &[String]) -> Rule {
    Rule {
        prefix: leaf.to_vec(),
        decision: Decision::Allow,
        policy: route_of(argv).map_or(Policy::Forward, |row| row.policy),
        read: true,
        append: Vec::new(),
        refuse_flags: Vec::new(),
        args: BTreeMap::new(),
        limits: BTreeMap::new(),
        target_at: None,
        reason: Some(READ_REASON.to_owned()),
        ticket: None,
    }
}

/// A rule's verdict for `argv`: denied when a flag stands before the rule's last verb word.
fn placed(rule: Rule, argv: &[String]) -> Verdict {
    let verb_words = rule.prefix.iter().filter(|w| !is_long_flag(w)).count();
    let flag_first = argv.iter().take(verb_words).any(|w| is_long_flag(w));
    Verdict {
        decision: if flag_first {
            Decision::Deny
        } else {
            rule.decision
        },
        rule: Some(rule),
    }
}

/// The decision for `argv` (the verb words and flags without `fgos`) by `persona`; `None` for an unknown persona.
/// Verb words are the host's positional words. An argv whose winning row has a flag standing before its last verb
/// word is denied: the forwarder and the policy verbs read verb words and targets by argv position.
pub fn decide(persona: &str, argv: &[String]) -> Option<Verdict> {
    let rules = &table().personas.get(persona)?.rules;
    let positional = host_positionals(argv);
    let found: Vec<&Rule> = rules
        .iter()
        .filter(|rule| matches(rule, argv, &positional))
        .collect();
    let longest = found.iter().map(|rule| rule.prefix.len()).max();
    let winner = found
        .into_iter()
        .filter(|rule| Some(rule.prefix.len()) == longest)
        .max_by_key(|rule| rule.decision);
    if let Some(rule) = winner {
        return Some(placed(rule.clone(), argv));
    }
    let closed = table()
        .closed_reads
        .iter()
        .any(|words| positional.starts_with(words));
    let unmatched = |decision| Verdict {
        decision,
        rule: None,
    };
    Some(if closed {
        unmatched(Decision::Deny)
    } else if let Some(leaf) = read_leaf(&positional) {
        placed(read_rule(leaf, argv), argv)
    } else {
        unmatched(Decision::Ask)
    })
}

/// Whether `argv`, allowed to `persona`, runs in the persona's own cage and never on the host: a declared read it has
/// no row for, which either no persona has a row for or the table lists in `cageReads` (it opens a file its caller
/// names, so on the host it would read outside the cage). `false` for an unknown persona.
pub fn runs_in_cage(persona: &str, argv: &[String]) -> bool {
    let unrowed_read = decide(persona, argv).is_some_and(|verdict| {
        verdict.decision == Decision::Allow
            && verdict
                .rule
                .is_some_and(|rule| rule.reason.as_deref() == Some(READ_REASON))
    });
    unrowed_read
        && (route_of(argv).is_none() || {
            let positional = host_positionals(argv);
            table()
                .cage_reads
                .iter()
                .any(|words| positional.starts_with(words))
        })
}

/// The verbs `persona` may run (rows decided `allow`), each as its words joined by a space. A projection of the
/// table for the launch envelope and for tools that list a persona's reach; it decides nothing.
pub fn allowed_verbs(persona: &str) -> Vec<String> {
    table()
        .personas
        .get(persona)
        .map(|p| {
            p.rules
                .iter()
                .filter(|rule| rule.decision == Decision::Allow)
                .map(|rule| rule.prefix.join(" "))
                .collect()
        })
        .unwrap_or_default()
}

/// Every row of every persona as `(persona, row)`, after inheritance: the table read whole, for a client that must
/// know which words reach a request socket without knowing its own persona. It decides nothing.
pub fn rows() -> impl Iterator<Item = (&'static str, &'static Rule)> {
    table()
        .personas
        .iter()
        .flat_map(|(name, p)| p.rules.iter().map(move |rule| (name.as_str(), rule)))
}

/// The row with the longest prefix that matches `argv` over the rows of every persona (the strictest decision wins a
/// tie); `None` when no persona has a row for it. The route a head client takes, before the persona decides.
pub fn route_of(argv: &[String]) -> Option<&'static Rule> {
    let positional = host_positionals(argv);
    rows()
        .map(|(_, rule)| rule)
        .filter(|rule| matches(rule, argv, &positional))
        .max_by_key(|rule| (rule.prefix.len(), rule.decision))
}

/// The persona of a head role (`head:<persona>-<name>`): the longest table persona the role spells, since a persona
/// and a name may both hold hyphens. `None` for a role that is not a head role or names no persona of the table.
pub fn persona_of_role(role: &str) -> Option<&'static str> {
    let rest = role.strip_prefix("head:")?;
    table()
        .personas
        .keys()
        .filter(|persona| persona.as_str() != BASE)
        .filter(|persona| {
            rest.strip_prefix(persona.as_str())
                .is_some_and(|tail| tail.starts_with('-') && tail.len() > 1)
        })
        .max_by_key(|persona| persona.len())
        .map(String::as_str)
}
