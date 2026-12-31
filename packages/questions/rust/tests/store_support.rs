//! Shared fixtures of the `store_*` tests: an in-memory log, a fixed caller, a temp checkout that is a real
//! Git repository with a plan and a discussion, and a valid decision question.
#![allow(dead_code)]

use fgos_questions::caller::{Caller, CallerSource};
use fgos_questions::facts::Facts;
use fgos_questions::store::{LoggedEvent, QuestionLog};
use fgos_questions::usecase::Questions;
use fgos_questions::Refusal;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Once;

#[derive(Default)]
pub struct MemLog {
    pub events: RefCell<Vec<LoggedEvent>>,
}

impl QuestionLog for MemLog {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.events.borrow_mut().push(LoggedEvent {
            event_type: event_type.to_owned(),
            payload,
        });
        Ok(())
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        Ok(self.events.borrow().clone())
    }

    /// Stands for the Store's own platform list, so the unsupported-platform proof stays reachable.
    fn platform_supported(&self) -> bool {
        cfg!(any(
            target_os = "linux",
            target_os = "macos",
            target_os = "windows"
        ))
    }
}

pub struct Fixed(pub Result<Caller, Refusal>);

impl CallerSource for Fixed {
    fn caller(&self) -> Result<Caller, Refusal> {
        self.0.clone()
    }
}

pub fn caller(session: &str, handle: &str, roles: &[&str], is_agent: bool) -> Caller {
    Caller {
        session_id: session.into(),
        handle: handle.into(),
        roles: roles.iter().map(|r| (*r).into()).collect(),
        persona: None,
        pane: None,
        machine: "m-1".into(),
        is_agent,
    }
}

/// An agent session holding the `head:` role of `role`.
pub fn head(session: &str, role: &str) -> Caller {
    caller(session, &format!("{session}-handle"), &[role], true)
}

/// The owner at a terminal: no agent among the ancestors, no role.
pub fn owner() -> Caller {
    caller("m-1/owner", "owner-terminal", &[], false)
}

static STATE: Once = Once::new();
static NEXT: AtomicU32 = AtomicU32::new(0);

fn scratch(label: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-questions-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Pins the Git driver's state root to a private directory, once for the test process.
fn pin_state_root() {
    STATE.call_once(|| {
        let root = scratch("state");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        std::env::set_var("FGOS_STATE_ROOT", &root);
    });
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

pub struct Checkout {
    pub root: PathBuf,
    pub cache: PathBuf,
}

impl Drop for Checkout {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// A repository with one commit holding `plans/p/plan.md`, `plans/p/phase-01-x.md` and the discussions `d` and `other`.
pub fn checkout() -> Checkout {
    pin_state_root();
    let root = scratch("repo");
    git(&root, &["init", "-q", "-b", "work"]);
    git(&root, &["config", "fgos.machineid", "m-test"]);
    for (path, text) in [
        ("plans/p/plan.md", "plan\n"),
        ("plans/p/phase-01-x.md", "phase\n"),
        ("plans/discussions/ds-aaaaaaaaaa-d/QUESTIONS.md", "q\n"),
        ("plans/discussions/ds-bbbbbbbbbb-other/QUESTIONS.md", "q\n"),
    ] {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "init"]);
    let cache = root.join(".fgos/cache");
    Checkout { root, cache }
}

/// In-crate fake of the `Facts` port: a fixed clock, counted ids, the role shapes the Identity rule accepts
/// (`lead:`, `work:` or `head:` and a name; a head name is lower case) and a fixed branch and commit.
pub struct TestFacts;

pub static FACTS: TestFacts = TestFacts;
static MINTED: AtomicU32 = AtomicU32::new(0);

impl Facts for TestFacts {
    fn now(&self) -> String {
        "2026-11-18T10:00:00.000Z".into()
    }

    fn mint_question_id(&self) -> Result<String, String> {
        Ok(format!("q-t{}", MINTED.fetch_add(1, Ordering::SeqCst)))
    }

    fn role_problem(&self, role: &str) -> Option<&'static str> {
        let name = ["lead:", "work:", "head:"]
            .iter()
            .find_map(|prefix| role.strip_prefix(prefix).map(|name| (*prefix, name)));
        let valid = name.is_some_and(|(prefix, name)| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                && (prefix != "head:" || !name.bytes().any(|b| b.is_ascii_uppercase()))
        });
        (!valid).then_some("invalid-identifier")
    }

    fn machine_names(&self) -> Vec<String> {
        [
            "fg-server-sqs7es",
            "fg-server",
            "fg-server2-jdp2bv",
            "fg-server2",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn checkout_head(&self, _root: &Path) -> Result<(String, String), String> {
        Ok((
            "work".into(),
            "abcdef0123456789abcdef0123456789abcdef01".into(),
        ))
    }

    fn replace_file(&self, dir: &Path, file: &str, bytes: &[u8]) -> Result<(), String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(file), bytes).map_err(|e| e.to_string())
    }
}

/// `TestFacts` for a checkout that sits on the branch `.0` instead of `work`.
pub struct OnBranch(pub &'static str);

/// [`OnBranch`] whose caller's roles hold the claim of the discussion directory `.1`.
pub struct Claiming(pub OnBranch, pub &'static str);

impl Facts for Claiming {
    fn now(&self) -> String {
        self.0.now()
    }

    fn mint_question_id(&self) -> Result<String, String> {
        self.0.mint_question_id()
    }

    fn role_problem(&self, role: &str) -> Option<&'static str> {
        self.0.role_problem(role)
    }

    fn machine_names(&self) -> Vec<String> {
        self.0.machine_names()
    }

    fn checkout_head(&self, root: &Path) -> Result<(String, String), String> {
        self.0.checkout_head(root)
    }

    fn replace_file(&self, dir: &Path, file: &str, bytes: &[u8]) -> Result<(), String> {
        self.0.replace_file(dir, file, bytes)
    }

    fn claimed_discussions(&self, _: &Path, roles: &[String]) -> Vec<String> {
        match roles.is_empty() {
            true => Vec::new(),
            false => vec![self.1.to_owned()],
        }
    }
}

impl Facts for OnBranch {
    fn now(&self) -> String {
        FACTS.now()
    }

    fn mint_question_id(&self) -> Result<String, String> {
        FACTS.mint_question_id()
    }

    fn role_problem(&self, role: &str) -> Option<&'static str> {
        FACTS.role_problem(role)
    }

    fn machine_names(&self) -> Vec<String> {
        FACTS.machine_names()
    }

    fn checkout_head(&self, root: &Path) -> Result<(String, String), String> {
        FACTS
            .checkout_head(root)
            .map(|(_, commit)| (self.0.to_owned(), commit))
    }

    fn replace_file(&self, dir: &Path, file: &str, bytes: &[u8]) -> Result<(), String> {
        FACTS.replace_file(dir, file, bytes)
    }
}

/// `wired`, with the checkout on the branch `facts` names.
pub fn wired_on<'a>(
    log: &'a dyn QuestionLog,
    who: &'a Fixed,
    checkout: &'a Checkout,
    facts: &'a OnBranch,
) -> Questions<'a> {
    Questions {
        facts,
        ..wired(log, who, checkout)
    }
}

pub fn wired<'a>(
    log: &'a dyn QuestionLog,
    who: &'a Fixed,
    checkout: &'a Checkout,
) -> Questions<'a> {
    Questions {
        log,
        caller: who,
        facts: &FACTS,
        checkout: &checkout.root,
        cache_dir: &checkout.cache,
    }
}

pub fn option(label: &str, recommended: bool) -> Value {
    json!({ "label": label, "does": "d", "gain": "g", "harm": "h", "cost": "c", "recommended": recommended })
}

/// A decision question that passes every rule.
pub fn input(reference: &str) -> Value {
    json!({
        "stage": "planning",
        "ref": reference,
        "headline": "Which store do we use?",
        "blocks": "plan p phase 3",
        "parts": {
            "what": "choose a store",
            "cause": "two stores exist",
            "options": [option("A", true), option("B", false)],
            "recommendation": "A",
            "default": "Without an answer the asker keeps store A for this plan.",
            "scope": { "allows": "A for this plan", "forbids": "changing other plans" }
        }
    })
}

pub fn ask_as(log: &MemLog, who: Caller, checkout: &Checkout, input: &Value) -> String {
    let who = Fixed(Ok(who));
    wired(log, &who, checkout).ask(input).unwrap().value
}
