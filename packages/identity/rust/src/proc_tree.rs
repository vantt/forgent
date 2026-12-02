//! Process-tree port and its OS drivers. The rule asks only for a process's
//! parent, session and controlling tty; it never names a terminal program.

/// What the rule needs to know about one process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcStat {
    pub ppid: u32,
    pub session: u32,
    /// Controlling terminal device number; 0 means none.
    pub tty_nr: i64,
}

/// Port to the OS process table. `None` means the process cannot be read
/// (gone, hidden, or the platform has no way to ask).
pub trait ProcessTree {
    fn stat(&self, pid: u32) -> Option<ProcStat>;
    /// The kernel's short command name of `pid` (Linux `comm`); `None` when
    /// unreadable or the platform has no such read.
    fn comm(&self, _pid: u32) -> Option<String> {
        None
    }
}

/// Linux driver: one `/proc/<pid>/stat` read through `fgos-process`, the
/// crate that owns the parser.
#[cfg(target_os = "linux")]
struct FactsTree;

#[cfg(target_os = "linux")]
impl ProcessTree for FactsTree {
    fn stat(&self, pid: u32) -> Option<ProcStat> {
        let relation = fgos_process::facts::relation_of(fgos_process::ProcId(pid))?;
        Some(ProcStat {
            ppid: relation.parent,
            session: relation.session,
            tty_nr: relation.tty_nr,
        })
    }

    fn comm(&self, pid: u32) -> Option<String> {
        fgos_process::facts::command_name_of(fgos_process::ProcId(pid))
    }
}

/// Other unix driver: no portable way to walk parents or read the tty, so
/// only the session is known and the rule falls to the session step.
#[cfg(all(unix, not(target_os = "linux")))]
struct SessionOnlyTree;

#[cfg(all(unix, not(target_os = "linux")))]
impl ProcessTree for SessionOnlyTree {
    fn stat(&self, pid: u32) -> Option<ProcStat> {
        // SAFETY: getsid only reads the kernel's process table.
        let sid = unsafe { libc::getsid(pid as libc::pid_t) };
        (sid > 0).then_some(ProcStat {
            ppid: 0,
            session: sid as u32,
            tty_nr: 0,
        })
    }
}

/// Windows driver: nothing is readable, so the caller stays unresolved.
#[cfg(not(unix))]
struct UnreadableTree;

#[cfg(not(unix))]
impl ProcessTree for UnreadableTree {
    fn stat(&self, _pid: u32) -> Option<ProcStat> {
        None
    }
}

/// The driver for the platform this binary runs on.
pub fn os_process_tree() -> Box<dyn ProcessTree> {
    #[cfg(target_os = "linux")]
    return Box::new(FactsTree);
    #[cfg(all(unix, not(target_os = "linux")))]
    return Box::new(SessionOnlyTree);
    #[cfg(not(unix))]
    return Box::new(UnreadableTree);
}

/// Whether this process runs confined, read from the operating system. Inside every fgOS bwrap launch (workers and
/// confined heads alike) the process is in a fresh PID namespace whose pid 1 is the fgOS gate, command line
/// `<host bin> internal gate ...`. So: the machine's initial PID namespace is `Some(false)`; a non-initial namespace
/// whose pid 1 is the gate is `Some(true)`; any other non-initial namespace (a Docker, podman or devcontainer
/// namespace) or an unreadable fact is `None`, and the caller keeps its named fallback. A process cannot replace
/// pid 1 of its namespace or leave the namespace, and unsetting an environment variable does not move it; a worker
/// that makes its own nested namespace with another pid 1 reads `None` and falls to the marker.
pub fn confined_by_os() -> Option<bool> {
    #[cfg(target_os = "linux")]
    {
        let ns = fgos_process::facts::pid_ns();
        if ns.id == "unknown" {
            return None;
        }
        if ns.is_initial {
            return Some(false);
        }
        let init = fgos_process::facts::view_of(
            fgos_process::ProcId(1),
            &fgos_process::facts::ScanFilter::default(),
        )?;
        gate_is_pid_1(&init.cmdline?).then_some(true)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Whether an argument vector is the fgOS gate: `<program> internal gate ...`.
#[cfg(target_os = "linux")]
fn gate_is_pid_1(argv: &[String]) -> bool {
    argv.get(1).map(String::as_str) == Some("internal")
        && argv.get(2).map(String::as_str) == Some("gate")
}

#[cfg(all(test, target_os = "linux"))]
mod gate_argv_tests {
    use super::gate_is_pid_1;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn only_an_argv_of_host_internal_gate_is_the_gate() {
        assert!(gate_is_pid_1(&argv(&[
            "/opt/fgos/bin/fgos",
            "internal",
            "gate",
            "--protocol",
            "1"
        ])));
        assert!(!gate_is_pid_1(&argv(&["/sbin/init"])));
        assert!(!gate_is_pid_1(&argv(&["fgos", "internal", "other"])));
        assert!(!gate_is_pid_1(&argv(&["internal", "gate"])));
        assert!(!gate_is_pid_1(&[]));
    }
}
