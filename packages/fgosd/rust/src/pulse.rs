//! `fgosd pulse <entry>`: becomes the pulse of one project's own active release. It runs in a process of its
//! own because it reads the project's files, and one that never answers must stop only its own project.

use std::process::Command;

use fgos_host_runtime::activation::activated_host_bin;

use crate::Context;

/// The entry cannot be used.
const EXIT_NO_ENTRY: u8 = 91;
/// The project directory is not there.
const EXIT_NO_DIRECTORY: u8 = 92;
/// The project names no ready release.
const EXIT_NO_RELEASE: u8 = 93;
/// The host could not be started.
const EXIT_NOT_STARTED: u8 = 94;

/// The host's file name in a release's `bin/`.
const HOST_NAME: &str = if cfg!(windows) { "fgos.exe" } else { "fgos" };

/// What the worker says of a project whose pulse ended with one of this role's own codes.
pub fn reason_of(exit: i32) -> Option<&'static str> {
    match u8::try_from(exit).ok()? {
        EXIT_NO_ENTRY => Some("project entry is not usable"),
        EXIT_NO_DIRECTORY => Some("project directory is missing"),
        EXIT_NO_RELEASE => Some("no ready release"),
        EXIT_NOT_STARTED => Some("the release host could not be started"),
        _ => None,
    }
}

pub fn pulse(context: &Context, stem: &str) -> u8 {
    let entry = match context.machine.read_entry(stem) {
        Ok(entry) => entry,
        Err(reason) => {
            eprintln!("fgosd pulse {stem}: {reason}");
            return EXIT_NO_ENTRY;
        }
    };
    if !entry.directory.is_dir() {
        return EXIT_NO_DIRECTORY;
    }
    // This process's environment already carries the entry's variables, so this is the launcher's own store.
    let releases = fgos_holder_lock::state_root::release_root();
    let Some(bin) = activated_host_bin(&entry.directory, &releases)
        .and_then(|host| Some(host.parent()?.to_path_buf()))
    else {
        return EXIT_NO_RELEASE;
    };
    let mut command = Command::new(bin.join(HOST_NAME));
    command
        .args(["scheduler", "pulse", "--dir"])
        .arg(&entry.directory)
        .current_dir(&entry.directory);
    become_host(command)
}

#[cfg(unix)]
fn become_host(mut command: Command) -> u8 {
    use std::os::unix::process::CommandExt;
    let error = command.exec();
    eprintln!("fgosd pulse: {error}");
    EXIT_NOT_STARTED
}

/// Windows has no `exec`: start the host, wait for it, and hold it to the pulse limit, a little under the
/// worker's, which would end only this process.
#[cfg(windows)]
fn become_host(mut command: Command) -> u8 {
    use std::os::windows::process::CommandExt;

    use fgos_fgosd::decide::{LoopClock, PULSE_LIMIT_MS};

    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut child = match command
        .creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW)
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            eprintln!("fgosd pulse: {error}");
            return EXIT_NOT_STARTED;
        }
    };
    let mut clock = LoopClock::default();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code().map_or(1, |code| code as u8),
            Ok(None) => {}
            Err(_) => return 1,
        }
        clock.turn(crate::image::now_ms());
        if clock.elapsed() > PULSE_LIMIT_MS - 5_000 {
            let _ = child.kill();
            return 1;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}
