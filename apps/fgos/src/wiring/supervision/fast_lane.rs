//! `supervisor fast-lane <row>`: the host side of the fast lane. The chain and its rules are
//! `fgos_supervision::fast_lane`; here are its ports, each one a door that already exists: `fgos worktree` for the
//! run's checkout, `fgos run` for the validation and the reviewed work, the project's `verify.checks` run here with
//! no sandbox, the land door for the branch, and the work-item door for the close. There is no second runner and the
//! land door gets no gate: verify runs before it.

use super::{refused, trunk_tip, DoorRecord, HostAdmission, HostPortfolio, LandCommand};
use fgos_git::{DiffEntry, DiffScope, DiffSides, GitDriver, Inspect, Oid, RepoHandle};
use fgos_host_runtime::{CategorisedRefusal, VerbAnswer};
use fgos_supervision::fast_lane::{self, Chain, CheckLine, Record, RunAnswer, Stop};
use fgos_supervision::pending::PendingFileStore;
use fgos_supervision::portfolio::vocabulary;
use fgos_supervision::wake;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The statuses of a backlog row the fast lane takes: open, not started.
const OPEN: [&str; 2] = ["backlog", "todo"];
/// Where the failing names of a red check at a trunk commit are kept.
const BASELINE_DIR: &str = ".fgos/runtime/fast-lane/baseline";
/// Set on a baseline run: the branch tip whose change the checks select their tests by.
const CHANGED_TIP_ENV: &str = "FGOS_CODING_CHANGED_TIP";

fn stop(code: &str, why: impl std::fmt::Display) -> Stop {
    Stop::new(code, why.to_string())
}

fn of_refusal(refusal: CategorisedRefusal) -> Stop {
    match refusal.message.split_once(": ") {
        Some((code, why)) if !code.contains(' ') => Stop::new(code, why),
        _ => Stop::new("refused", refusal.message),
    }
}

/// Reads the row, refuses one the lane does not take (nothing made, nothing written), then drives the chain. A run
/// that stops answers its one line and exit 1; the row and the trunk are as they were.
pub(super) fn run(
    root: &Path,
    row_id: &str,
    as_json: bool,
) -> Result<VerbAnswer, CategorisedRefusal> {
    let started = Instant::now();
    let main = fgos_git::main_checkout_root(root)
        .map_err(|e| refused("land-root-unreadable", e.cause))?
        .ok_or_else(|| refused("land-root-not-a-repository", root.display()))?;
    let _lock = take_row_lock(&main, row_id)?;
    if let Some(hold) = fgos_run_supervisor::controller::launch::worker_start_hold(&main) {
        return Err(refused("capacity-held", hold));
    }
    super::super::land::run_catch_up(root)?;
    let show = super::super::portfolio::DoorCall {
        sub: "show".to_owned(),
        positional: vec![row_id.to_owned()],
        ..Default::default()
    };
    let item = DoorRecord::reader(&main).call(&show).map_err(|r| {
        if r.code == "unknown-item" {
            refused("row-not-found", format!("{row_id}: no such backlog row"))
        } else {
            refused(&r.code, r.detail)
        }
    })?;
    let text_of = |key: &str| item[key].as_str().unwrap_or_default().to_owned();
    let markdown = row_markdown(&main, row_id);
    let section = |heading: &str| {
        markdown
            .as_deref()
            .and_then(|m| fast_lane::row_section(m, heading))
    };
    let status = text_of("status");
    let row = fast_lane::Row {
        id: row_id.to_owned(),
        title: text_of("title"),
        status: if OPEN.contains(&status.as_str()) {
            "open".to_owned()
        } else {
            status
        },
        area: item["area"].as_str().map(str::to_owned),
        why: section("Why").unwrap_or_else(|| text_of("title")),
        done_when: section("Done when").unwrap_or_default(),
    };

    let host = HostPortfolio { root: main.clone() };
    let (plans, _, _) =
        wake::Portfolio::read_all(&host).map_err(|e| refused("portfolio-unreadable", e))?;
    fast_lane::check(&row, &plans).map_err(|why| refused(why.code(), why))?;
    fast_lane::check_live_proof(&row).map_err(|why| refused(why.code(), why))?;
    let model = PackAreaModel::read(&main);
    fast_lane::check_area(&row, model.as_ref().map(|m| m as &dyn fast_lane::AreaModel))
        .map_err(|why| refused(why.code(), why))?;

    let now = super::now_secs();
    let name = fgos_convention::convention_name(&fgos_convention::NameInput {
        kind: "plan",
        artifact_type: None,
        slug: &format!("fast-{row_id}"),
        at: None,
        now_millis: now * 1000,
        local_offset_seconds: super::local_offset_seconds(now),
    })
    .map_err(|e| refused("plan-name-invalid", e))?;
    let machine = wake::Admission::machine(&HostAdmission { root: main.clone() })
        .map_err(|e| refused(&e, &e))?;
    let (driver, repo) = open(&main).map_err(|e| refused("land-git-unavailable", e))?;
    let base = trunk_tip(&driver, &repo).map_err(|e| refused("land-git-unavailable", e))?;
    let facts = fast_lane::Facts {
        dir: name.name.clone(),
        created: name.at.get(..10).unwrap_or_default().to_owned(),
        base: base.as_str().to_owned(),
        host: machine,
    };
    let named: Vec<String> = fast_lane::row_paths(&row)
        .into_iter()
        .filter(|p| main.join(p).is_file())
        .collect();
    if !named.is_empty() {
        fits_lane(&main, &row, &facts, &named).map_err(|s| refused(&s.code, s.why))?;
    }

    // The run's own directory: the checkouts sit beside the project's other worktrees, the logs under its runtime.
    let stamp = format!("{}-{}", facts.dir, std::process::id());
    let project = main.file_name().unwrap_or_default().to_string_lossy();
    let worktrees = main.with_file_name(format!("{project}-worktrees"));
    let logs = main.join(".fgos/runtime/fast-lane/runs").join(&stamp);
    for dir in [&logs, &worktrees] {
        std::fs::create_dir_all(dir).map_err(|e| refused("fast-lane-dir-unwritable", e))?;
    }
    let mut chain = HostChain {
        root: root.to_path_buf(),
        main: main.clone(),
        row: &row,
        facts: &facts,
        worktree: worktrees.join(&stamp),
        base_worktree: worktrees.join(format!("{stamp}-base")),
        branch: format!("fast-lane/{stamp}"),
        logs,
        deadline: started + Duration::from_secs(vocabulary().fast_lane_minutes * 60),
        writes: Vec::new(),
    };
    let outcome = fast_lane::drive(&row, &facts, &mut chain);
    let kept = chain.tidy();

    let runs: Vec<Value> = outcome
        .runs
        .iter()
        .map(|r| json!({"unitRunId": r.unit_run, "outcome": r.outcome}))
        .collect();
    let mut data = json!({
        "row": row_id,
        "landed": outcome.landed.is_some(),
        "runs": runs,
        "seconds": started.elapsed().as_secs(),
    });
    if let Some(sha) = &outcome.landed {
        data["commit"] = json!(sha);
        data["plan"] = json!(facts.dir);
    }
    if let Some(path) = &kept {
        data["worktree"] = json!(path);
    }
    let line = match (&outcome.landed, &outcome.stop) {
        (Some(sha), None) => format!("fast lane {row_id}: landed {sha}, row closed"),
        (Some(sha), Some(s)) => format!(
            "fast lane {row_id}: landed {sha} but not closed: {}: {}",
            s.code, s.why
        ),
        (None, stopped) => {
            let (code, why) = stopped
                .as_ref()
                .map_or(("stopped", ""), |s| (s.code.as_str(), s.why.as_str()));
            let kept = kept
                .as_ref()
                .map(|p| format!(" (unlanded work in {})", p.display()))
                .unwrap_or_default();
            format!("fast lane {row_id}: stopped, row returned: {code}: {why}{kept}")
        }
    };
    if let Some(s) = &outcome.stop {
        data["stopped"] = json!({"code": s.code, "why": s.why});
    }
    let exit = i32::from(outcome.stop.is_some());
    Ok(VerbAnswer {
        data,
        exit,
        text: (!as_json).then(|| format!("{line}\n")),
    })
}

/// The markdown of a backlog row: its file in the main checkout (`plans/backlog/<id>-*.md`), else the text still
/// pending for it (a row added since the last checkpoint); `None` when the row has neither.
fn row_markdown(main: &Path, row_id: &str) -> Option<String> {
    let prefix = format!("{row_id}-");
    let is_row = |name: &str| name.starts_with(&prefix) && name.ends_with(".md");
    let on_disk = std::fs::read_dir(main.join("plans").join("backlog"))
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .find(|e| is_row(&e.file_name().to_string_lossy()))
        .and_then(|e| std::fs::read_to_string(e.path()).ok());
    on_disk.or_else(|| {
        PendingFileStore::under(main)
            .list()
            .ok()?
            .into_iter()
            .find(|f| is_row(f.path.rsplit('/').next().unwrap_or_default()))
            .and_then(|f| String::from_utf8(f.bytes).ok())
    })
}

/// One run of the lane per row and machine: a second call is refused at once, never queued.
fn take_row_lock(main: &Path, row: &str) -> Result<fgos_holder_lock::Handle, CategorisedRefusal> {
    use fgos_holder_lock::{acquire, Acquire, Mode, Resource, Wait};
    let dir = main.join(".fgos").join("locks");
    std::fs::create_dir_all(&dir).map_err(|e| refused("fast-lane-lock-unavailable", e))?;
    match acquire(
        &Resource::new("fast-lane", dir.join(format!("fast-lane-{row}.lock"))),
        Mode::Ex,
        Wait::Ms(0),
        0,
    ) {
        Acquire::Acquired(handle) => Ok(handle),
        Acquire::Held { .. } | Acquire::Timeout { .. } => Err(refused(
            "fast-lane-lock-busy",
            format!("{row} is already in the fast lane"),
        )),
        Acquire::Unavailable { reason, detail } => Err(refused(
            "fast-lane-lock-unavailable",
            format!("{}: {detail}", reason.as_str()),
        )),
    }
}

/// Whether `writes` fit the lane: the coding pack's smallness rule over the record they would make (a release with
/// no pack judges nothing), and no merge consent to ask.
fn fits_lane(
    main: &Path,
    row: &fast_lane::Row,
    facts: &fast_lane::Facts,
    writes: &[String],
) -> Result<(), Stop> {
    let text = fast_lane::plan_md(row, facts, writes);
    let dir = main.join("plans").join(&facts.dir);
    let args = [
        &*dir.to_string_lossy(),
        "--only",
        "fast-lane",
        "--input",
        "-",
    ];
    let file = format!("plans/{}/plan.md", facts.dir);
    match super::super::backlog_host::plan_check(&file, &args, Some(text.as_bytes()), main) {
        Ok(super::super::backlog_host::PlanCheck::Failed(errors)) => {
            return Err(stop(
                "fast-lane-not-small",
                format!("{}: {}", writes.join(", "), errors.join("; ")),
            ))
        }
        Err(why) => return Err(stop("fast-lane-not-small", why)),
        Ok(_) => {}
    }
    consent_free(main, writes, &[])
}

fn consent_free(main: &Path, writes: &[String], deletes: &[String]) -> Result<(), Stop> {
    let reasons = super::super::human_gate::merge_would_ask(main, writes, deletes);
    if reasons.is_empty() {
        return Ok(());
    }
    Err(stop(
        "merge-consent-needed",
        format!("this change asks a person: {}", reasons.join(", ")),
    ))
}

fn open(root: &Path) -> Result<(GitDriver, RepoHandle), String> {
    GitDriver::open_at(root)
        .map_err(|e| e.cause)?
        .ok_or_else(|| format!("{} is not a repository", root.display()))
}

/// The paths the commits `base..tip` write and delete.
fn changed(
    driver: &GitDriver,
    repo: &RepoHandle,
    base: &Oid,
    tip: &Oid,
) -> Result<(Vec<String>, Vec<String>), String> {
    let scope = DiffScope {
        prefix: None,
        renames: false,
    };
    let (mut writes, mut deletes) = (Vec::new(), Vec::new());
    let mut cursor = None;
    loop {
        let page = driver
            .diff(repo, DiffSides::Objects(base, tip), &scope, cursor, 4096)
            .map_err(|e| e.cause)?;
        for DiffEntry { path, change, .. } in page.entries {
            let path = String::from_utf8_lossy(&path).into_owned();
            match change {
                b'D' => deletes.push(path),
                _ => writes.push(path),
            }
        }
        if page.complete {
            return Ok((writes, deletes));
        }
        cursor = page.next_cursor;
    }
}

/// How one child ended: its exit code (`None`: stopped at the deadline or by a signal) and its combined output.
struct Ran {
    exit: Option<i32>,
    output: String,
}

/// Runs `argv` with no shell in `dir`, its output into `log`, stopped with its process group at `deadline`.
fn run_child(
    argv: &[String],
    dir: &Path,
    env: &[(&str, &str)],
    log: &Path,
    deadline: Instant,
) -> Result<Ran, String> {
    let file = std::fs::File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let errors = file.try_clone().map_err(|e| e.to_string())?;
    let (program, args) = argv.split_first().ok_or("an empty command")?;
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(dir)
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(file)
        .stderr(errors);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn().map_err(|e| format!("{program}: {e}"))?;
    let exit = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status.code();
        }
        if Instant::now() >= deadline {
            // A polite signal first: a run's controller cancels the attempts it started.
            signal_group(&mut child, false);
            std::thread::sleep(Duration::from_secs(10));
            signal_group(&mut child, true);
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let bytes = std::fs::read(log).map_err(|e| format!("{}: {e}", log.display()))?;
    Ok(Ran {
        exit,
        output: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

#[cfg(unix)]
fn signal_group(child: &mut std::process::Child, kill: bool) {
    let signal = if kill { libc::SIGKILL } else { libc::SIGTERM };
    // SAFETY: a signal to the process group this child leads.
    unsafe {
        libc::kill(-(child.id() as libc::pid_t), signal);
    }
}

#[cfg(not(unix))]
fn signal_group(child: &mut std::process::Child, _kill: bool) {
    let _ = child.kill();
}

/// The data of the last `fgos.v1` answer in a `--json` call's output.
fn envelope(output: &str) -> Option<Value> {
    let answer = |text: &str| {
        serde_json::from_str::<Value>(text)
            .ok()
            .filter(|v| v["contract"] == "fgos.v1")
    };
    let found = answer(output).or_else(|| {
        let start = output.rfind("\n{\n").map(|at| at + 1)?;
        answer(&output[start..])
    });
    let found = found.or_else(|| output.lines().rev().find_map(answer))?;
    found.get("data").cloned()
}

fn last_line(output: &str) -> &str {
    output
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("no output")
}

struct HostChain<'a> {
    root: PathBuf,
    main: PathBuf,
    row: &'a fast_lane::Row,
    facts: &'a fast_lane::Facts,
    worktree: PathBuf,
    base_worktree: PathBuf,
    branch: String,
    logs: PathBuf,
    deadline: Instant,
    writes: Vec<String>,
}

impl HostChain<'_> {
    /// Calls this same `fgos` with `--json` in `dir` and answers the data and the exit of its envelope.
    fn fgos(&self, label: &str, dir: &Path, args: &[&str]) -> Result<(Value, Option<i32>), Stop> {
        let exe = std::env::current_exe().map_err(|e| stop("fast-lane-host-unknown", e))?;
        let mut argv = vec![exe.to_string_lossy().into_owned()];
        argv.extend(args.iter().map(|a| (*a).to_owned()));
        argv.push("--json".to_owned());
        let log = self.logs.join(format!("{label}.log"));
        // The close after a land is not cut short by the run's budget.
        let deadline = self.deadline.max(Instant::now() + Duration::from_secs(60));
        let ran = run_child(&argv, dir, &[], &log, deadline)
            .map_err(|e| stop(&format!("{label}-failed"), e))?;
        match envelope(&ran.output) {
            Some(data) => Ok((data, ran.exit)),
            None => Err(stop(
                &format!("{label}-failed"),
                format!("{} (log {})", last_line(&ran.output), log.display()),
            )),
        }
    }

    /// As [`Self::fgos`], refusing a non-zero exit.
    fn fgos_ok(&self, label: &str, dir: &Path, args: &[&str]) -> Result<Value, Stop> {
        let (data, exit) = self.fgos(label, dir, args)?;
        match exit {
            Some(0) => Ok(data),
            _ => Err(stop(&format!("{label}-failed"), data)),
        }
    }

    fn unit_run(&self, label: &str, args: &[&str]) -> Result<RunAnswer, Stop> {
        let (data, _) = self.fgos(label, &self.worktree, args)?;
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        let first = &data["results"][0];
        let claim = [&first["output"]["claim"], &first["runResult"]["agentClaim"]]
            .into_iter()
            .find(|c| c.is_object())
            .cloned()
            .unwrap_or_default();
        let words = |v: &Value| -> Vec<String> {
            v.as_array()
                .into_iter()
                .flatten()
                .map(|f| f.as_str().map_or_else(|| f.to_string(), str::to_owned))
                .collect()
        };
        if data["outcome"].as_str().is_none() {
            return Err(stop(&format!("{label}-failed"), data));
        }
        Ok(RunAnswer {
            unit_run: text(&data["unitRunId"]),
            outcome: text(&data["outcome"]),
            summary: text(&claim["summary"]),
            blocker: text(&claim["blocker"]),
            needs_writes: words(&claim["needsWrites"]),
            findings: words(&data["findings"]),
            launches: data["launches"]["used"].as_u64().unwrap_or(1),
            rounds: data["rounds"].as_u64().unwrap_or(1),
        })
    }

    fn checkout(&self, path: &Path, extra: &[&str]) -> Result<(), Stop> {
        let path = path.to_string_lossy();
        let mut args = vec!["worktree", "create", &*path, "--base", &self.facts.base];
        args.extend(extra);
        self.fgos_ok("worktree", &self.main, &args).map(|_| ())
    }

    fn remove(&self, path: &Path, delivered_to: &str, extra: &[&str]) -> bool {
        let text = path.to_string_lossy();
        let mut args = vec!["worktree", "remove", &*text, "--delivered-to", delivered_to];
        args.extend(extra);
        !path.exists() || self.fgos_ok("worktree-remove", &self.main, &args).is_ok()
    }

    /// Removes the run's checkouts when nothing of them is unlanded; answers the branch checkout that is left.
    fn tidy(&self) -> Option<PathBuf> {
        // The baseline checkout holds only what checks built in it.
        self.remove(
            &self.base_worktree,
            &self.facts.base,
            &["--discard-ignored"],
        );
        let gone = self.remove(
            &self.worktree,
            "main",
            &["--discard-ignored", "--delete-branch"],
        );
        (!gone).then(|| self.worktree.clone())
    }

    fn check_log(&self, name: &str, at: &str) -> PathBuf {
        let safe: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        self.logs.join(format!("check-{safe}-{at}.log"))
    }

    /// One red check of the branch against the trunk commit. A name red at the commit before is inherited without a
    /// run; anything else runs the check there, over the same change, and adds what it found to the commit's record.
    fn judge(
        &self,
        name: &str,
        template: &[String],
        tip: &str,
        failing: &[String],
        output: &str,
    ) -> Result<bool, Stop> {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        template.hash(&mut hasher);
        let file = self
            .main
            .join(BASELINE_DIR)
            .join(&self.facts.base)
            .join(format!("{:016x}.json", hasher.finish()));
        let mut record: Value = std::fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_else(|| json!({"failing": [], "outputs": []}));
        let red_there = |record: &Value, key: &str, value: &str| {
            record[key]
                .as_array()
                .is_some_and(|list| list.iter().any(|v| v == value))
        };
        // A red check that names no test is the trunk's only when it says the same thing there.
        let said = normalised(output, &self.worktree);
        let inherited = |record: &Value| {
            if failing.is_empty() {
                red_there(record, "outputs", &said)
            } else {
                failing.iter().all(|f| red_there(record, "failing", f))
            }
        };
        if inherited(&record) {
            return Ok(true);
        }
        if !self.base_worktree.exists() {
            self.checkout(&self.base_worktree, &["--detach"])?;
        }
        let argv = with_base(template, &self.facts.base);
        let ran = run_child(
            &argv,
            &self.base_worktree,
            &[(CHANGED_TIP_ENV, tip)],
            &self.check_log(name, "trunk"),
            self.deadline,
        )
        .map_err(|e| stop("verify-failed", e))?;
        match ran.exit {
            None => {
                return Err(stop(
                    "time-budget-spent",
                    format!("check {name} at the trunk commit"),
                ))
            }
            Some(0) => return Ok(false),
            Some(_) => {}
        }
        let mut names = failing_names(&ran.output);
        let base_said = normalised(&ran.output, &self.base_worktree);
        for (key, mut new) in [
            ("failing", std::mem::take(&mut names)),
            ("outputs", vec![base_said]),
        ] {
            if let Some(list) = record[key].as_array_mut() {
                new.retain(|v| !list.iter().any(|seen| seen == v));
                list.extend(new.into_iter().map(Value::String));
            }
        }
        if let Some(dir) = file.parent() {
            // Best effort: a record that cannot be written costs a later run.
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(&file, record.to_string());
        }
        Ok(inherited(&record))
    }
}

fn with_base(template: &[String], base: &str) -> Vec<String> {
    template
        .iter()
        .map(|word| if word == "{base}" { base } else { word }.to_owned())
        .collect()
}

fn normalised(output: &str, checkout: &Path) -> String {
    output.replace(&*checkout.to_string_lossy(), "<checkout>")
}

/// Every failing test a check's output names, every crate that did not compile, and every test binary that died
/// without reporting: a suite that did not build or did not finish left tests that never ran.
fn failing_names(output: &str) -> Vec<String> {
    let mut names = fgos_session_host::release::all_failing_tests(output.as_bytes());
    names.extend(
        output
            .lines()
            .filter(|l| l.starts_with("error: could not compile"))
            .map(str::to_owned),
    );
    // cargo adds "process didn't exit successfully" under a failed test run only when the binary died (abort,
    // signal, odd exit), so no `FAILED` line names what was lost. The path holds a build hash: keep the reason.
    let mut run = "";
    for line in output.lines().map(str::trim) {
        if line.starts_with("error: test failed, to rerun pass") {
            run = line;
        } else if let Some(rest) = line.strip_prefix("process didn't exit successfully: ") {
            let reason = rest.rsplit_once("` ").map_or(rest, |(_, reason)| reason);
            names.push(format!("{run} died {reason}"));
        }
    }
    names
}

impl Chain for HostChain<'_> {
    fn minutes_left(&self) -> u64 {
        self.deadline
            .saturating_duration_since(Instant::now())
            .as_secs()
            / 60
    }

    fn prepare(&mut self) -> Result<(), Stop> {
        let branch = self.branch.clone();
        self.checkout(&self.worktree, &["--branch", &branch])
    }

    fn validate(&mut self, brief: &str, minutes: u64) -> Result<RunAnswer, Stop> {
        let worktree = self.worktree.to_string_lossy().into_owned();
        let timeout = format!("{}m", minutes.max(1));
        self.unit_run(
            "validation",
            &[
                "run",
                brief,
                "--pattern",
                "solo",
                "--capability",
                "code:review",
                "--worktree",
                &worktree,
                "--timeout",
                &timeout,
            ],
        )
    }

    fn judge_writes(&mut self, writes: &[String]) -> Result<(), Stop> {
        // A comma or a leading dash would change what the run's flag says.
        if let Some(bad) = writes
            .iter()
            .find(|w| w.contains(',') || w.starts_with('-'))
        {
            return Err(stop(
                "validation-named-no-file",
                format!("not a file path: {bad}"),
            ));
        }
        self.writes = writes.to_vec();
        fits_lane(&self.main, self.row, self.facts, writes)
    }

    fn implement(
        &mut self,
        brief: &str,
        writes: &[String],
        rounds: u64,
        minutes: u64,
    ) -> Result<RunAnswer, Stop> {
        let worktree = self.worktree.to_string_lossy().into_owned();
        let timeout = format!("{}m", minutes.max(1));
        let writes = writes.join(",");
        let rounds = format!("maxRounds={rounds}");
        self.unit_run(
            "work",
            &[
                "run",
                brief,
                "--pattern",
                "reviewed",
                "--capability",
                "code:implement",
                "--param",
                &rounds,
                "--writes",
                &writes,
                "--worktree",
                &worktree,
                "--timeout",
                &timeout,
            ],
        )
    }

    fn verify(&mut self, _minutes: u64) -> Result<Vec<CheckLine>, Stop> {
        let checks = fgos_config::provider::effective_value(&self.main, "verify.checks")
            .map_err(|r| stop("verify-checks-unreadable", r.detail))?
            .and_then(|v| v.as_array().cloned())
            .filter(|list| !list.is_empty())
            .ok_or_else(|| {
                stop(
                    "verify-checks-undeclared",
                    "the project declares no verify.checks",
                )
            })?;
        let (driver, repo) = open(&self.worktree).map_err(|e| stop("verify-failed", e))?;
        let tip = trunk_head(&driver, &repo).map_err(|e| stop("verify-failed", e))?;
        if tip == self.facts.base {
            return Err(stop("work-changed-nothing", "the branch has no commit"));
        }
        let mut lines = Vec::new();
        for check in checks {
            let name = check["name"].as_str().unwrap_or("check").to_owned();
            let template: Vec<String> = check["run"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|w| w.as_str().map(str::to_owned))
                .collect();
            let ran = run_child(
                &with_base(&template, &self.facts.base),
                &self.worktree,
                &[],
                &self.check_log(&name, "branch"),
                self.deadline,
            )
            .map_err(|e| stop("verify-failed", format!("check {name}: {e}")))?;
            let Some(exit) = ran.exit else {
                return Err(stop("time-budget-spent", format!("check {name}")));
            };
            let (origin, failing) = if exit == 0 {
                ("green", Vec::new())
            } else {
                let failing = failing_names(&ran.output);
                match self.judge(&name, &template, &tip, &failing, &ran.output)? {
                    true => ("inherited", failing),
                    false => ("introduced", failing),
                }
            };
            let stopped = origin == "introduced";
            lines.push(CheckLine {
                name,
                exit,
                origin: origin.to_owned(),
                failing,
            });
            if stopped {
                break;
            }
        }
        Ok(lines)
    }

    fn land(&mut self) -> Result<String, Stop> {
        // Asked again on the branch's own diff, so the land door never files a question for this lane.
        let (driver, repo) = open(&self.worktree).map_err(|e| stop("land-git-unavailable", e))?;
        let oid = |hex: &str| {
            Oid::parse(hex, repo.object_format()).map_err(|_| stop("land-git-unavailable", hex))
        };
        let tip = trunk_head(&driver, &repo).map_err(|e| stop("land-git-unavailable", e))?;
        let (writes, deletes) = changed(&driver, &repo, &oid(&self.facts.base)?, &oid(&tip)?)
            .map_err(|e| stop("land-git-unavailable", e))?;
        consent_free(&self.main, &writes, &deletes)?;
        let command = LandCommand {
            branch: Some(self.branch.clone()),
            footprint: Some(self.writes.clone()),
            message: format!("fix(fast-lane): {} {}", self.row.id, self.row.title),
            squash: true,
            ..LandCommand::default()
        };
        let landed = super::super::land::run_land(
            &self.root,
            &command,
            fgos_holder_lock::BUSY_CEILING_MS,
            &mut super::super::land::Reached::default(),
        )
        .map_err(of_refusal)?;
        Ok(landed["mainSha"].as_str().unwrap_or_default().to_owned())
    }

    fn close(&mut self, record: &Record) -> Result<(), Stop> {
        let files = record.files();
        let paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
        for (path, text) in &files {
            let file = self.main.join(path);
            if let Some(dir) = file.parent() {
                std::fs::create_dir_all(dir).map_err(|e| stop("record-write-failed", e))?;
            }
            std::fs::write(file, text).map_err(|e| stop("record-write-failed", e))?;
        }
        let command = LandCommand {
            paths: Some(paths.clone()),
            message: format!("plan(fast-lane): {} closed by {}", self.row.id, record.dir),
            ..LandCommand::default()
        };
        if let Err(refusal) = super::super::land::run_land(
            &self.root,
            &command,
            fgos_holder_lock::BUSY_CEILING_MS,
            &mut super::super::land::Reached::default(),
        ) {
            // Nothing uncommitted stays in the main checkout.
            for path in &paths {
                let _ = std::fs::remove_file(self.main.join(path));
            }
            return Err(of_refusal(refusal));
        }
        let plan = format!("plan:{}", record.dir);
        self.fgos_ok(
            "close",
            &self.main,
            &["backlog", "set", &plan, "--status", "done"],
        )?;
        self.fgos_ok(
            "close",
            &self.main,
            &["backlog", "set", &self.row.id, "--status", "done"],
        )?;
        self.fgos_ok("checkpoint", &self.main, &["backlog", "checkpoint"])?;
        Ok(())
    }
}

/// The commit `HEAD` names.
fn trunk_head(driver: &GitDriver, repo: &RepoHandle) -> Result<String, String> {
    use fgos_git::HeadFact;
    match driver.resolve_head(repo).map_err(|e| e.cause)? {
        HeadFact::Attached { commit, .. } | HeadFact::Detached { commit } => {
            Ok(commit.as_str().to_owned())
        }
        HeadFact::Unborn { .. } => Err("the repository has no commit".to_owned()),
    }
}

/// The component authority model, asked of the coding pack (`fgos coding authority model|locate`, the one door the
/// plan check's authority-map rule also reads); the fast lane judges a row's `area` against it before it writes a plan.
struct PackAreaModel {
    main: PathBuf,
    ids: BTreeSet<String>,
}

impl PackAreaModel {
    /// The model's row ids (components, contracts, door slugs); `None` when the release ships no coding pack or the
    /// pack gives no model (the plan check stays the judge then).
    fn read(main: &Path) -> Option<Self> {
        let answer =
            crate::pack_exec::capture("coding", &["authority", "model"], None, main).ok()??;
        let ids = model_row_ids(&answer.stdout).filter(|ids| !ids.is_empty())?;
        Some(Self {
            main: main.to_path_buf(),
            ids,
        })
    }
}

impl fgos_supervision::fast_lane::AreaModel for PackAreaModel {
    fn knows(&self, area: &str) -> bool {
        self.ids.contains(area)
    }

    fn nearest(&self, area: &str) -> Vec<String> {
        crate::pack_exec::capture(
            "coding",
            &["authority", "locate", area, "--limit", "3"],
            None,
            &self.main,
        )
        .ok()
        .flatten()
        .map(|answer| nearest_row_ids(&answer.stdout))
        .unwrap_or_default()
    }
}

/// The `data` of a pack's `fgos.v1` answer.
fn pack_data(stdout: &[u8]) -> Option<Value> {
    let doc: Value = serde_json::from_slice(stdout).ok()?;
    Some(if doc["contract"] == "fgos.v1" {
        doc["data"].clone()
    } else {
        doc
    })
}

/// The ids of `authority model`'s components and contracts and the slugs of its doors.
fn model_row_ids(stdout: &[u8]) -> Option<BTreeSet<String>> {
    let data = pack_data(stdout)?;
    let of = |list: &str, key: &str| -> Vec<String> {
        data[list]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| row[key].as_str().map(str::to_owned))
            .collect()
    };
    Some(
        of("components", "id")
            .into_iter()
            .chain(of("contracts", "id"))
            .chain(of("doors", "slug"))
            .collect(),
    )
}

/// The ids of the components `authority locate` matched, best first.
fn nearest_row_ids(stdout: &[u8]) -> Vec<String> {
    pack_data(stdout)
        .map(|data| {
            data["matches"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| row["kind"] == "component")
                .filter_map(|row| row["id"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_pack_answers_of_the_authority_model_and_locate_read_as_row_ids_and_nearest_components() {
        let model = br#"{"contract":"fgos.v1","data":{"components":[{"id":"documentation"}],"contracts":[{"id":"CTR001"}],"doors":[{"slug":"one-door"}]}}"#;
        let ids = super::model_row_ids(model).unwrap();
        assert_eq!(
            ids.into_iter().collect::<Vec<_>>(),
            ["CTR001", "documentation", "one-door"]
        );
        let locate = br#"{"contract":"fgos.v1","data":{"matches":[{"kind":"component","id":"documentation"},{"kind":"contract","id":"CTR001"}]}}"#;
        assert_eq!(super::nearest_row_ids(locate), ["documentation"]);
        assert!(super::model_row_ids(b"not json").is_none());
    }

    #[test]
    fn a_test_binary_that_dies_is_named_beside_the_failures_the_trunk_already_has() {
        let trunk = "test a::red ... FAILED\nerror: test failed, to rerun pass `-p x --lib`\n";
        let branch = format!(
            "{trunk}\nCaused by:\n  process didn't exit successfully: `/w/x-1f` (signal: 6, SIGABRT)\n"
        );
        let known = super::failing_names(trunk);
        let new: Vec<_> = super::failing_names(&branch)
            .into_iter()
            .filter(|name| !known.contains(name))
            .collect();
        assert_eq!(
            new,
            ["error: test failed, to rerun pass `-p x --lib` died (signal: 6, SIGABRT)"]
        );
    }
}
