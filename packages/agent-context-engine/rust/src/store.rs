//! The store adapter: reads the three rule roots as unit files, asks the search space `rules` which rules are in force
//! and which rule is nearest to a unit, folds the graph findings of that space into ACE refusals, and asks the search
//! space `rows` for the open backlog rows nearest to a new one. Both indexes are views kept by `fgos-semantic-search`
//! under the project's own `.fgos`; this module holds no index path, and nothing is written among the unit files.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fgos_semantic_search::{
    open, open_graph, Ask, Corpus, MirrorFile, Pack, SearchError, Session, SpaceId, SpaceInputs,
    ROWS, ROWS_CLOSED, RULES,
};

use crate::check::{self, Advisory, NearestHit, NearestRules, OwnerRegistry, SearchUnavailable};
use crate::outside::{self, Candidate};
use crate::refusal::{Refusal, RefusalCode};
use crate::rule::RuleFile;
use crate::set::EffectiveSet;
use crate::when_keys::ValueSource;

pub use fgos_semantic_search::EmbedderChoice;

/// The profile of the space `rules`: the three rule roots and their type. A constant of this release; the refusal
/// threshold is not in it (the space declaration is its one source).
const RULE_PROFILE: &str = include_str!("../../pkm/profile.yaml");

/// The pack file the rule profile names: the `rule` type, its roles and its edges.
const RULE_PACKS: &[Pack<'static>] = &[Pack {
    file_name: "ace.yaml",
    text: include_str!("../../pkm/ace.yaml"),
}];

/// How long a caller waits for a space to answer by meaning (a first index embeds every note once). Both spaces
/// index in a thread of the calling process, so the caller is the one that waits.
const READY_BOUND: Duration = Duration::from_secs(180);

/// Hits asked of the search per unit: enough that dropping the unit itself and rules not in force still leaves the
/// candidates the check ranks.
const NEAREST_LIMIT: usize = 12;

/// A limit large enough that the search never cuts the list of open rows.
const NO_LIMIT: usize = 1_000_000;

/// What the store is handed: the project and the embedding model. The project root is the corpus of the rules (its
/// three rule roots) and the place whose `.fgos` holds the index views.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreHome {
    pub project_root: PathBuf,
    /// Where the held outside store (`.fgos/instructions/outside/`) is read from, when it is not under the project
    /// root: a linked worktree the worktree door stripped reads the one its main checkout keeps. `None` is the
    /// project root.
    pub outside_root: Option<PathBuf>,
    /// The folder that holds `<model id>@<commit>/`, the one `fgos doc locate` uses.
    pub model_dir: PathBuf,
    /// [`EmbedderChoice::Model`] in production; the deterministic embedder in tests.
    pub embedder: EmbedderChoice,
}

impl StoreHome {
    fn outside_root(&self) -> &Path {
        self.outside_root.as_deref().unwrap_or(&self.project_root)
    }

    fn inputs<'a>(
        &'a self,
        corpus: Corpus<'a>,
        profile: &'a str,
        packs: &'a [Pack<'a>],
    ) -> SpaceInputs<'a> {
        SpaceInputs {
            project_root: &self.project_root,
            corpus,
            profile,
            packs,
            model_dir: &self.model_dir,
            embedder: self.embedder,
            launcher: None,
            read_lock: None,
        }
    }
}

/// The id of a space this crate owns; the declaration file names both.
fn space(id: &str) -> Result<SpaceId, StoreError> {
    SpaceId::parse(id).map_err(|e| StoreError(e.to_string()))
}

/// The refusal threshold of the space a session asks: the number its declaration carries, and no other.
fn refuse_min(session: &Session) -> Result<f32, StoreError> {
    session.threshold().map(|t| t.value).ok_or_else(|| {
        StoreError(format!(
            "search space {} declares no threshold",
            session.space()
        ))
    })
}

/// A failure of the machinery, as opposed to a refusal of a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StoreError {}

impl From<SearchError> for StoreError {
    fn from(error: SearchError) -> StoreError {
        StoreError(error.to_string())
    }
}

fn unavailable(error: impl std::fmt::Display) -> SearchUnavailable {
    SearchUnavailable(error.to_string())
}

fn unit_invalid(source: &str, message: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::UnitInvalid, message).with_source(source)
}

/// The YAML and the Markdown of a unit file; `None` when the file has no frontmatter block.
fn cut_frontmatter(text: &str) -> Option<(&str, &str)> {
    let rest = text
        .strip_prefix("---\r\n")
        .or_else(|| text.strip_prefix("---\n"))?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']).trim_end() == "---" {
            return Some((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    None
}

fn read_unit(full: &Path, source: &str) -> Result<RuleFile, Refusal> {
    let text = fs::read_to_string(full)
        .map_err(|e| unit_invalid(source, format!("the file cannot be read: {e}")))?;
    let (yaml, body) = cut_frontmatter(&text)
        .ok_or_else(|| unit_invalid(source, "the file has no frontmatter block (--- ... ---)"))?;
    let doc = fgos_yaml_doc::parse(yaml.as_bytes(), fgos_yaml_doc::Profile::Tool, source).map_err(
        |e| {
            unit_invalid(
                source,
                format!("the frontmatter is not valid YAML: rule {}", e.rule),
            )
        },
    )?;
    let frontmatter = doc.to_json().map_err(|e| {
        unit_invalid(
            source,
            format!("the frontmatter cannot be read: rule {}", e.rule),
        )
    })?;
    RuleFile::read(&frontmatter, body, source)
}

fn sorted_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.path().is_dir())
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

/// Collects the `.md` files under `dir`, in path order. A symlink that leaves the repository is refused.
fn scan(
    dir: &Path,
    root: &Path,
    repo: &Path,
    files: &mut Vec<(PathBuf, String)>,
    refusals: &mut Vec<Refusal>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let source = path
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let Ok(real) = fs::canonicalize(&path) else {
            continue;
        };
        if !real.starts_with(repo) {
            refusals.push(unit_invalid(
                &source,
                "the path resolves outside the repository through a symlink",
            ));
            continue;
        }
        if real.is_dir() {
            scan(&path, root, repo, files, refusals);
        } else if real.is_file() && path.extension().is_some_and(|e| e == "md") {
            files.push((path, source));
        }
    }
}

/// Reads every unit file of the three roots. Missing roots are fine; an unknown component or domain directory, a
/// file outside the repository, and any unit that does not read are refusals, all of them returned together.
pub fn read_corpus(
    repo_root: &Path,
    owners: &dyn OwnerRegistry,
) -> Result<Vec<RuleFile>, Vec<Refusal>> {
    let repo = fs::canonicalize(repo_root).map_err(|e| {
        vec![unit_invalid(
            "",
            format!("the repository root cannot be read: {e}"),
        )]
    })?;
    let mut refusals = Vec::new();
    let mut found: Vec<(PathBuf, String)> = Vec::new();
    scan(
        &repo.join("core").join("instructions"),
        &repo,
        &repo,
        &mut found,
        &mut refusals,
    );
    for (group, kind) in [("components", "component"), ("domains", "domain")] {
        for dir in sorted_dirs(&repo.join(group)) {
            let name = dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !owners.is_owner(&name) {
                refusals.push(
                    Refusal::new(
                        RefusalCode::OwnerUnknown,
                        format!("the {kind} directory \"{name}\" is not core or a components/ or domains/ directory"),
                    )
                    .with_source(format!("{group}/{name}")),
                );
                continue;
            }
            scan(
                &dir.join("instructions"),
                &repo,
                &repo,
                &mut found,
                &mut refusals,
            );
        }
    }
    let mut corpus = Vec::new();
    for (path, source) in &found {
        match read_unit(path, source) {
            Ok(file) => corpus.push(file),
            Err(refusal) => refusals.push(refusal),
        }
    }
    if refusals.is_empty() {
        Ok(corpus)
    } else {
        refusals.sort();
        Err(refusals)
    }
}

/// What the index answers for the rules in force on one day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InForce {
    /// Rule ids in force.
    pub ids: BTreeSet<String>,
    /// Notes the index counted: in force, ended, or excluded for a reason.
    pub accounted: usize,
}

/// The search space `rules` opened over the rule roots of one project.
pub struct RuleIndex {
    session: Session,
}

impl RuleIndex {
    /// Opens the space. Every later question checks the index against the files first, so it is never stale.
    ///
    /// `with_search` also opens the search over the rules, indexed by a worker thread of this process, for
    /// [`RuleIndex::nearest`]; without it the index answers the graph questions only and no model is touched.
    pub fn open(home: &StoreHome, with_search: bool) -> Result<RuleIndex, StoreError> {
        let inputs = home.inputs(Corpus::Tree(&home.project_root), RULE_PROFILE, RULE_PACKS);
        let rules = space(RULES)?;
        let session = if with_search {
            open(&rules, &inputs)
        } else {
            open_graph(&rules, &inputs)
        }?;
        Ok(RuleIndex { session })
    }

    /// The cosine at or above which a nearest rule refuses a unit: the threshold the space `rules` declares.
    pub fn refuse_min(&self) -> Result<f32, StoreError> {
        refuse_min(&self.session)
    }

    /// The rules in force on `as_of` (`YYYY-MM-DD`), ids mapped from the index's tree paths through `corpus`.
    pub fn in_force(&self, as_of: &str, corpus: &[RuleFile]) -> Result<InForce, StoreError> {
        let found = self.session.in_force("rule", as_of)?;
        let by_path: BTreeMap<&str, &str> = corpus
            .iter()
            .map(|f| (f.source.as_str(), f.unit.id.as_str()))
            .collect();
        let mut ids = BTreeSet::new();
        for path in &found.paths {
            let id = by_path.get(path.as_str()).ok_or_else(|| {
                StoreError(format!(
                    "the index names a rule file the reader did not find: {path}"
                ))
            })?;
            ids.insert((*id).to_string());
        }
        Ok(InForce {
            ids,
            accounted: found.accounted(),
        })
    }

    /// The rules nearest in meaning to the unit at `source`, best first, with their cosine scores, as ids mapped
    /// from the index's tree paths through `corpus`, a list of `(id, tree path)` pairs. The unit is asked by its
    /// note, not by its text: a text query is rescored for ranking (the best hit comes back as 1.0 and the worst as
    /// 0.0), while a note query keeps the cosine the space's threshold is declared in. Needs the index opened with
    /// search; waits for the meaning index to be ready.
    pub fn nearest(
        &self,
        source: &str,
        corpus: &[(String, String)],
        limit: usize,
    ) -> Result<Vec<NearestHit>, SearchUnavailable> {
        nearest_hits(&self.session, Ask::Note(source), corpus, limit)
    }

    /// The rules nearest in meaning to free text, best first, as [`RuleIndex::nearest`] but asked by text: the hits
    /// are ranked, and their scores are rescored for the ranking, so no threshold applies to them. For text that is
    /// not a note of the index (an outside unit).
    pub fn nearest_to_text(
        &self,
        text: &str,
        corpus: &[(String, String)],
        limit: usize,
    ) -> Result<Vec<NearestHit>, SearchUnavailable> {
        nearest_hits(&self.session, Ask::Text(text), corpus, limit)
    }

    /// The graph findings of the index (rules R3, R9, R12, R15, R16 ...) as refusals, with note paths mapped to
    /// rule ids.
    pub fn validate(&self, corpus: &[RuleFile]) -> Result<Vec<Refusal>, StoreError> {
        let by_path: BTreeMap<&str, &str> = corpus
            .iter()
            .map(|f| (f.source.as_str(), f.unit.id.as_str()))
            .collect();
        let mut out = Vec::new();
        for finding in self.session.findings()? {
            let node = finding.note.as_deref().unwrap_or_default();
            let detail = finding.detail.as_deref().unwrap_or_default();
            let code = match finding.rule.as_str() {
                "R12" => RefusalCode::ReplacementIncomplete,
                "R16" => RefusalCode::IdDuplicate,
                "R3" if detail.starts_with("superseded_by") => RefusalCode::ReplacementIncomplete,
                "R3" => RefusalCode::DependencyNotInForce,
                _ => RefusalCode::UnitInvalid,
            };
            let mut refusal = Refusal::new(code, format!("graph index {}: {detail}", finding.rule));
            if let Some(id) = by_path.get(node) {
                refusal = refusal.with_ids([*id]);
            }
            if !node.is_empty() {
                refusal = refusal.with_source(node);
            }
            out.push(refusal);
        }
        Ok(out)
    }
}

/// Waits for `session` to answer by meaning, asks it, and maps the hits' paths to ids through `corpus`, a list of
/// `(id, path)` pairs; a hit whose path `corpus` does not list is dropped. The index cuts its hits to `limit` before
/// `corpus` filters them, so a caller whose index holds notes outside `corpus` passes a limit that covers them all.
fn nearest_hits(
    session: &Session,
    ask: Ask<'_>,
    corpus: &[(String, String)],
    limit: usize,
) -> Result<Vec<NearestHit>, SearchUnavailable> {
    session.ensure_ready(READY_BOUND).map_err(unavailable)?;
    let by_path: BTreeMap<&str, &str> = corpus
        .iter()
        .map(|(id, path)| (path.as_str(), id.as_str()))
        .collect();
    Ok(session
        .query(ask, limit)
        .map_err(unavailable)?
        .into_iter()
        .filter_map(|hit| {
            Some(NearestHit {
                id: (*by_path.get(hit.path.as_str())?).to_string(),
                score: hit.score,
            })
        })
        .collect())
}

fn store_refusal(error: StoreError) -> Vec<Refusal> {
    vec![Refusal::new(
        RefusalCode::UnitInvalid,
        format!("the rule store failed: {error}"),
    )]
}

/// Which units the nearest-rule search looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nearest<'a> {
    /// None: the structural checks only, no model touched (what `compile` runs).
    Skip,
    /// The units at these repository paths (the pre-commit hook: the staged units).
    Units(&'a [String]),
    /// Every unit (the build).
    All,
}

/// What a check of a repository found.
#[derive(Debug, Clone, PartialEq)]
pub struct Checked {
    pub corpus: Vec<RuleFile>,
    /// Rule ids in force.
    pub in_force: BTreeSet<String>,
    /// Empty when clean.
    pub refusals: Vec<Refusal>,
    /// Candidates below the refusal threshold, printed beside the result and never a refusal.
    pub advisories: Vec<Advisory>,
}

/// Everything the check finds on a repository: the unit files, the index's graph findings, the accounting of the set in
/// force, the composition, and, for the units `nearest` names, the nearest-rule search.
pub fn check_repository(
    home: &StoreHome,
    as_of: &str,
    owners: &dyn OwnerRegistry,
    live: &dyn ValueSource,
    nearest: Nearest,
) -> Result<Checked, Vec<Refusal>> {
    let corpus = read_corpus(&home.project_root, owners)?;
    let with_search = nearest != Nearest::Skip;
    let index = RuleIndex::open(home, with_search).map_err(store_refusal)?;
    let in_force = index.in_force(as_of, &corpus).map_err(store_refusal)?;
    let mut refusals = check::check(&corpus, &in_force.ids, owners, live);
    // The held outside units and their labels: the store verifies, every current label passes the door's checks.
    let successors: BTreeMap<String, String> = corpus
        .iter()
        .filter_map(|f| {
            let next = f.unit.superseded_by.as_ref()?;
            Some((f.unit.id.clone(), next.clone()))
        })
        .collect();
    refusals.extend(outside::check(
        home.outside_root(),
        &in_force.ids,
        &successors,
        live,
    ));
    // A finding of the index the unit check already made is not repeated.
    let known: BTreeSet<(RefusalCode, Vec<String>)> =
        refusals.iter().map(|r| (r.code, r.ids.clone())).collect();
    for finding in index.validate(&corpus).map_err(store_refusal)? {
        if !known.contains(&(finding.code, finding.ids.clone())) {
            refusals.push(finding);
        }
    }
    // The index leaves a rule out of the set in force without a word when it has no valid_from; the counts must add up.
    if in_force.accounted != corpus.len() {
        refusals.push(Refusal::new(
            RefusalCode::UnitInvalid,
            format!(
                "the index accounts for {} of {} rule files: a rule has dropped out of the set in force",
                in_force.accounted,
                corpus.len()
            ),
        ));
    }
    let mut advisories = Vec::new();
    if with_search {
        let changed: Vec<&RuleFile> = match nearest {
            Nearest::Units(listed) => {
                for path in listed {
                    if !corpus.iter().any(|f| &f.source == path) {
                        refusals.push(unit_invalid(
                            path,
                            "the path is not a rule unit of the three unit roots",
                        ));
                    }
                }
                corpus
                    .iter()
                    .filter(|f| listed.contains(&f.source))
                    .collect()
            }
            _ => corpus.iter().collect(),
        };
        let threshold = index.refuse_min().map_err(store_refusal)?;
        let found = check::check_nearest(
            &changed,
            &corpus,
            &in_force.ids,
            threshold,
            &IndexedRules {
                index: &index,
                corpus: corpus
                    .iter()
                    .map(|f| (f.unit.id.clone(), f.source.clone()))
                    .collect(),
            },
        );
        refusals.extend(found.refusals);
        advisories = found.advisories;
    }
    refusals.sort();
    refusals.dedup();
    Ok(Checked {
        corpus,
        in_force: in_force.ids,
        refusals,
        advisories,
    })
}

/// The nearest-rule port over the search of one index.
struct IndexedRules<'a> {
    index: &'a RuleIndex,
    corpus: Vec<(String, String)>,
}

impl NearestRules for IndexedRules<'_> {
    fn nearest(&self, unit: &RuleFile) -> Result<Vec<NearestHit>, SearchUnavailable> {
        self.index
            .nearest(&unit.source, &self.corpus, NEAREST_LIMIT)
    }
}

/// Checks the repository and, when it is clean, compiles the effective set.
pub fn compile_repository(
    home: &StoreHome,
    as_of: &str,
    owners: &dyn OwnerRegistry,
    live: &dyn ValueSource,
) -> Result<EffectiveSet, Vec<Refusal>> {
    let checked = check_repository(home, as_of, owners, live, Nearest::Skip)?;
    if !checked.refusals.is_empty() {
        return Err(checked.refusals);
    }
    let set = check::compile(&checked.corpus, &checked.in_force, owners, live)?;
    let held = outside::rules(home.outside_root()).map_err(|refusal| vec![refusal])?;
    if held.is_empty() {
        return Ok(set);
    }
    // Held units follow the fgOS rules in the order the held store gives (tool folder, then unit).
    let mut rules = set.rules;
    rules.extend(held);
    Ok(EffectiveSet::new(rules))
}

/// The profile of the space `rows`: the backlog rows and their type. The refusal threshold is not in it (the space
/// declaration is its one source).
const ROW_PROFILE: &str = "profile: backlog-rows
format: 1
vault:
  packs: [backlog]
  pack_files: [backlog.yaml]
  writes: proposals
  include: [\"plans/backlog/**\"]
  types:
    - {path: \"plans/backlog/**\", type: row}
";

const ROW_PACKS: &[Pack<'static>] = &[Pack {
    file_name: "backlog.yaml",
    text: "backlog:
  description: Backlog rows of the portfolio.
  node_types:
    row:
      description: One backlog row.
      fields:
        id: {type: text}
        title: {type: text}
        status: {type: text}
",
}];

/// The profile of the space `rows-closed`: closed backlog rows and plan files, handed in under `done/`, and the asked
/// row under `plans/backlog/`. Same node type and pack as `rows`; the threshold is the declaration's.
const ROW_DONE_PROFILE: &str = "profile: backlog-rows-closed
format: 1
vault:
  packs: [backlog]
  pack_files: [backlog.yaml]
  writes: proposals
  include: [\"plans/backlog/**\", \"done/**\"]
  types:
    - {path: \"plans/backlog/**\", type: row}
    - {path: \"done/**\", type: row}
";

/// One open backlog row as the search reads it: its id, its repository path and the bytes of its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowFile {
    pub id: String,
    pub path: String,
    pub text: Vec<u8>,
}

/// The lowest cosine score in the search space `rows` at which a non-refusing open row is offered as advice,
/// measured in `plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md`.
/// It belongs to the space `rows` alone (the rules floor [`check::ADVISORY_MIN`] is not comparable across spaces).
pub const ROW_ADVISE_MIN: f32 = 0.91;

/// What the row search found for one candidate row, with the threshold of the space that scored it.
#[derive(Debug, Clone, PartialEq)]
pub struct RowMatches {
    /// The open rows nearest in meaning to the candidate, best first, with their cosine scores.
    pub hits: Vec<NearestHit>,
    /// The cosine at or above which a hit is the same work: the threshold the space `rows` declares. Scores are
    /// only comparable inside the space that measured them, so no other space's number is ever applied here.
    pub refuse_min: f32,
}

impl RowMatches {
    /// The open row that refuses the candidate as a near duplicate: the best hit at or above [`Self::refuse_min`].
    /// Below it a hit down to [`ROW_ADVISE_MIN`] is only advice and never refuses.
    pub fn duplicate(&self) -> Option<&NearestHit> {
        self.hits
            .iter()
            .filter(|hit| hit.score >= self.refuse_min)
            .max_by(|a, b| a.score.total_cmp(&b.score))
    }

    /// The open rows worth checking before opening a new row: hits with [`ROW_ADVISE_MIN`] `<= score <`
    /// [`Self::refuse_min`], best first, at most [`check::ADVISORY_TOP`].
    pub fn advice(&self) -> Vec<&NearestHit> {
        let mut band: Vec<&NearestHit> = self
            .hits
            .iter()
            .filter(|hit| hit.score >= ROW_ADVISE_MIN && hit.score < self.refuse_min)
            .collect();
        band.sort_by(|a, b| b.score.total_cmp(&a.score));
        band.truncate(check::ADVISORY_TOP);
        band
    }
}

/// The open backlog rows nearest in meaning to the candidate row, with the threshold that judges them.
///
/// The candidate is its repository path and the bytes of its file; `open_rows` are the rows whose status is not `done`
/// or `dropped`, pending ones included, each with its bytes. None of them has to exist in the project tree: they are
/// handed to the space `rows` as its whole corpus (a mirror the space keeps under the project's `.fgos`), so the
/// candidate is asked by its note (a text query is rescored and the threshold would not mean the same) without being
/// written where the project keeps its rows. A closed row and the candidate itself are never returned because they
/// are not listed. A search that cannot run is [`SearchUnavailable`] with its reason.
pub fn nearest_rows(
    home: &StoreHome,
    candidate_path: &str,
    candidate_text: &[u8],
    open_rows: &[RowFile],
) -> Result<RowMatches, SearchUnavailable> {
    let (hits, refuse_min) = nearest_in(
        home,
        ROWS,
        ROW_PROFILE,
        candidate_path,
        candidate_text,
        open_rows,
    )?;
    Ok(RowMatches { hits, refuse_min })
}

/// What the closed-row search found for one candidate row, with the advice floor of the space that scored it.
#[derive(Debug, Clone, PartialEq)]
pub struct DoneMatches {
    /// The closed rows and plans nearest in meaning to the candidate, best first, with their cosine scores.
    pub hits: Vec<NearestHit>,
    /// The cosine from which a hit is offered: the threshold the space `rows-closed` declares, measured in
    /// `plans/261220-1731-backlog-meaning-graph/reports/measure-wide-space.md`. It never refuses anything.
    pub advice_min: f32,
}

impl DoneMatches {
    /// The closed rows and plans worth a look before opening a new row ("already done, or the same cause"): hits at or
    /// above [`Self::advice_min`], best first, at most [`check::ADVISORY_TOP`].
    pub fn advice(&self) -> Vec<&NearestHit> {
        let mut band: Vec<&NearestHit> = self
            .hits
            .iter()
            .filter(|hit| hit.score >= self.advice_min)
            .collect();
        band.sort_by(|a, b| b.score.total_cmp(&a.score));
        band.truncate(check::ADVISORY_TOP);
        band
    }
}

/// The closed backlog rows and plan files nearest in meaning to the candidate row: "was this already done, or caused
/// by the same thing". `done_rows` carry paths under `done/` and the bytes of a closed row or a plan file; they are
/// handed to the space `rows-closed` as its whole corpus, with its own index apart from `rows` (a score is only
/// comparable inside the corpus that measured it). The candidate is asked by its note, as in [`nearest_rows`]. A
/// search that cannot run is [`SearchUnavailable`] with its reason.
pub fn nearest_done(
    home: &StoreHome,
    candidate_path: &str,
    candidate_text: &[u8],
    done_rows: &[RowFile],
) -> Result<DoneMatches, SearchUnavailable> {
    let (hits, advice_min) = nearest_in(
        home,
        ROWS_CLOSED,
        ROW_DONE_PROFILE,
        candidate_path,
        candidate_text,
        done_rows,
    )?;
    Ok(DoneMatches { hits, advice_min })
}

/// The one search of a row space: the files the caller hands in are the whole corpus (a mirror), the candidate is
/// asked by its note, and the threshold is the one the space's declaration carries.
fn nearest_in(
    home: &StoreHome,
    space_id: &str,
    profile: &str,
    candidate_path: &str,
    candidate_text: &[u8],
    rows: &[RowFile],
) -> Result<(Vec<NearestHit>, f32), SearchUnavailable> {
    let mut files = vec![MirrorFile {
        path: candidate_path,
        bytes: candidate_text,
    }];
    files.extend(rows.iter().map(|row| MirrorFile {
        path: &row.path,
        bytes: &row.text,
    }));
    let inputs = home.inputs(Corpus::Mirror(&files), profile, ROW_PACKS);
    let session = open(&space(space_id).map_err(unavailable)?, &inputs).map_err(unavailable)?;
    let threshold = refuse_min(&session).map_err(unavailable)?;
    let corpus: Vec<(String, String)> = rows
        .iter()
        .map(|r| (r.id.clone(), r.path.clone()))
        .collect();
    let hits = nearest_hits(&session, Ask::Note(candidate_path), &corpus, NO_LIMIT)?;
    Ok((hits, threshold))
}

/// The in-force rules nearest in meaning to an outside unit's text, best first: the clash candidates of the label
/// prompt. Opens the rule index with search; a search that cannot run is [`SearchUnavailable`] with its reason.
pub fn label_candidates(
    home: &StoreHome,
    corpus: &[RuleFile],
    in_force: &BTreeSet<String>,
    text: &str,
    limit: usize,
) -> Result<Vec<Candidate>, SearchUnavailable> {
    let index = RuleIndex::open(home, true).map_err(unavailable)?;
    let ids: Vec<(String, String)> = corpus
        .iter()
        .map(|f| (f.unit.id.clone(), f.source.clone()))
        .collect();
    let hits = index.nearest_to_text(text, &ids, NEAREST_LIMIT)?;
    Ok(check::keep_in_force(hits, in_force)
        .into_iter()
        .take(limit)
        .map(|hit| Candidate {
            title: corpus
                .iter()
                .find(|f| f.unit.id == hit.id)
                .map(|f| f.unit.title.clone()),
            id: hit.id,
        })
        .collect())
}
