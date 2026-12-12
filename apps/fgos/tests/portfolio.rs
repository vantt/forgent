//! Proofs for the host's `portfolio::question_ports` caller door (`IdentityCaller`, `caller_is_agent`, and `build`).
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "../src/wiring/authority_model_dir.rs"]
mod authority_model_dir;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;

use fgos_identity::{ProcStat, ProcessTree};
use portfolio::question_ports::{caller_is_agent, IdentityCaller};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

struct UnreadableTree;

impl ProcessTree for UnreadableTree {
    fn stat(&self, _pid: u32) -> Option<ProcStat> {
        None
    }
    fn comm(&self, _pid: u32) -> Option<String> {
        None
    }
}

struct ReadableNoAgentTree {
    pid: u32,
}

impl ProcessTree for ReadableNoAgentTree {
    fn stat(&self, pid: u32) -> Option<ProcStat> {
        (pid == self.pid).then_some(ProcStat {
            ppid: 0,
            session: pid,
            tty_nr: 0,
        })
    }
    fn comm(&self, pid: u32) -> Option<String> {
        (pid == self.pid).then(|| "bash".to_owned())
    }
}

struct AgentAncestorTree {
    pid: u32,
}

impl ProcessTree for AgentAncestorTree {
    fn stat(&self, pid: u32) -> Option<ProcStat> {
        if pid == self.pid {
            Some(ProcStat {
                ppid: 999,
                session: 999,
                tty_nr: 0,
            })
        } else if pid == 999 {
            Some(ProcStat {
                ppid: 0,
                session: 999,
                tty_nr: 0,
            })
        } else {
            None
        }
    }
    fn comm(&self, pid: u32) -> Option<String> {
        if pid == self.pid {
            Some("fgos".to_owned())
        } else if pid == 999 {
            Some("claude".to_owned())
        } else {
            None
        }
    }
}

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch(label: &str) -> TempDir {
    let dir = std::env::temp_dir().join(format!("fgos-portfolio-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    TempDir(fs::canonicalize(dir).unwrap())
}

fn run_in_child(test_name: &str, body: impl FnOnce()) {
    const CHILD: &str = "FGOS_PORTFOLIO_TEST_CHILD";
    if std::env::var_os(CHILD).as_deref() == Some(std::ffi::OsStr::new(test_name)) {
        body();
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, test_name)
        .env_remove("FGOS_HEAD_PERSONA")
        .env_remove("FGOS_SESSION_ID")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .env_remove("CODEX_THREAD_ID")
        .env_remove("PI_SESSION_ID")
        .env_remove("FGOS_STATE_ROOT")
        .env_remove("FGOS_STATE_HOME")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "child test {test_name} failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn register_session(state_root: &std::path::Path, session: &str, roles: &[String]) {
    let pid = std::process::id();
    let head = fgos_identity::HeadRef {
        pid,
        start_time: fgos_process::facts::identity_of(fgos_process::ProcId(pid))
            .unwrap()
            .start_time,
    };
    let key = fgos_identity::WriterKey {
        source: "FGOS_SESSION_ID",
        value: session,
    };
    fgos_identity::directory::register_writer(state_root, None, &key, &head, roles, false, None)
        .unwrap();
}

#[test]
fn caller_is_agent_fails_closed_when_process_table_is_unreadable() {
    let pid = std::process::id();
    assert!(
        caller_is_agent(&UnreadableTree, pid),
        "unreadable process table must fail closed as an agent, never a person"
    );
    assert!(
        !caller_is_agent(&ReadableNoAgentTree { pid }, pid),
        "readable own pid with no agent ancestor must not be classified as an agent"
    );
    assert!(
        caller_is_agent(&AgentAncestorTree { pid }, pid),
        "agent CLI in process ancestry must be classified as an agent"
    );
}

#[test]
fn head_role_session_with_no_agent_ancestor_is_an_agent() {
    run_in_child(
        "head_role_session_with_no_agent_ancestor_is_an_agent",
        || {
            let dir = scratch("head-role");
            fgos_identity::machine::mint_here(&dir.0).unwrap();
            let pid = std::process::id();
            std::env::remove_var("FGOS_HEAD_PERSONA");

            for (session, role) in [
                ("att-head-role", "head:shaper-bob"),
                ("att-lead-role", "lead:P09"),
                ("att-work-role", "work:tsk-1234567890"),
            ] {
                register_session(&dir.0, session, &[role.to_owned()]);
                std::env::set_var("FGOS_SESSION_ID", session);
                let caller = IdentityCaller {
                    state_root: dir.0.clone(),
                    pid,
                    pane: None,
                }
                .caller_with_tree(&ReadableNoAgentTree { pid })
                .unwrap();
                assert!(
                    caller.is_agent,
                    "role {role} must raise caller to agent even with no agent ancestor"
                );
                assert_eq!(caller.roles, vec![role.to_owned()]);
                assert_eq!(caller.persona, None);

                // Agent ancestor never lowers.
                let with_ancestor = IdentityCaller {
                    state_root: dir.0.clone(),
                    pid,
                    pane: None,
                }
                .caller_with_tree(&AgentAncestorTree { pid })
                .unwrap();
                assert!(with_ancestor.is_agent);
            }
        },
    );
}

#[test]
fn session_with_head_persona_and_no_agent_ancestor_is_an_agent() {
    run_in_child(
        "session_with_head_persona_and_no_agent_ancestor_is_an_agent",
        || {
            let dir = scratch("head-persona");
            fgos_identity::machine::mint_here(&dir.0).unwrap();
            let pid = std::process::id();
            register_session(&dir.0, "att-persona-only", &[]);
            std::env::set_var("FGOS_SESSION_ID", "att-persona-only");
            std::env::set_var("FGOS_HEAD_PERSONA", "shaper");

            let caller = IdentityCaller {
                state_root: dir.0.clone(),
                pid,
                pane: None,
            }
            .caller_with_tree(&ReadableNoAgentTree { pid })
            .unwrap();
            assert!(
                caller.is_agent,
                "FGOS_HEAD_PERSONA must raise caller to agent even with no roles and no agent ancestor"
            );
            assert_eq!(caller.persona.as_deref(), Some("shaper"));
            assert!(caller.roles.is_empty());
        },
    );
}

#[test]
fn plain_registered_session_with_readable_own_pid_and_no_agent_ancestor_is_a_person() {
    run_in_child(
        "plain_registered_session_with_readable_own_pid_and_no_agent_ancestor_is_a_person",
        || {
            let dir = scratch("plain-person");
            fgos_identity::machine::mint_here(&dir.0).unwrap();
            let pid = std::process::id();
            register_session(&dir.0, "att-plain-person", &[]);
            std::env::set_var("FGOS_SESSION_ID", "att-plain-person");
            std::env::remove_var("FGOS_HEAD_PERSONA");

            let caller = IdentityCaller {
                state_root: dir.0.clone(),
                pid,
                pane: None,
            }
            .caller_with_tree(&ReadableNoAgentTree { pid })
            .unwrap();
            assert!(
                !caller.is_agent,
                "plain registered session with readable own pid and no agent ancestor must be a person"
            );
            assert!(caller.roles.is_empty());
            assert_eq!(caller.persona, None);

            // Agent ancestor still raises a plain session to agent.
            let under_agent = IdentityCaller {
                state_root: dir.0.clone(),
                pid,
                pane: None,
            }
            .caller_with_tree(&AgentAncestorTree { pid })
            .unwrap();
            assert!(under_agent.is_agent);
        },
    );
}
