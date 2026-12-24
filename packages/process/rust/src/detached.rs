//! Windows driver of the detached child: the same contract as `mapped::spawn_detached` on Unix.

use crate::platform::windows_spawn::{spawn, ChildStdio, SpawnSpec};
use std::ffi::{OsStr, OsString};
use std::io;
use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW};

/// Start `argv` as a child nobody waits for. It has no console of the caller: it gets its own hidden one
/// (`CREATE_NO_WINDOW`), so a console program it starts inherits that one instead of opening a window. It leads its own process group (a Ctrl-C or Ctrl-Break aimed at the caller's group never
/// reaches it); it reads nothing, writes its output to `log` (opened append, created if missing) or to nowhere without
/// one, and keeps the caller's environment, minus the variables named in `env_remove` and plus `env`. Returns the
/// child's pid and drops the handle at once, so the child outlives the caller.
///
/// The child inherits the handles of its own three streams and no other handle of the caller (the spawn port's handle
/// list), so it never keeps open a pipe the caller's own output goes through: a reader of the caller's stdout sees the
/// end of the stream when the caller exits, not when the child does.
pub fn spawn_detached(
    argv: &[OsString],
    cwd: &std::path::Path,
    env: &[(OsString, OsString)],
    env_remove: &[&str],
    log: Option<&std::path::Path>,
) -> io::Result<u32> {
    let Some((program, args)) = argv.split_first() else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "argv is empty"));
    };
    let (out, err) = match log {
        Some(path) => {
            let file = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)?;
            (ChildStdio::File(file.try_clone()?), ChildStdio::File(file))
        }
        None => (ChildStdio::Null, ChildStdio::Null),
    };
    // Windows names its variables without regard to case.
    let same = |a: &OsStr, b: &OsStr| a.eq_ignore_ascii_case(b);
    let dropped = |name: &OsStr| {
        same(name, OsStr::new(crate::containment::WATCH_ENV))
            || env_remove.iter().any(|gone| same(name, OsStr::new(gone)))
    };
    let mut child_env: Vec<(OsString, OsString)> = std::env::vars_os()
        .filter(|(name, _)| !dropped(name) && !env.iter().any(|(set, _)| same(set, name)))
        .collect();
    child_env.extend(env.iter().filter(|(name, _)| !dropped(name)).cloned());
    let child = spawn(SpawnSpec {
        program: program.clone(),
        args: args.to_vec(),
        cwd: Some(cwd.to_path_buf()),
        env: Some(child_env),
        creation_flags: CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP,
        stdin: ChildStdio::Null,
        stdout: out,
        stderr: err,
    })?;
    Ok(child.id())
}
