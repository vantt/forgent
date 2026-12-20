//! Windows driver of the detached child: the same contract as `mapped::spawn_detached` on Unix.

use std::ffi::OsString;
use std::io;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};

/// Start `argv` as a child nobody waits for. It has no console of the caller (`DETACHED_PROCESS`, so no window and no
/// console handle is shared) and leads its own process group (a Ctrl-C or Ctrl-Break aimed at the caller's group never
/// reaches it); it reads nothing, writes its output to `log` (opened append, created if missing) or to nowhere without
/// one, and keeps the caller's environment, minus the variables named in `env_remove` and plus `env`. Returns the
/// child's pid and drops the handle at once, so the child outlives the caller.
pub fn spawn_detached(
    argv: &[OsString],
    cwd: &std::path::Path,
    env: &[(OsString, OsString)],
    env_remove: &[&str],
    log: Option<&std::path::Path>,
) -> io::Result<u32> {
    if argv.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "argv is empty"));
    }
    let (out, err) = match log {
        Some(path) => {
            let file = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)?;
            (Stdio::from(file.try_clone()?), Stdio::from(file))
        }
        None => (Stdio::null(), Stdio::null()),
    };
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .current_dir(cwd)
        .env_remove(crate::containment::WATCH_ENV)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    for name in env_remove {
        command.env_remove(name);
    }
    command.envs(env.iter().map(|(key, value)| (key, value)));
    command.spawn().map(|child| child.id())
}
