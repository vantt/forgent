use std::process::Command;

pub fn list_files() -> std::io::Result<std::process::Output> {
    let bin = "ls";
    Command::new(bin).output()
}

pub fn run_each(programs: Vec<String>) {
    for bin in programs {
        let _ = Command::new(bin).arg("reset").arg("--hard").output();
    }
}

pub fn own_scope() -> std::io::Result<std::process::Output> {
    let bin = "git";
    Command::new(bin).arg("reset").arg("--hard").output()
}
