//! What the plan check reads outside the plan files, behind one port so its rules are tested with no built host:
//! the resource referee (`fgos resource-check`), the component authority model and its placement check (in process),
//! the owner question store and the Identity machine list (through the host), and `verify.regenerate.files` (the
//! config door, in process). A read that cannot answer is an error naming the read, never a pass.

use crate::authority::check::{check_plan, PlanRow, Problem, Violation};
use crate::authority::model_dir::model_dir;
use crate::authority::{Approvals, Model, QuestionState};
use crate::host::HostApprovals;
use serde::Deserialize;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// What the work-item record holds for one plan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Record {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub claim: Option<RecordClaim>,
}

/// The plan's active claim.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct RecordClaim {
    pub holder: String,
    #[serde(default)]
    pub base: Option<String>,
}

/// How many records are asked for side by side.
const RECORDS_AT_ONCE: usize = 4;

/// `fgos backlog show <address>`: the facts answered under the member `named` (what tells the answer is that kind of
/// record), `None` when the host answers that the record has no such item.
pub(crate) fn show_item(
    host: &Result<PathBuf, String>,
    root: &Path,
    address: &str,
    named: &str,
) -> Result<Option<serde_json::Value>, String> {
    let asked = format!("fgos backlog show {address}");
    let host = host.as_ref().map_err(Clone::clone)?;
    let output = crate::host::ask(host, &["backlog", "show", address, "--json"], root)
        .map_err(|e| format!("{asked} could not run: {e}"))?;
    let said = || {
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        text.trim().chars().take(300).collect::<String>()
    };
    if !output.status.success() {
        let text = said();
        if text.contains("unknown-item") {
            return Ok(None);
        }
        return Err(format!("{asked} gave no answer: {text}"));
    }
    crate::host::answer_data(&output.stdout)
        .ok()
        .filter(|data| data[named].is_string())
        .map(Some)
        .ok_or_else(|| format!("{asked} gave no record: {}", said()))
}

fn show_record(
    host: &Result<PathBuf, String>,
    root: &Path,
    name: &str,
) -> Result<Option<Record>, String> {
    let address = format!("plan:{name}");
    as_record(&address, show_item(host, root, &address, "address")?)
}

fn as_record(address: &str, item: Option<serde_json::Value>) -> Result<Option<Record>, String> {
    item.map(serde_json::from_value)
        .transpose()
        .map_err(|e| format!("fgos backlog show {address} gave no record: {e}"))
}

/// One finding of the resource referee.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RefereeFinding {
    pub code: String,
    pub class: String,
    #[serde(default)]
    pub nodes: Vec<String>,
    #[serde(default)]
    pub evidence: Option<serde_json::Value>,
}

/// Two active plans whose footprints share entries.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Collision {
    pub a: String,
    pub b: String,
    pub shared: Vec<String>,
}

/// The referee's answer: a `reject` is an answer, not a failure.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Verdict {
    pub verdict: String,
    pub findings: Vec<RefereeFinding>,
    #[serde(default)]
    pub collisions: Vec<Collision>,
}

/// The ids an Authority map row may name: component and contract ids, door slugs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelIds {
    pub components: BTreeSet<String>,
    pub all: BTreeSet<String>,
}

/// What the placement check refused; empty when it accepted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Placement {
    pub violations: Vec<Violation>,
    pub problems: Vec<Problem>,
}

/// The reads of the plan check.
pub trait PlanPort {
    /// `fgos resource-check --plan <dir>`: the phases of one plan.
    fn referee_plan(&self, dir: &Path) -> Result<Verdict, String>;
    /// `fgos resource-check --portfolio [--plan <focus>]` over the plans of `plans_root`.
    fn referee_portfolio(&self, plans_root: &Path, focus: Option<&str>) -> Result<Verdict, String>;
    /// The model's row ids; `None` where the project has no model.
    fn model_ids(&self) -> Result<Option<ModelIds>, String>;
    /// The placement check over the rows an Authority map places.
    fn placement(&self, rows: &[PlanRow]) -> Result<Placement, String>;
    /// The state of an owner question.
    fn question(&self, id: &str) -> Result<QuestionState, String>;
    /// What the record holds for `plan:<name>`; `None` when the record does not know the plan.
    fn record(&self, name: &str) -> Result<Option<Record>, String>;
    /// [`PlanPort::record`] of each name.
    fn records(&self, names: &[String]) -> BTreeMap<String, Result<Option<Record>, String>> {
        names
            .iter()
            .map(|name| (name.clone(), self.record(name)))
            .collect()
    }
    /// The status the record holds of backlog row `id` (its layer-b word when it has one); `None` when the record
    /// does not know the row.
    fn row_status(&self, id: &str) -> Result<Option<String>, String>;
    /// The machines Identity knows: this machine and every machine whose key it pinned.
    fn machines(&self) -> Result<BTreeSet<String>, String>;
    /// `verify.regenerate.files`; empty when unset.
    fn generated_files(&self) -> Result<Vec<String>, String>;
}

/// The port of a real run: the host binary for the referee, the questions and Identity; the model, placement and
/// config in process.
pub struct HostPort {
    /// The host binary, or why there is none.
    pub host: Result<PathBuf, String>,
    /// The root the call acts on.
    pub root: PathBuf,
    /// The main checkout of `root`, which holds the activation and the config.
    pub main: PathBuf,
    model: OnceCell<Result<Option<Model>, String>>,
}

impl HostPort {
    pub fn new(host: Result<PathBuf, String>, root: PathBuf, main: PathBuf) -> Self {
        Self {
            host,
            root,
            main,
            model: OnceCell::new(),
        }
    }

    fn model(&self) -> Result<Option<&Model>, String> {
        self.model
            .get_or_init(|| {
                Model::load_dir_if_present(&model_dir(&self.root)?).map_err(|e| e.to_string())
            })
            .as_ref()
            .map(Option::as_ref)
            .map_err(Clone::clone)
    }

    /// One host call: the `data` of its envelope (or the bare document), read from stdout whatever the exit.
    fn call(&self, args: &[&str], cwd: &Path) -> Result<serde_json::Value, String> {
        let host = self.host.as_ref().map_err(Clone::clone)?;
        let output = crate::host::ask(host, args, cwd)
            .map_err(|e| format!("fgos {} could not run: {e}", args.join(" ")))?;
        let said = || {
            let text = String::from_utf8_lossy(if output.stderr.is_empty() {
                &output.stdout
            } else {
                &output.stderr
            })
            .trim()
            .chars()
            .take(300)
            .collect::<String>();
            format!(
                "fgos {} gave no answer (exit {}): {text}",
                args.join(" "),
                output
                    .status
                    .code()
                    .map_or("signal".to_owned(), |c| c.to_string())
            )
        };
        crate::host::answer_data(&output.stdout).map_err(|_| said())
    }

    /// [`show_item`] through this port's host.
    fn show(&self, address: &str, named: &str) -> Result<Option<serde_json::Value>, String> {
        show_item(&self.host, &self.root, address, named)
    }

    fn verdict(&self, args: &[&str], cwd: &Path) -> Result<Verdict, String> {
        let data = self.call(args, cwd)?;
        serde_json::from_value(data).map_err(|_| {
            format!(
                "fgos {} gave no verdict: the answer has no verdict and findings",
                args.join(" ")
            )
        })
    }
}

impl PlanPort for HostPort {
    fn referee_plan(&self, dir: &Path) -> Result<Verdict, String> {
        let dir = dir.to_string_lossy();
        self.verdict(&["resource-check", "--plan", &dir, "--json"], &self.root)
    }

    fn referee_portfolio(&self, plans_root: &Path, focus: Option<&str>) -> Result<Verdict, String> {
        // The door reads the `plans/` directory of its working directory.
        let name = plans_root.file_name().map(|n| n.to_string_lossy());
        if name.as_deref() != Some("plans") {
            return Err(format!(
                "the cross-plan judgement reads a directory named plans, not {}",
                name.unwrap_or_default()
            ));
        }
        let cwd = plans_root.parent().unwrap_or(plans_root);
        let mut args = vec!["resource-check", "--portfolio"];
        if let Some(focus) = focus {
            args.extend(["--plan", focus]);
        }
        args.push("--json");
        self.verdict(&args, cwd)
    }

    fn model_ids(&self) -> Result<Option<ModelIds>, String> {
        Ok(self.model()?.map(|model| {
            let components: BTreeSet<String> =
                model.components.iter().map(|c| c.id.clone()).collect();
            let all = components
                .iter()
                .cloned()
                .chain(model.contracts.iter().map(|c| c.id.clone()))
                .chain(model.doors.iter().map(|d| d.slug.clone()))
                .collect();
            ModelIds { components, all }
        }))
    }

    fn placement(&self, rows: &[PlanRow]) -> Result<Placement, String> {
        let Some(model) = self.model()? else {
            return Ok(Placement::default());
        };
        let report = check_plan(model, rows).map_err(|e| e.to_string())?;
        if report.ok {
            return Ok(Placement::default());
        }
        Ok(Placement {
            violations: report.violations.into_iter().map(|f| f.violation).collect(),
            problems: report.problems,
        })
    }

    fn question(&self, id: &str) -> Result<QuestionState, String> {
        HostApprovals {
            root: &self.root,
            project: &self.main,
            release_root: fgos_holder_lock::state_root::release_root(),
        }
        .state(id)
    }

    fn record(&self, name: &str) -> Result<Option<Record>, String> {
        let address = format!("plan:{name}");
        as_record(&address, self.show(&address, "address")?)
    }

    fn records(&self, names: &[String]) -> BTreeMap<String, Result<Option<Record>, String>> {
        let mut records = BTreeMap::new();
        for batch in names.chunks(RECORDS_AT_ONCE) {
            std::thread::scope(|scope| {
                let asked: Vec<_> = batch
                    .iter()
                    .map(|name| {
                        let (host, root) = (&self.host, self.root.as_path());
                        (name, scope.spawn(move || show_record(host, root, name)))
                    })
                    .collect();
                for (name, answer) in asked {
                    let answer = answer
                        .join()
                        .unwrap_or_else(|_| Err(format!("the read of plan:{name} stopped")));
                    records.insert(name.clone(), answer);
                }
            });
        }
        records
    }

    fn row_status(&self, id: &str) -> Result<Option<String>, String> {
        Ok(self.show(id, "id")?.and_then(|row| {
            row["status_b"]
                .as_str()
                .or_else(|| row["status"].as_str())
                .map(str::to_owned)
        }))
    }

    fn machines(&self) -> Result<BTreeSet<String>, String> {
        let root = self.root.to_string_lossy();
        let machine = self.call(
            &["identity", "machine", "--dir", &root, "--json"],
            &self.root,
        )?;
        let pins = self.call(&["identity", "pins", "--dir", &root, "--json"], &self.root)?;
        let local = machine["id"]
            .as_str()
            .ok_or("fgos identity machine names no id")?
            .to_owned();
        let pinned = pins["pins"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|pin| pin["machineId"].as_str().map(str::to_owned));
        Ok(std::iter::once(local).chain(pinned).collect())
    }

    fn generated_files(&self) -> Result<Vec<String>, String> {
        let value = fgos_config::provider::effective_value(&self.main, "verify.regenerate.files")
            .map_err(|refusal| {
            format!(
                "verify.regenerate.files: {}: {}",
                refusal.reason, refusal.detail
            )
        })?;
        Ok(value
            .as_ref()
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect())
    }
}
