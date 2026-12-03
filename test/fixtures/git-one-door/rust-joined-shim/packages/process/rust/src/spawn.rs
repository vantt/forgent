use std::ffi::OsStr;
use std::process::Command;

pub fn run_bounded<S: AsRef<OsStr>>(program: impl AsRef<OsStr>, args: &[S]) -> std::io::Result<std::process::Output> {
    let mut command = Command::new(program);
    command.args(args).output()
}
