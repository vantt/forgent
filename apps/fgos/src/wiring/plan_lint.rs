//! `fgos plan-lint <path> [--phase <n>] [--cell <id>] [--json]`: thin wiring over `fgos-execution`'s plan lint.
//!
//! It reads the path (a plan directory's `plan.md`, a plan or phase file, or a directory's phase file by number), the
//! project's runner config (read only: a project with no config file gets none written) and the machine's tool
//! probe, and answers `{ path, ok, units, findings }`, each unit beside its capability's catalog description: as the
//! envelope with `--json`, else as the readable report. A hard finding exits 1; a call that names no readable path
//! is a usage error (exit 2).

use fgos_execution::plan_lint::{lint_phase, lint_plan, render, with_descriptions, LintHost};
use fgos_execution::tools::unserved_tool_ability;
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::HashSet;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use super::seat_binding::{HostMachine, HostProbe};
use super::unit_run_host::machine;

pub const OPERATION_ID: &str = "execution.plan-lint";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("execution"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("execution.plan-lint.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("execution.plan-lint.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

const NEEDS_PATH: &str = "plan-lint requires a <path> to a plan directory, plan.md, or phase file, e.g. `fgos plan-lint plans/<track>`.";

/// One call as the shared parser read it. `root` is the project whose runner config is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintCall {
    pub path: String,
    pub phase: Option<String>,
    pub cell: Option<String>,
    pub json: bool,
    pub cwd: PathBuf,
    pub root: PathBuf,
}

fn usage(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("precondition", message)
}

/// A flag's text: `Ok(None)` when absent, a usage refusal when written bare or empty.
fn text_flag(value: Option<&FlagValue>, bare: &str) -> Result<Option<String>, CategorisedRefusal> {
    match value {
        None => Ok(None),
        Some(FlagValue::One(FlagScalar::Str(text))) if !text.is_empty() => Ok(Some(text.clone())),
        Some(FlagValue::Many(all)) => match all.last() {
            Some(FlagScalar::Str(text)) if !text.is_empty() => Ok(Some(text.clone())),
            _ => Err(usage(bare)),
        },
        Some(_) => Err(usage(bare)),
    }
}

/// Reads a call (`args[0]` is the verb). `root` is the project the doors found; without one the lint reads the
/// runner config of the caller's own directory.
pub fn project_request(
    args: &[OsString],
    root: Result<PathBuf, String>,
) -> Result<LintCall, CategorisedRefusal> {
    let call = crate::routing::Call::new(args);
    let parsed = call.parsed();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let path = parsed
        .positional
        .first()
        .filter(|p| !p.is_empty())
        .cloned()
        .ok_or_else(|| usage(NEEDS_PATH))?;
    Ok(LintCall {
        cell: text_flag(
            parsed.flag("cell"),
            "plan-lint --cell requires a non-empty value.",
        )?,
        phase: text_flag(
            parsed.flag("phase"),
            "plan-lint --phase requires a phase number.",
        )?,
        json: parsed.flag("json").is_some(),
        root: root.unwrap_or_else(|_| cwd.clone()),
        path,
        cwd,
    })
}

/// The leading integer of a phase flag, read as `parseInt` reads it.
fn phase_number(text: &str) -> Option<i64> {
    let text = text.trim_start();
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    digits[..end].parse::<i64>().ok().map(|n| sign * n)
}

/// Whether a file name is the phase file of `number`: `phase-<zeros><number>[-<anything>].md`, any case.
fn is_phase_file(name: &str, number: i64) -> bool {
    let lower = name.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("phase-") else {
        return false;
    };
    let Some(stem) = rest.strip_suffix(".md") else {
        return false;
    };
    let digits = number.to_string();
    let mut tail = stem;
    loop {
        if let Some(after) = tail.strip_prefix(&digits) {
            if after.is_empty() || after.starts_with('-') {
                return true;
            }
        }
        match tail.strip_prefix('0') {
            Some(next) => tail = next,
            None => return false,
        }
    }
}

/// The first phase file of `number` in `dir`, by name.
fn phase_file(dir: &Path, number: i64) -> Option<PathBuf> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| is_phase_file(name, number))
        .collect();
    names.sort();
    names.first().map(|name| dir.join(name))
}

/// Whether a file name starts `phase-<digit>`, any case.
fn names_a_phase(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| {
            n.get(..6)
                .filter(|h| h.eq_ignore_ascii_case("phase-"))
                .map(|_| &n[6..])
        })
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

struct MachineLint<'a> {
    runner: &'a Value,
    probe: HostProbe<'a>,
    patterns: HashSet<String>,
}

impl LintHost for MachineLint<'_> {
    fn unserved(&self, capability: &str) -> bool {
        unserved_tool_ability(self.runner, capability, &self.probe).is_some()
    }
    fn known_pattern(&self, name: &str) -> bool {
        self.patterns.contains(name)
    }
}

/// The pattern names a unit may run under: the shipped catalog's and the runner config's, the reserved ones aside.
fn pattern_names(runner: &Value) -> HashSet<String> {
    let shipped = fgos_config::standard::shipped_runner_catalog();
    let mut names: HashSet<String> = [shipped.get("patterns"), runner.get("patterns")]
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .flat_map(|map| map.keys().cloned())
        .collect();
    for reserved in fgos_execution::patterns::RESERVED_PATTERN_NAMES {
        names.remove(reserved);
    }
    names
}

fn read(path: &Path) -> Result<String, CategorisedRefusal> {
    std::fs::read_to_string(path).map_err(|e| {
        usage(format!(
            "plan-lint: cannot read \"{}\": {e}",
            path.display()
        ))
    })
}

/// Runs one lint and answers it.
pub fn run(call: &LintCall) -> Result<VerbAnswer, CategorisedRefusal> {
    let target = call.cwd.join(&call.path);
    let meta = std::fs::metadata(&target).map_err(|_| {
        usage(format!(
            "plan-lint: \"{}\" is not an existing file or directory.",
            call.path
        ))
    })?;
    let runner = machine::load_runner_config(&call.root)
        .map_err(|e| usage(format!("plan-lint: {}", e.message)))?;
    let host_machine = HostMachine::new(None, None);
    let host = MachineLint {
        runner: &runner,
        probe: HostProbe::new(&host_machine, Some(call.root.clone())),
        patterns: pattern_names(&runner),
    };
    let cell = call.cell.as_deref();
    let phase_lint = |path: &Path| {
        lint_phase(&read(path)?, cell, &host).map_err(|e| usage(format!("plan-lint: {e}")))
    };

    let (path, report) = if let Some(flag) = &call.phase {
        let dir = if meta.is_dir() {
            target.clone()
        } else {
            target.parent().map(Path::to_path_buf).unwrap_or_default()
        };
        let number = phase_number(flag)
            .ok_or_else(|| usage(format!("plan-lint: invalid phase number \"{flag}\".")))?;
        let file = phase_file(&dir, number).ok_or_else(|| {
            usage(format!(
                "plan-lint: no phase file matching phase {flag} found in \"{}\".",
                dir.display()
            ))
        })?;
        let report = phase_lint(&file)?;
        (file, report)
    } else if meta.is_dir() {
        let plan = target.join("plan.md");
        if !plan.is_file() {
            return Err(usage(format!(
                "plan-lint: \"{}\" is a directory but contains no plan.md.",
                call.path
            )));
        }
        let report = lint_plan(&read(&plan)?, cell, &host);
        (plan, report)
    } else if names_a_phase(&target) {
        let report = phase_lint(&target)?;
        (target, report)
    } else {
        let report = lint_plan(&read(&target)?, cell, &host);
        (target, report)
    };

    let path = path.display().to_string();
    let units = with_descriptions(&report.units, &runner);
    let exit = if report.ok { 0 } else { 1 };
    let text = (!call.json).then(|| render(&path, report.ok, &units, &report.findings));
    Ok(VerbAnswer {
        data: json!({ "path": path, "ok": report.ok, "units": units, "findings": report.findings }),
        exit,
        text,
    })
}

pub struct PlanLintProvider {
    descriptor: ProviderDescriptor,
}

impl PlanLintProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for PlanLintProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for PlanLintProvider {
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
            let call = request
                .input
                .downcast_ref::<LintCall>()
                .ok_or_else(|| ProviderError::SemanticValidation("input is not LintCall".into()))?;
            let output: Box<dyn std::any::Any + Send> = match run(call) {
                Ok(answer) => Box::new(answer),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                output,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    //! The path rules of the verb (moved from `test/report/capability-plan-lint.test.mjs`'s phase-file cases).
    use super::*;

    #[test]
    fn a_phase_number_names_its_file_with_or_without_zero_padding() {
        assert!(is_phase_file("phase-01-setup.md", 1));
        assert!(is_phase_file("phase-1.md", 1));
        assert!(is_phase_file("PHASE-002-x.md", 2));
        assert!(!is_phase_file("phase-10-x.md", 1));
        assert!(!is_phase_file("phase-01c-x.md", 1));
        assert!(!is_phase_file("phase-01-x.txt", 1));
    }

    #[test]
    fn a_phase_flag_reads_its_leading_integer() {
        assert_eq!(phase_number("3"), Some(3));
        assert_eq!(phase_number(" 04c"), Some(4));
        assert_eq!(phase_number("x"), None);
    }

    #[test]
    fn a_file_named_phase_and_a_digit_is_linted_as_a_phase() {
        assert!(names_a_phase(Path::new("plans/x/phase-02-y.md")));
        assert!(!names_a_phase(Path::new("plans/x/phase-notes.md")));
        assert!(!names_a_phase(Path::new("plans/x/plan.md")));
    }
}
