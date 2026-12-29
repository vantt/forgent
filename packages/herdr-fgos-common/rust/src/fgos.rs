use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::ports::QuestionSource;

/// NEED ANSWER box row: one question of the owner-question store, as
/// `fgos questions list --json` reports it (`data.questions[]`). `title` is
/// the question's `headline`; `state` is the store's state word (`open`,
/// `defaulted`, ...).
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct NeedAnswerRow {
    pub id: String,
    #[serde(rename = "headline")]
    pub title: String,
    pub state: String,
}

#[derive(Debug, Deserialize)]
struct QuestionsEnvelope {
    data: QuestionsData,
}

#[derive(Debug, Deserialize)]
struct QuestionsData {
    questions: Vec<NeedAnswerRow>,
}

#[derive(Debug)]
pub enum FgosError {
    Io(io::Error),
    ExitStatus(String),
    Parse(serde_json::Error),
}

impl std::fmt::Display for FgosError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FgosError::Io(err) => write!(f, "fgos CLI spawn failed: {err}"),
            FgosError::ExitStatus(detail) => write!(f, "fgos CLI exited non-zero: {detail}"),
            FgosError::Parse(err) => write!(f, "fgos CLI output parse failed: {err}"),
        }
    }
}

impl From<io::Error> for FgosError {
    fn from(err: io::Error) -> Self {
        FgosError::Io(err)
    }
}

/// Parse `fgos questions list --json`'s stdout, keeping the store's own row
/// order (the CLI already orders the rows).
pub fn parse_need_answer(json: &str) -> Result<Vec<NeedAnswerRow>, serde_json::Error> {
    let envelope: QuestionsEnvelope = serde_json::from_str(json)?;
    Ok(envelope.data.questions)
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .map(|meta| meta.is_file() && (meta.permissions().mode() & 0o111 != 0))
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/// True when `path` is confined under `root` after resolving symlinks --
/// `is_executable`'s `metadata()` call follows a symlink chain
/// transparently, so a tier-0 shim that is itself a symlink pointing
/// outside the installation root would otherwise be accepted as valid.
/// Matches the same realpath-confinement discipline the Node resolver
/// (`resolveWorkspaceInstallationBin`) and the shell integration
/// (`fgos()`) both apply.
fn is_confined(path: &Path, root: &Path) -> bool {
    let (real_path, real_root) = match (path.canonicalize(), root.canonicalize()) {
        (Ok(p), Ok(r)) => (p, r),
        _ => return false,
    };
    real_path == real_root || real_path.starts_with(&real_root)
}

/// Resolves the workspace shim `<root>/.fgos/installation/bin/fgos`: present,
/// executable and confined under the installation root. Anything else is a
/// named refusal -- there is no `node <root>/bin/fgos.mjs` fallback, because
/// the direct-node channel is unsupported for the process, lock and identity
/// verbs.
fn resolve_fgos(root: &Path) -> Result<PathBuf, io::Error> {
    let tier_zero = fgos_host_runtime::activation::workspace_shim_path(root);
    let install_root = fgos_host_runtime::activation::installation_root(root);
    if is_executable(&tier_zero) && is_confined(&tier_zero, &install_root) {
        return Ok(tier_zero);
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "no usable fgos workspace shim at {} (missing, not executable, or outside the installation root); run `fgctl init`",
            tier_zero.display()
        ),
    ))
}

/// The one way to build a `fgos` command: the workspace shim with `args`, then
/// `--dir <root>`, running in `root` with no stdin. Refuses (never falls back
/// to node) when the shim is unusable.
pub fn fgos_command(root: &Path, args: &[&str]) -> io::Result<Command> {
    let shim = resolve_fgos(root)?;
    let mut cmd = Command::new(shim);
    cmd.args(args)
        .arg("--dir")
        .arg(root)
        .current_dir(root)
        .stdin(std::process::Stdio::null());
    Ok(cmd)
}

fn run_fgos(root: &Path, args: &[&str]) -> Result<String, FgosError> {
    let output = fgos_command(root, args)?.output()?;
    if !output.status.success() {
        return Err(FgosError::ExitStatus(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// NEED ANSWER box's data source: the owner-question store's open questions.
pub fn fetch_need_answer(root: &Path) -> Result<Vec<NeedAnswerRow>, FgosError> {
    let stdout = run_fgos(root, &["questions", "list", "--json"])?;
    parse_need_answer(&stdout).map_err(FgosError::Parse)
}

/// The `QuestionSource` adapter (tsk-3t9 D1): the concrete fgOS-CLI
/// implementation of the port `app.rs`'s domain depends on. Holds `root`
/// so the composition root (`main.rs`) resolves it once, not per call.
pub struct FgosCliSource {
    pub root: PathBuf,
}

impl QuestionSource for FgosCliSource {
    fn fetch_need_answer(&self) -> Result<Vec<NeedAnswerRow>, FgosError> {
        fetch_need_answer(&self.root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shape `fgos questions list --json` answers (`apps/fgos/src/wiring/questions.rs`
    /// `question_row`): a `needsYou` count, the store rows, and a `work` section this box does not read.
    const QUESTIONS_FIXTURE: &str = r#"{
        "contract": "fgos.v1",
        "data": {
            "needsYou": 2,
            "questions": [
                {
                    "id": "q-t4msjydzwk",
                    "state": "open",
                    "headline": "Which store do we use?",
                    "blocks": "plan p phase 3",
                    "stage": "planning",
                    "ref": "plan:261124-1026-harden-next-round",
                    "askedAt": "2026-12-15T08:00:00.000Z",
                    "age": "5m",
                    "asker": { "handle": "lead", "roles": ["lead"] },
                    "recommended": "fold into one"
                },
                {
                    "id": "q-abc1234567",
                    "state": "defaulted",
                    "headline": "Keep the old board?",
                    "blocks": "nothing",
                    "stage": "shaping",
                    "ref": "discussion:ds-64l3h22msc",
                    "askedAt": "2026-12-14T08:00:00.000Z",
                    "age": "1d",
                    "asker": { "handle": "shaper", "roles": ["shaper"] },
                    "recommended": null,
                    "defaulted": { "id": "q-abc1234567", "at": "2026-12-15T08:00:00.000Z" }
                }
            ],
            "work": { "gates": [], "asks": [] }
        }
    }"#;

    #[test]
    fn parse_need_answer_reads_id_headline_and_state_of_each_store_question_in_order() {
        let rows = parse_need_answer(QUESTIONS_FIXTURE).expect("fixture should parse");
        assert_eq!(
            rows,
            vec![
                NeedAnswerRow {
                    id: "q-t4msjydzwk".into(),
                    title: "Which store do we use?".into(),
                    state: "open".into(),
                },
                NeedAnswerRow {
                    id: "q-abc1234567".into(),
                    title: "Keep the old board?".into(),
                    state: "defaulted".into(),
                },
            ]
        );
    }

    #[test]
    fn resolve_fgos_resolves_tier_0_when_present_and_executable() {
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-resolve-test-t0-{}-{}",
            std::process::id(),
            line!()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let bin_dir = fgos_host_runtime::activation::installation_root(&root).join("bin");
        std::fs::create_dir_all(&bin_dir).expect("create_dir_all");
        let shim = bin_dir.join("fgos");
        std::fs::write(&shim, "#!/bin/sh\nexit 0\n").expect("write shim");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&shim).expect("metadata").permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&shim, perms).expect("set_permissions");
        }

        let resolved = resolve_fgos(&root).expect("resolve_fgos");
        assert_eq!(resolved, shim);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn temp_root(tag: &str) -> PathBuf {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-command-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn fgos_command_runs_the_shim_with_dir_and_project_cwd() {
        let root = temp_root("shim");
        let bin_dir = fgos_host_runtime::activation::installation_root(&root).join("bin");
        std::fs::create_dir_all(&bin_dir).expect("create_dir_all");
        let shim = bin_dir.join("fgos");
        std::fs::write(&shim, "#!/bin/sh\nexit 0\n").expect("write shim");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755))
                .expect("set_permissions");
        }

        let cmd = fgos_command(&root, &["slots", "--json"]).expect("shim present");
        assert_eq!(cmd.get_program(), shim.as_os_str());
        let args: Vec<_> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            vec![
                "slots".to_string(),
                "--json".into(),
                "--dir".into(),
                root.to_string_lossy().into_owned()
            ]
        );
        assert_eq!(cmd.get_current_dir(), Some(root.as_path()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn fgos_command_refuses_naming_fgctl_init_when_no_shim() {
        let root = temp_root("absent");
        let err = fgos_command(&root, &["slots"]).expect_err("no shim must refuse");
        assert!(err.to_string().contains("fgctl init"), "{err}");
    }

    #[test]
    #[cfg(unix)]
    fn fgos_command_refuses_a_shim_that_is_not_executable() {
        use std::os::unix::fs::PermissionsExt;
        let root = temp_root("noexec");
        let bin_dir = fgos_host_runtime::activation::installation_root(&root).join("bin");
        std::fs::create_dir_all(&bin_dir).expect("create_dir_all");
        let shim = bin_dir.join("fgos");
        std::fs::write(&shim, "#!/bin/sh\nexit 0\n").expect("write shim");
        std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o644)).expect("chmod");

        let err = fgos_command(&root, &["slots"]).expect_err("non-executable shim must refuse");
        assert!(err.to_string().contains("fgctl init"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An executable shim that is a symlink whose real target escapes the
    /// installation root is refused, never replaced by a node command.
    #[test]
    #[cfg(unix)]
    fn fgos_command_refuses_a_shim_symlinked_outside_the_install_root() {
        use std::os::unix::fs::PermissionsExt;
        let root = temp_root("escape");
        let bin_dir = fgos_host_runtime::activation::installation_root(&root).join("bin");
        std::fs::create_dir_all(&bin_dir).expect("create_dir_all");
        let outside_dir = temp_root("escape-outside");
        std::fs::create_dir_all(&outside_dir).expect("create_dir_all outside");
        let outside_target = outside_dir.join("sh-stub");
        std::fs::write(&outside_target, "#!/bin/sh\nexit 0\n").expect("write target");
        std::fs::set_permissions(&outside_target, std::fs::Permissions::from_mode(0o755))
            .expect("chmod");
        std::os::unix::fs::symlink(&outside_target, bin_dir.join("fgos")).expect("symlink");

        let err = fgos_command(&root, &["slots"]).expect_err("unconfined shim must refuse");
        assert!(err.to_string().contains("fgctl init"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&outside_dir);
    }
}
