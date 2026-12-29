//! A stand-in for a release's host (`<release>/bin/fgos scheduler pulse --dir <project>`), for the tools a job
//! needs, and for an `fgosd` that dies at once. What a pulse does is named by files in the project.

use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["scheduler", "pulse", "--dir", project] => pulse(Path::new(project)),
        ["run"] => return part(),
        ["session"] => std::thread::sleep(Duration::from_secs(600)),
        ["--version"] => println!("stand-in"),
        _ => return ExitCode::FAILURE,
    }
    ExitCode::SUCCESS
}

/// A part of fgOS, run in the directory of `fgosd`'s files. `part-mode` there names what it does: `die` ends at
/// once, `stubborn` stays when asked to stop.
fn part() -> ExitCode {
    let mode = std::fs::read_to_string("part-mode").unwrap_or_default();
    if mode == "die" {
        eprintln!("the stand-in part dies");
        return ExitCode::FAILURE;
    }
    println!("ready");
    std::io::stdout().flush().expect("flushed");
    let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
    if mode == "stubborn" {
        std::thread::sleep(Duration::from_secs(600));
    }
    ExitCode::SUCCESS
}

fn pulse(project: &Path) {
    let me = std::env::current_exe().expect("own path");
    // Which release ran: its directory is two levels above the binary.
    let release = me
        .parent()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .expect("a release directory")
        .to_string_lossy()
        .into_owned();
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after 1970")
        .as_millis();
    let mut pulses = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(project.join("pulses"))
        .expect("the project is writable");
    // One write: the test reads while pulses append.
    let line = format!("{at} {} {release}\n", std::process::id());
    pulses.write_all(line.as_bytes()).expect("written");

    let variables: Vec<String> = std::env::vars()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    std::fs::write(project.join("environment"), variables.join("\n")).expect("written");
    let tools: Vec<&str> = ["node", "claude", "herdr"]
        .into_iter()
        .filter(|tool| {
            Command::new(tool)
                .arg("--version")
                .output()
                .is_ok_and(|output| output.status.success())
        })
        .collect();
    std::fs::write(project.join("tools"), tools.join(" ")).expect("written");

    if project.join("start-session").exists() && !project.join("session").exists() {
        let session = session(&me).expect("a session starts");
        std::fs::write(project.join("session"), session.to_string()).expect("written");
    }
    if let Ok(seconds) = std::fs::read_to_string(project.join("hang")) {
        std::thread::sleep(Duration::from_secs(seconds.trim().parse().unwrap_or(600)));
    }
}

/// A process that outlives the pulse, as an agent session does: a group of its own, no stream of the pulse.
fn session(me: &Path) -> std::io::Result<u32> {
    let mut command = Command::new(me);
    command
        .arg("session")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0200);
    command.spawn().map(|child| child.id())
}
