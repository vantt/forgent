//! `fgos authority locate "<sentence>" [--limit N]`, `fgos authority model`,
//! `fgos authority declare --kind <kind> --row <json|file> [--approved-by <q-id>] [--plan <dir>] [--move] [--update]` and
//! `fgos authority render [--check] [--preview-holder <path>]` and
//! `fgos authority check --all | --diff <base> | --plan [--input <file|->]`: the components, contracts and doors
//! of the component authority model that match a description of the work, the whole loaded model, a new, moved or updated
//! row written into it, the generated ownership views of the platform docs, and the layering rules judged over a
//! tree, a change or a plan. The model, the ranking, the
//! write path, the renderer and the rules are `fgos_component_authority`; this module projects the call, picks the model
//! directory of the project the call is aimed at (one rule, `authority_model_dir::model_dir`), wires the owner question store,
//! and fills the rules' ports: the tree at the base commit (`authority_git`) and the backlog rows (`portfolio`).
//! `locate` and `model` answer read-only, and answer `authority: "inactive"` where the project has no model;
//! `locate` also asks search space `authority` (`fgos_semantic_search`) which components the sentence means and
//! hands that list to the model crate's merge, and answers with the text rank alone, saying why, whenever that
//! search cannot answer in time;
//! `declare` writes the model's YAML (`--update` changes an existing component row) and, in the fgOS repository,
//! re-renders the views in the same call; `render` writes the views unless `--check` asks only for drift.

use super::authority_git::{Checkout, Scratch};
use super::authority_model_dir::model_dir;
use crate::routing::Call;
use fgos_component_authority::check::{
    check_all, check_diff, check_plan, BacklogRows, Change, DiffInput, DirTree, PlanRow, Report,
    Side,
};
use fgos_component_authority::render::{
    build_holder_view_preview, check_views, write_views, ViewRef,
};
use fgos_component_authority::{
    declare, locate, rank_components_by_meaning, Approvals, DeclareRequest, Kind, Model,
    QuestionState,
};
use fgos_git::invocation_root::{read_repo_facts, RepoFacts};
use fgos_host_runtime::{
    ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_questions::store::LogOpener;
use fgos_semantic_search::{
    packs, Ask, Corpus, EmbedderChoice, MirrorFile, Pack, SpaceId, SpaceInputs, AUTHORITY,
};
use serde_json::json;
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

pub const OPERATION_ID: &str = "authority.locate";

/// The sub-commands `fgos authority` serves.
pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["locate", "model", "declare", "render", "check"];

/// The component's own contract: a root that carries it holds the documents the generated views live in.
const OWN_CONTRACT: &str = "packages/component-authority/contracts/model.v1.json";

/// How many matches an answer carries when `--limit` is not given.
const DEFAULT_LIMIT: usize = 10;

/// The file of the model directory that holds the component rows: the one file search space `authority` reads.
const COMPONENTS_FILE: &str = "components.yaml";

/// How long one `locate` call waits for the index of search space `authority`. The corpus is one file of about
/// 75 KB: a first index in a checkout took 5 to 16 s on a loaded machine, a later call finds it ready. A call that
/// runs out of this bound answers by text, and the next call goes on from what was indexed.
const MEANING_WAIT: Duration = Duration::from_secs(20);

/// How many hits `locate` asks the space for before it cuts the list at the space's threshold. The threshold was
/// chosen on lists asked with this number, which is above the number of components of a model.
const MEANING_POOL: usize = 60;

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("component-authority"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("authority.locate.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("authority.locate.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// What an `authority` call asks of the model.
#[derive(Debug, Clone)]
pub enum Action {
    Locate {
        sentence: String,
        limit: usize,
    },
    Model,
    /// Adds a row, or updates an existing component.
    Declare {
        kind: Kind,
        row: serde_json::Value,
        approved_by: Option<String>,
        update: bool,
    },
    /// `check` reports drift and writes nothing; `preview_holder` writes only the preview report at that path.
    Render {
        check: bool,
        preview_holder: Option<String>,
    },
    /// The layering rules and model coverage over a tree, a change or a plan's placements; `json` asks for the
    /// envelope instead of text.
    Check {
        run: CheckRun,
        json: bool,
        /// `--all --record`: append the score to the project's event store.
        record: bool,
    },
}

/// What `check` judges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckRun {
    /// Every covered file of the working tree.
    All,
    /// The working tree against the tree at this commit.
    Diff { base: String },
    /// The placements a plan declares, from a file or from the stdin payload the host read.
    Plan { input: PlanInput },
}

/// Where a plan's placement rows are read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanInput {
    /// The payload the host's stdin door delivered.
    Rows(Vec<u8>),
    File(String),
}

/// Longest placement input read.
const PLAN_INPUT_MAX_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct AuthorityRequest {
    pub root: PathBuf,
    pub tree: PathBuf,
    pub action: Action,
}

/// A path as the caller sees it once links are resolved, without Windows' verbatim prefix.
fn real(path: &Path) -> PathBuf {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    fgos_process::path::plain_path(&resolved)
}

/// The worktree root and the trusted main checkout of `cwd`, read through the Git door; `None` outside a repository.
fn checkout_roots(cwd: &Path) -> Option<(PathBuf, PathBuf)> {
    match read_repo_facts(cwd).ok()? {
        RepoFacts::Repository {
            work_tree: Some(work_tree),
            trusted_main: Some(trusted_main),
        } => Some((real(&work_tree), real(&trusted_main))),
        _ => None,
    }
}

/// The work tree `cwd` stands in when `cwd` is inside a linked worktree whose trusted main root equals `root`
/// (comparing real paths). Otherwise `root` itself.
pub fn source_tree(root: &Path, cwd: &Path) -> PathBuf {
    let real_root = real(root);
    if let Some((worktree, trusted_main)) = checkout_roots(cwd) {
        if worktree != trusted_main && trusted_main == real_root {
            return worktree;
        }
    }
    root.to_path_buf()
}

/// Projects `fgos authority locate "<sentence>" [--limit N]`, `fgos authority model`,
/// `fgos authority declare --kind <kind> --row <json|file> [--approved-by <q-id>] [--update]` and
/// `fgos authority render [--check] [--preview-holder <path>]`.
pub fn project_authority_request(
    args: &[OsString],
    root: Result<PathBuf, String>,
    stdin: Option<Vec<u8>>,
) -> Result<AuthorityRequest, String> {
    let call = Call::new(args);
    let sub = match call.sub_word() {
        Some(sub @ ("locate" | "model" | "declare" | "render" | "check")) => sub,
        Some(other) => return Err(format!("unknown authority subcommand '{other}'")),
        None => return Err("authority requires a subcommand".to_owned()),
    };
    let allowed: &[&str] = match sub {
        "locate" => &["limit"],
        "render" => &["check", "preview-holder"],
        "check" => &["all", "diff", "plan", "input", "record"],
        "declare" => &["kind", "row", "approved-by", "update"],
        _ => &[],
    };
    if let Some(flag) = call.flag_outside(allowed) {
        return Err(format!("unknown authority option '--{flag}'"));
    }
    let root = root?;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let tree = source_tree(&root, &cwd);
    if sub == "model" {
        if !call.arguments().is_empty() {
            return Err("authority model takes no arguments".to_owned());
        }
        return Ok(AuthorityRequest {
            root,
            tree,
            action: Action::Model,
        });
    }
    if sub == "declare" {
        return project_declare(&call, root, tree);
    }
    if sub == "check" {
        return project_check(&call, root, tree, stdin);
    }
    if sub == "render" {
        if !call.arguments().is_empty() {
            return Err("authority render takes no arguments".to_owned());
        }
        let check = call.switch("check")?;
        let preview_holder = call.value("preview-holder")?;
        if check && preview_holder.is_some() {
            return Err("--check and --preview-holder cannot be combined".to_owned());
        }
        return Ok(AuthorityRequest {
            root,
            tree,
            action: Action::Render {
                check,
                preview_holder,
            },
        });
    }
    let limit = match call.value("limit")? {
        None => DEFAULT_LIMIT,
        Some(text) => text
            .parse::<usize>()
            .ok()
            .filter(|limit| *limit > 0)
            .ok_or_else(|| format!("--limit takes a positive whole number, got '{text}'"))?,
    };
    let words = call.arguments();
    if words.is_empty() {
        return Err("authority locate requires a sentence".to_owned());
    }
    Ok(AuthorityRequest {
        root,
        tree,
        action: Action::Locate {
            sentence: words.join(" "),
            limit,
        },
    })
}

/// `check`: exactly one of `--all`, `--diff <base>` and `--plan [--input <file|->]` (a plan reads stdin by default).
fn project_check(
    call: &Call,
    root: PathBuf,
    tree: PathBuf,
    stdin: Option<Vec<u8>>,
) -> Result<AuthorityRequest, String> {
    if !call.arguments().is_empty() {
        return Err("authority check takes no arguments".to_owned());
    }
    let all = call.switch("all")?;
    let diff = call.value("diff")?;
    let plan = call.switch("plan")?;
    let input = call.value("input")?;
    let record = call.switch("record")?;
    let run = match (all, diff, plan) {
        (true, None, false) => CheckRun::All,
        (false, Some(base), false) if !base.is_empty() => CheckRun::Diff { base },
        (false, None, true) => CheckRun::Plan {
            input: match input.as_deref() {
                None | Some("-") => PlanInput::Rows(stdin.ok_or_else(|| {
                    "--plan reads the placement rows from stdin: pipe them in, or give --input <file>"
                        .to_owned()
                })?),
                Some(path) => PlanInput::File(path.to_owned()),
            },
        },
        _ => {
            return Err(
                "authority check takes exactly one of --all, --diff <base> and --plan".to_owned(),
            )
        }
    };
    if input.is_some() && !plan {
        return Err("--input belongs to --plan".to_owned());
    }
    if record && !all {
        return Err("--record belongs to --all".to_owned());
    }
    Ok(AuthorityRequest {
        root,
        tree,
        action: Action::Check {
            run,
            json: call.parsed().flag("json").is_some(),
            record,
        },
    })
}

/// `declare`: the kind, the row (inline JSON, or the path of a file holding it) and the approving question.
fn project_declare(call: &Call, root: PathBuf, tree: PathBuf) -> Result<AuthorityRequest, String> {
    if !call.arguments().is_empty() {
        return Err("authority declare takes no arguments".to_owned());
    }
    let kind_word = call
        .value("kind")?
        .ok_or("authority declare requires --kind component|door|contract")?;
    let kind = Kind::parse(&kind_word)
        .ok_or_else(|| format!("--kind takes component, door or contract, got '{kind_word}'"))?;
    let row_text = call
        .value("row")?
        .ok_or("authority declare requires --row <json|file>")?;
    let row_text = if row_text.trim_start().starts_with('{') {
        row_text
    } else {
        std::fs::read_to_string(&row_text).map_err(|error| format!("--row {row_text}: {error}"))?
    };
    let row =
        serde_json::from_str(&row_text).map_err(|error| format!("--row is not JSON: {error}"))?;
    Ok(AuthorityRequest {
        root,
        tree,
        action: Action::Declare {
            kind,
            row,
            approved_by: call.value("approved-by")?,
            update: call.switch("update")?,
        },
    })
}

/// Whether the project carries the generated views' documents, which `declare` then re-renders in the same call:
/// the root holds the component's own contract.
fn carries_views(tree: &Path) -> bool {
    tree.join(OWN_CONTRACT).is_file()
}

/// The question store, read as `declare`'s owner-answer check.
struct StoreApprovals<'a> {
    root: &'a Path,
}

impl Approvals for StoreApprovals<'_> {
    fn state(&self, question: &str) -> Result<QuestionState, String> {
        use fgos_questions::store::State;
        let log = super::questions::HostLogOpener::reader()
            .open(self.root)
            .map_err(|refusal| refusal.to_string())?
            .ok_or("there is no repository to hold the question store")?;
        let events = log.read().map_err(|refusal| refusal.to_string())?;
        Ok(match fgos_questions::store::fold(&events).get(question) {
            None => QuestionState::Unknown,
            Some(found) => match found.state {
                State::Open | State::Defaulted => QuestionState::Open,
                State::Answered => QuestionState::Answered,
                State::Acked if found.answer.is_some() => QuestionState::Answered,
                State::Acked => QuestionState::Open,
                State::Cancelled => QuestionState::Cancelled,
            },
        })
    }
}

/// What the search by meaning of `locate` runs with. Production is [`MeaningSearch::of_this_machine`]; a test
/// hands in the deterministic embedder and its own bound.
#[derive(Debug, Clone)]
struct MeaningSearch {
    /// The folder that holds the embedding model.
    model_dir: PathBuf,
    embedder: EmbedderChoice,
    /// How long one call waits for the index.
    wait: Duration,
}

impl MeaningSearch {
    /// The machine's model folder, the real model and the standing bound.
    fn of_this_machine() -> Self {
        Self {
            model_dir: fgos_distribution::store::machine_model_root(),
            embedder: EmbedderChoice::Model,
            wait: MEANING_WAIT,
        }
    }
}

/// The ids of the components search space `authority` finds for `sentence`, best first, cut at the space's
/// threshold: the list the model crate's merge takes. `tree` is the checkout the call stands in (the index lives
/// under it, so two checkouts with different models never share one), `model` the directory of its model.
///
/// The corpus is handed in as a mirror of the one file, so a model directory inside a git-ignored path is indexed
/// like any other. A hit outside every entry of the list (it names no component) is dropped. `Err` carries the
/// reason, in words, why the search did not answer: no component file, no embedding model, an index that was not
/// ready inside the bound, or an index that holds no component.
fn components_by_meaning(
    tree: &Path,
    model: &Path,
    sentence: &str,
    search: &MeaningSearch,
) -> Result<Vec<String>, String> {
    let file = model.join(COMPONENTS_FILE);
    let bytes = std::fs::read(&file).map_err(|error| format!("{}: {error}", file.display()))?;
    let space = SpaceId::parse(AUTHORITY).map_err(|error| error.to_string())?;
    let session = fgos_semantic_search::open(
        &space,
        &SpaceInputs {
            project_root: tree,
            corpus: Corpus::Mirror(&[MirrorFile {
                path: packs::AUTHORITY_CORPUS_FILE,
                bytes: &bytes,
            }]),
            profile: packs::AUTHORITY_PROFILE,
            packs: &[Pack {
                file_name: packs::AUTHORITY_PACK_FILE,
                text: packs::AUTHORITY_PACK,
            }],
            model_dir: &search.model_dir,
            embedder: search.embedder,
            launcher: None,
        },
    )
    .map_err(|error| error.to_string())?;
    // The wait rides out the moment a cold index answers `broken`; whatever is left after it is the reason.
    session
        .ensure_ready(search.wait)
        .map_err(|error| error.to_string())?;
    let hits = session
        .query(Ask::Text(sentence), MEANING_POOL)
        .map_err(|error| error.to_string())?;
    let cut = session.threshold().map_or(0.0, |threshold| threshold.value);
    let mut any_component = false;
    let found: Vec<String> = hits
        .into_iter()
        .filter_map(|hit| {
            let unit = hit.unit?;
            any_component = true;
            (hit.score >= cut).then_some(unit)
        })
        .collect();
    if any_component {
        Ok(found)
    } else {
        Err("the search index holds no component row".to_owned())
    }
}

/// `locate`: the rows of `model` that match `sentence`, component rows ranked by meaning where search space
/// `authority` answers, and by text alone (with the reason under `ranking.reason`) where it does not. It never
/// fails because of the search.
fn locate_answer(
    tree: &Path,
    dir: &Path,
    model: &Model,
    sentence: &str,
    limit: usize,
    search: &MeaningSearch,
) -> serde_json::Value {
    let text = locate(model, sentence);
    let (found, ranking) = match components_by_meaning(tree, dir, sentence, search) {
        Ok(by_meaning) => (
            rank_components_by_meaning(model, text, &by_meaning),
            json!({ "components": "meaning" }),
        ),
        Err(reason) => (text, json!({ "components": "text", "reason": reason })),
    };
    let total = found.len();
    let matches: Vec<_> = found.into_iter().take(limit).collect();
    json!({
        "sentence": sentence,
        "total": total,
        "matches": matches,
        "ranking": ranking,
    })
}

/// The answer where the project has no model: nothing to ask, nothing wrong.
fn inactive(mut data: serde_json::Value) -> serde_json::Value {
    data["authority"] = json!("inactive");
    data
}

/// The answer for one request. `locate`: the sentence, how many rows matched, the best `limit` of them, and under
/// `ranking` whether the component rows are ranked by `meaning` or by `text` (with the `reason`).
/// `model`: the loaded, validated model itself (layers, components, doors, contracts).
/// `locate` and `model` answer `{"authority": "inactive"}` (plus an empty match list) where the project has no
/// model. `declare`: the row it wrote, the files it wrote it to, the `root` it wrote into, and, in the fgOS
/// repository, the views it re-rendered. `render`: the
/// `root` it wrote into and the views it wrote, or with `--check` the drift it found (a non-empty drift is a
/// failure); with `--preview-holder` the `root` and the path of the preview report it wrote.
pub fn answer(request: &AuthorityRequest) -> Result<serde_json::Value, String> {
    match &request.action {
        Action::Render {
            check,
            preview_holder,
        } => render(&request.tree, *check, preview_holder.as_deref()),
        Action::Declare {
            kind,
            row,
            approved_by,
            update,
        } => {
            let dir = model_dir(&request.tree)?;
            let declared = declare(
                &dir,
                &request.tree,
                &DeclareRequest {
                    kind: *kind,
                    row,
                    approved_by: approved_by.as_deref(),
                    update: *update,
                },
                &StoreApprovals {
                    root: &request.root,
                },
            )
            .map_err(|refusal| refusal.to_string())?;
            let files: Vec<String> = declared
                .files
                .iter()
                .map(|file| file.to_string_lossy().into_owned())
                .collect();
            let mut answer = json!({
                "root": request.tree,
                "declared": {
                    "kind": declared.kind.word(),
                    "id": declared.id,
                    "row": declared.row,
                    "files": files,
                    "createdModel": declared.created_model,
                    "warnings": declared.warnings,
                },
            });
            if carries_views(&request.tree) {
                let report = write_views(&request.tree, &dir).map_err(|error| {
                    format!(
                        "the row was written to {} and the views were not: {error}\nrepair with `fgos authority render`.",
                        files.join(", ")
                    )
                })?;
                answer["views"] = json!({
                    "written": view_refs(&report.written),
                    "skipped": view_refs(&report.skipped),
                });
            }
            Ok(answer)
        }
        Action::Check { run, record, .. } => {
            check_answer(request, run, true, *record).map(|verb| verb.data)
        }
        Action::Model => {
            let dir = model_dir(&request.tree)?;
            match Model::load_dir_if_present(&dir).map_err(|error| error.to_string())? {
                Some(model) => Ok(json!(model)),
                None => Ok(inactive(json!({}))),
            }
        }
        Action::Locate { sentence, limit } => {
            let dir = model_dir(&request.tree)?;
            let Some(model) =
                Model::load_dir_if_present(&dir).map_err(|error| error.to_string())?
            else {
                return Ok(inactive(json!({
                    "sentence": sentence,
                    "total": 0,
                    "matches": [],
                })));
            };
            Ok(locate_answer(
                &request.tree,
                &dir,
                &model,
                sentence,
                *limit,
                &MeaningSearch::of_this_machine(),
            ))
        }
    }
}

/// The backlog rows, read through the portfolio door the first time a new `exceptions` line asks for one.
struct PortfolioRows<'a> {
    root: &'a Path,
    ids: std::cell::OnceCell<Result<std::collections::BTreeSet<String>, String>>,
}

impl BacklogRows for PortfolioRows<'_> {
    fn exists(&self, row_id: &str) -> bool {
        self.ids
            .get_or_init(|| super::portfolio::backlog_row_ids(self.root))
            .as_ref()
            .is_ok_and(|ids| ids.contains(row_id))
    }
}

impl PortfolioRows<'_> {
    /// The cause when the rows could not be read: a row that could not be looked up is not an unknown row.
    fn unreadable(&self) -> Option<&str> {
        self.ids.get()?.as_ref().err().map(String::as_str)
    }
}

/// The model files of the tree at `base`, loaded; `None` when the base holds no model at `prefix`.
fn model_at(
    checkout: &Checkout,
    base: &fgos_git::Oid,
    listed: &[String],
    prefix: &str,
) -> Result<Option<Model>, String> {
    let under: Vec<String> = listed
        .iter()
        .filter(|path| path.starts_with(prefix))
        .cloned()
        .collect();
    if under.is_empty() {
        return Ok(None);
    }
    let scratch = Scratch::new("base-model")?;
    for (path, body) in checkout.read_at(base, &under)? {
        let target = scratch.path().join(&path[prefix.len()..]);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&target, body).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Model::load_dir(scratch.path())
        .map(Some)
        .map_err(|e| format!("the model at the base commit: {e}"))
}

fn plan_rows(input: &PlanInput) -> Result<Vec<PlanRow>, String> {
    use std::io::Read;
    let from_file;
    let bytes: &[u8] = match input {
        PlanInput::Rows(bytes) => bytes,
        PlanInput::File(path) => {
            let mut read = Vec::new();
            std::fs::File::open(path)
                .and_then(|file| file.take(PLAN_INPUT_MAX_BYTES + 1).read_to_end(&mut read))
                .map_err(|e| format!("--input {path}: {e}"))?;
            from_file = read;
            &from_file
        }
    };
    if bytes.len() as u64 > PLAN_INPUT_MAX_BYTES {
        return Err(format!(
            "the plan rows are over {PLAN_INPUT_MAX_BYTES} bytes"
        ));
    }
    serde_json::from_slice(bytes).map_err(|e| {
        format!(
            "the plan rows are not a JSON array of {{path, component?, layerings?, uses?}}: {e}"
        )
    })
}

fn judge_diff(
    request: &AuthorityRequest,
    model: &Model,
    dir: &Path,
    base: &str,
) -> Result<Report, String> {
    let checkout = Checkout::open(&request.tree)?
        .ok_or_else(|| format!("{} is not a repository", request.tree.display()))?;
    let base_commit = checkout.resolve(base)?;
    let head_listed = checkout.tracked()?;
    let base_listed = checkout.listed_at(&base_commit)?;
    let changes = checkout.changes_since(&base_commit)?;
    let base_tree = checkout.tree_at(&base_commit, &base_listed)?;
    let head_tree = DirTree::new(&request.tree);
    // A model kept in the tree is read at the base too; one kept outside it (or untracked) has no history to compare.
    let prefix = dir
        .strip_prefix(&request.tree)
        .ok()
        .map(|rel| format!("{}/", rel.to_string_lossy()))
        .filter(|prefix| head_listed.iter().any(|path| path.starts_with(prefix)));
    let loaded_base;
    let base_model = match &prefix {
        Some(prefix) => {
            loaded_base = model_at(&checkout, &base_commit, &base_listed, prefix)?;
            loaded_base.as_ref()
        }
        None => Some(model),
    };
    let backlog = PortfolioRows {
        root: &request.tree,
        ids: std::cell::OnceCell::new(),
    };
    let report = check_diff(&DiffInput {
        head_model: model,
        base_model,
        head: Side {
            tree: &head_tree,
            listed: &head_listed,
        },
        base: Side {
            tree: &base_tree,
            listed: &base_listed,
        },
        change: Change {
            renames: &changes.renames,
            touched: &changes.touched,
        },
        backlog: &backlog,
    })
    .map_err(|e| e.to_string())?;
    match backlog.unreadable() {
        Some(cause) => Err(format!("the backlog rows could not be read: {cause}")),
        None => Ok(report),
    }
}

/// `check`: the report as the envelope data and the exit status, with its text unless `--json`. A project with
/// no model has no rules to judge, so the answer is `inactive` and passes.
fn check_answer(
    request: &AuthorityRequest,
    run: &CheckRun,
    json: bool,
    record: bool,
) -> Result<VerbAnswer, String> {
    let dir = model_dir(&request.tree)?;
    let Some(model) = Model::load_dir_if_present(&dir).map_err(|error| error.to_string())? else {
        return Ok(VerbAnswer {
            data: inactive(json!({ "ok": true })),
            exit: 0,
            text: (!json).then(|| {
                "authority check: inactive (the project has no component authority model)\n"
                    .to_owned()
            }),
        });
    };
    let report = match run {
        CheckRun::All => {
            let checkout = Checkout::open(&request.tree)?
                .ok_or_else(|| format!("{} is not a repository", request.tree.display()))?;
            let listed = checkout.tracked()?;
            let tree = DirTree::new(&request.tree);
            check_all(
                &model,
                &Side {
                    tree: &tree,
                    listed: &listed,
                },
            )
            .map_err(|e| e.to_string())?
        }
        CheckRun::Diff { base } => judge_diff(request, &model, &dir, base)?,
        CheckRun::Plan { input } => {
            check_plan(&model, &plan_rows(input)?).map_err(|e| e.to_string())?
        }
    };
    let mut data = json!(report);
    data["authority"] = json!("active");
    data["root"] = json!(request.tree);
    // A recorded run answers for the score: it fails only when the scan or the write could not run, never on
    // the counts, so a release check that records stays green while the violations are being paid down.
    let recorded = if record {
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        Some(super::authority_score::record(
            &request.root,
            &model,
            &report,
            &writer,
        )?)
    } else {
        None
    };
    let mut text = (!json).then(|| report.text());
    if let Some(recorded) = recorded {
        data["score"] = recorded.data;
        if let Some(text) = text.as_mut() {
            text.push_str(&recorded.text);
        }
    }
    Ok(VerbAnswer {
        exit: if report.ok || record { 0 } else { 1 },
        text,
        data,
    })
}

fn view_refs(views: &[ViewRef]) -> Vec<serde_json::Value> {
    views
        .iter()
        .map(|entry| json!({ "view": entry.view, "file": entry.file }))
        .collect()
}

fn render(
    root: &std::path::Path,
    check: bool,
    preview_holder: Option<&str>,
) -> Result<serde_json::Value, String> {
    if let Some(target) = preview_holder {
        let content = build_holder_view_preview(root, &model_dir(root)?)
            .map_err(|error| error.to_string())?;
        let path = root.join(target);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        std::fs::write(&path, content).map_err(|error| format!("{}: {error}", path.display()))?;
        return Ok(json!({ "root": root, "preview": target }));
    }
    if check {
        let drift = check_views(root, &model_dir(root)?).map_err(|error| error.to_string())?;
        if drift.is_empty() {
            return Ok(json!({ "root": root, "drift": [] }));
        }
        let lines: Vec<String> = drift
            .iter()
            .map(|entry| {
                format!(
                    "view \"{}\" in {}: {}",
                    entry.view, entry.file, entry.reason
                )
            })
            .collect();
        return Err(format!(
            "{}\nregenerate with `fgos authority render`.",
            lines.join("\n")
        ));
    }
    let report = write_views(root, &model_dir(root)?).map_err(|error| error.to_string())?;
    Ok(json!({
        "root": root,
        "written": view_refs(&report.written),
        "skipped": view_refs(&report.skipped),
    }))
}

#[derive(Debug, Clone)]
pub struct AuthorityProvider {
    descriptor: ProviderDescriptor,
}

impl AuthorityProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for AuthorityProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for AuthorityProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let request = request
                .input
                .downcast_ref::<AuthorityRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not AuthorityRequest".into())
                })?
                .clone();
            if let Action::Check { run, json, record } = request.action.clone() {
                let verb =
                    tokio::task::spawn_blocking(move || check_answer(&request, &run, json, record))
                        .await
                        .map_err(|error| ProviderError::ProviderFailed(error.to_string()))?
                        .map_err(ProviderError::ProviderFailed)?;
                return Ok(ProviderOutcome::completed(
                    DESCRIPTOR.outcome_contract.clone(),
                    Box::new(verb),
                ));
            }
            let value = tokio::task::spawn_blocking(move || answer(&request))
                .await
                .map_err(|error| ProviderError::ProviderFailed(error.to_string()))?
                .map_err(|error| ProviderError::ProviderFailed(error.to_string()))?;
            Ok(ProviderOutcome::completed(
                DESCRIPTOR.outcome_contract.clone(),
                Box::new(JsonOutcome(value)),
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(words: &[&str]) -> Result<AuthorityRequest, String> {
        project_with_stdin(words, None)
    }

    fn project_with_stdin(
        words: &[&str],
        stdin: Option<&[u8]>,
    ) -> Result<AuthorityRequest, String> {
        let args: Vec<OsString> = words.iter().map(OsString::from).collect();
        project_authority_request(&args, Ok(PathBuf::from("/x")), stdin.map(<[u8]>::to_vec))
    }

    #[test]
    fn locate_projects_the_sentence_and_a_default_limit() {
        let request = project(&["authority", "locate", "atomic file write"]).unwrap();
        let Action::Locate { sentence, limit } = request.action else {
            panic!("not a locate");
        };
        assert_eq!(sentence, "atomic file write");
        assert_eq!(limit, DEFAULT_LIMIT);
    }

    #[test]
    fn locate_takes_a_limit_and_refuses_a_bad_one() {
        let request = project(&["authority", "locate", "x", "--limit", "3"]).unwrap();
        assert!(matches!(request.action, Action::Locate { limit: 3, .. }));
        assert!(project(&["authority", "locate", "x", "--limit", "0"]).is_err());
        assert!(project(&["authority", "locate", "x", "--limit", "many"]).is_err());
    }

    #[test]
    fn locate_refuses_a_missing_sentence_an_unknown_subcommand_and_an_unknown_option() {
        assert!(project(&["authority", "locate"]).is_err());
        assert!(project(&["authority", "declare", "x"]).is_err());
        assert!(project(&["authority"]).is_err());
        assert!(project(&["authority", "locate", "x", "--bogus"]).is_err());
    }

    #[test]
    fn declare_projects_the_kind_the_row_the_approval_and_the_update_switch() {
        let request = project(&[
            "authority",
            "declare",
            "--kind",
            "component",
            "--row",
            r#"{"id":"d","owner":"o"}"#,
            "--approved-by",
            "q-1",
            "--update",
        ])
        .unwrap();
        let Action::Declare {
            kind,
            row,
            approved_by,
            update,
        } = request.action
        else {
            panic!("not a declare");
        };
        assert_eq!(kind, Kind::Component);
        assert_eq!(row["owner"], "o");
        assert_eq!(approved_by.as_deref(), Some("q-1"));
        assert!(update);
    }

    #[test]
    fn declare_refuses_the_retired_decision_kind_kind_naming_the_remaining_kinds() {
        let error = project(&[
            "authority",
            "declare",
            "--kind",
            "decision-kind",
            "--row",
            r#"{"id":"d"}"#,
        ])
        .unwrap_err();
        assert!(error.contains("component, door or contract"), "{error}");
    }

    #[test]
    fn declare_refuses_a_missing_or_unknown_kind_a_missing_or_bad_row_and_an_argument() {
        let row = r#"{"id":"d"}"#;
        assert!(project(&["authority", "declare", "--row", row]).is_err());
        assert!(project(&["authority", "declare", "--kind", "thing", "--row", row]).is_err());
        assert!(project(&["authority", "declare", "--kind", "door"]).is_err());
        assert!(project(&["authority", "declare", "--kind", "door", "--row", "{nope"]).is_err());
        assert!(project(&[
            "authority",
            "declare",
            "--kind",
            "door",
            "--row",
            row,
            "extra"
        ])
        .is_err());
        assert!(project(&[
            "authority",
            "declare",
            "--kind",
            "door",
            "--row",
            row,
            "--bogus"
        ])
        .is_err());
    }

    #[cfg_attr(
        windows,
        ignore = "Config is not supported on Windows yet (config-platform-unsupported), so the project config cannot be read"
    )]
    #[test]
    fn the_model_directory_is_the_configured_one_under_dot_fgos_by_default_and_in_the_tree_when_configured(
    ) {
        let scratch = |name: &str| {
            let dir =
                std::env::temp_dir().join(format!("fgos-model-dir-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join(".fgos")).unwrap();
            dir
        };

        let default = scratch("default");
        let dir = model_dir(&default).unwrap();
        assert!(dir.ends_with(".fgos/authority/model"), "{}", dir.display());
        let _ = std::fs::remove_dir_all(&default);

        let in_tree = scratch("in-tree");
        std::fs::write(
            in_tree.join(".fgos/config.yaml"),
            "# @fgos:v1\nauthority:\n  modelDir: docs/architecture-model\n",
        )
        .unwrap();
        assert_eq!(
            model_dir(&in_tree).unwrap(),
            in_tree.join("docs/architecture-model")
        );
        let _ = std::fs::remove_dir_all(&in_tree);

        let escaping = scratch("escaping");
        std::fs::write(
            escaping.join(".fgos/config.yaml"),
            "# @fgos:v1\nauthority:\n  modelDir: ../elsewhere\n",
        )
        .unwrap();
        assert!(model_dir(&escaping).is_err());
        let _ = std::fs::remove_dir_all(&escaping);
    }

    #[test]
    fn check_projects_exactly_one_of_all_diff_and_plan_and_takes_a_plan_from_the_stdin_payload_unless_a_file_is_named(
    ) {
        let run = |words: &[&str]| match project_with_stdin(words, Some(b"[]")).unwrap().action {
            Action::Check { run, .. } => run,
            other => panic!("not a check: {other:?}"),
        };
        assert_eq!(run(&["authority", "check", "--all"]), CheckRun::All);
        assert_eq!(
            run(&["authority", "check", "--diff", "origin/main"]),
            CheckRun::Diff {
                base: "origin/main".to_owned()
            }
        );
        assert_eq!(
            run(&["authority", "check", "--plan"]),
            CheckRun::Plan {
                input: PlanInput::Rows(b"[]".to_vec())
            }
        );
        assert_eq!(
            run(&["authority", "check", "--plan", "--input", "-"]),
            CheckRun::Plan {
                input: PlanInput::Rows(b"[]".to_vec())
            }
        );
        assert_eq!(
            run(&["authority", "check", "--plan", "--input", "rows.json"]),
            CheckRun::Plan {
                input: PlanInput::File("rows.json".to_owned())
            }
        );
        assert!(
            project(&["authority", "check", "--plan"]).is_err(),
            "no stdin payload and no file"
        );
        assert!(project(&["authority", "check", "--plan", "--input", "rows.json"]).is_ok());
        assert!(project(&["authority", "check", "--diff", "HEAD", "--record"]).is_err());
        assert!(project(&["authority", "check", "--plan", "--record"]).is_err());
        assert!(matches!(
            project(&["authority", "check", "--all", "--record"])
                .unwrap()
                .action,
            Action::Check { record: true, .. }
        ));
        assert!(project(&["authority", "check"]).is_err());
        assert!(project(&["authority", "check", "--all", "--plan"]).is_err());
        assert!(project(&["authority", "check", "--diff"]).is_err());
        assert!(project(&["authority", "check", "--all", "--input", "x"]).is_err());
        assert!(project(&["authority", "check", "--all", "extra"]).is_err());
        assert!(project(&["authority", "check", "--all", "--bogus"]).is_err());
    }

    #[test]
    fn model_projects_with_no_arguments_and_refuses_any_option() {
        let request = project(&["authority", "model"]).unwrap();
        assert!(matches!(request.action, Action::Model));
        assert!(project(&["authority", "model", "extra"]).is_err());
        assert!(project(&["authority", "model", "--limit", "3"]).is_err());
    }

    #[test]
    fn render_projects_a_write_a_check_and_a_holder_preview() {
        let request = project(&["authority", "render"]).unwrap();
        assert!(matches!(
            request.action,
            Action::Render {
                check: false,
                preview_holder: None
            }
        ));
        let request = project(&["authority", "render", "--check"]).unwrap();
        assert!(matches!(request.action, Action::Render { check: true, .. }));
        let request =
            project(&["authority", "render", "--preview-holder", "out/preview.md"]).unwrap();
        let Action::Render { preview_holder, .. } = request.action else {
            panic!("not a render");
        };
        assert_eq!(preview_holder.as_deref(), Some("out/preview.md"));
    }

    /// A temporary repository holding the real model and every generated view document of this checkout.
    fn seeded_repository(name: &str) -> PathBuf {
        let checkout = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = std::env::temp_dir().join(format!(
            "fgos-wiring-authority-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        copy_tree(
            &checkout.join("packages/component-authority/model"),
            &root.join("packages/component-authority/model"),
        );
        std::fs::create_dir_all(root.join(".fgos")).unwrap();
        std::fs::write(
            root.join(".fgos/config.yaml"),
            "# @fgos:v1\nauthority:\n  modelDir: packages/component-authority/model\n",
        )
        .unwrap();
        for file in [
            OWN_CONTRACT,
            "docs/platform/component-boundary.md",
            "docs/platform/README.md",
            "docs/platform/governance.md",
            "docs/platform/system-overview/spec.md",
            "docs/platform/observe/spec.md",
            "docs/platform/workflow/spec.md",
            "docs/platform/architecture-map.md",
        ] {
            let target = root.join(file);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::copy(checkout.join(file), target).unwrap();
        }
        root
    }

    fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    /// Owns the wiring of search space `authority` into `locate`. The merge rule is owned by the model crate's
    /// test and the unit hits by the search crate's; no test proves that the host's one synchronous call waits,
    /// falls back and picks the index up again.
    #[cfg_attr(
        windows,
        ignore = "Config is not supported on Windows yet (config-platform-unsupported), so the project config cannot be read"
    )]
    #[test]
    fn a_cold_locate_that_cannot_wait_answers_by_text_and_says_why_and_the_next_call_ranks_components_by_meaning(
    ) {
        use fgos_component_authority::{MatchKind, MatchedOn};

        let root = seeded_repository("locate-by-meaning");
        let dir = model_dir(&root).unwrap();
        let model = Model::load_dir(&dir).unwrap();
        // A summary line is text of the row that the text rank does not read (it reads the name, the aliases and
        // the meaning sentence). The first one that names no component leaves every component place to the search.
        let named = |sentence: &str| {
            locate(&model, sentence).iter().any(|row| {
                row.kind == MatchKind::Component
                    && matches!(row.matched_on, MatchedOn::Canonical | MatchedOn::Alias)
            })
        };
        let target = model
            .components
            .iter()
            .find(|row| !named(&row.summary))
            .expect("a component whose summary names no component");
        let sentence = target.summary.clone();
        let search = |wait: Duration| MeaningSearch {
            model_dir: root.join("no-embedding-model"),
            embedder: EmbedderChoice::Fake,
            wait,
        };
        let text = locate(&model, &sentence);

        // Nothing is indexed yet and the call may not wait: the text rank, and the reason.
        let cold = locate_answer(
            &root,
            &dir,
            &model,
            &sentence,
            1000,
            &search(Duration::ZERO),
        );
        assert_eq!(cold["ranking"]["components"], "text", "{}", cold["ranking"]);
        assert!(
            cold["ranking"]["reason"]
                .as_str()
                .is_some_and(|reason| !reason.is_empty()),
            "{}",
            cold["ranking"]
        );
        assert_eq!(cold["matches"], json!(text));
        assert_eq!(cold["total"], text.len());

        // The index worker ended with the first call. The second call waits, so the index is finished and asked.
        let warm = locate_answer(
            &root,
            &dir,
            &model,
            &sentence,
            1000,
            &search(Duration::from_secs(120)),
        );
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(warm["ranking"], json!({ "components": "meaning" }));
        let rows = warm["matches"].as_array().unwrap();
        let first_component = rows
            .iter()
            .find(|row| row["kind"] == json!(MatchKind::Component))
            .unwrap_or_else(|| panic!("no component row: {warm}"));
        assert_eq!(
            first_component["id"],
            json!(target.id),
            "the component whose row says the sentence leads the components: {warm}"
        );
        for (place, row) in text.iter().enumerate() {
            if row.kind != MatchKind::Component {
                assert_eq!(
                    rows[place],
                    json!(row),
                    "a contract or door row keeps the place the text rank gave it"
                );
            }
        }
    }

    #[cfg_attr(
        windows,
        ignore = "Config is not supported on Windows yet (config-platform-unsupported), so the project config cannot be read"
    )]
    #[test]
    fn render_check_fails_naming_the_view_whose_generated_block_was_hand_edited() {
        let root = seeded_repository("check-hand-edit");
        let write = project_authority_request(
            &["authority", "render"].map(OsString::from),
            Ok(root.clone()),
            None,
        )
        .unwrap();
        answer(&write).expect("the seeded views render from the seeded model");
        let request = project_authority_request(
            &["authority", "render", "--check"].map(OsString::from),
            Ok(root.clone()),
            None,
        )
        .unwrap();
        answer(&request).expect("the copied views are in sync with the model");

        let file = root.join("docs/platform/component-boundary.md");
        let start = format!(
            "{}\n",
            fgos_component_authority::render::start_marker("component-boundary")
        );
        let before = std::fs::read_to_string(&file).unwrap();
        let tampered = before.replace(&start, &format!("{start}HAND EDITED\n"));
        assert_ne!(tampered, before);
        std::fs::write(&file, &tampered).unwrap();

        let error = answer(&request).unwrap_err();
        assert!(
            error.contains("view \"component-boundary\" in docs/platform/component-boundary.md"),
            "{error}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), tampered);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn render_refuses_a_bare_preview_flag_a_combination_an_argument_and_an_unknown_option() {
        assert!(project(&["authority", "render", "--preview-holder"]).is_err());
        assert!(project(&["authority", "render", "--check", "--preview-holder", "x"]).is_err());
        assert!(project(&["authority", "render", "extra"]).is_err());
        assert!(project(&["authority", "render", "--bogus"]).is_err());
        assert!(project(&["authority", "locate", "x", "--check"]).is_err());
    }

    #[test]
    fn source_tree_returns_the_worktree_when_root_is_main_and_returns_root_otherwise() {
        let dir = std::env::temp_dir().join(format!(
            "fgos-authority-source-tree-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let main = dir.join("main");
        let wt = dir.join("wt");
        let unrelated = dir.join("unrelated");
        std::fs::create_dir_all(&main).unwrap();
        std::fs::create_dir_all(&unrelated).unwrap();

        let git = |args: &[&str], cwd: &Path| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(cwd)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
        };

        git(&["init", "-q", "-b", "main"], &main);
        git(
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "commit",
                "--allow-empty",
                "-m",
                "init",
            ],
            &main,
        );
        git(
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "wt-branch",
                wt.to_str().unwrap(),
            ],
            &main,
        );

        // When cwd is inside a linked worktree of main, return the worktree.
        assert_eq!(source_tree(&main, &wt), real(&wt));
        let sub = wt.join("subdir");
        std::fs::create_dir_all(&sub).unwrap();
        assert_eq!(source_tree(&main, &sub), real(&wt));

        // When cwd is the main checkout itself, return root.
        assert_eq!(source_tree(&main, &main), main);

        // When cwd is an unrelated directory, return root.
        assert_eq!(source_tree(&main, &unrelated), main);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
