use fgos_process::spawn::run_bounded;
use std::path::{Path, PathBuf};

fn installation_root(root: &Path) -> PathBuf {
    root.join(".fgos").join("installation")
}

fn shim_path(root: &Path) -> PathBuf {
    installation_root(root).join("bin").join("fgos")
}

fn probe_once(shim: &Path, args: &[String]) -> bool {
    run_bounded(shim.as_os_str(), args).is_ok()
}

pub fn probe(root: &Path) -> bool {
    let shim = shim_path(root);
    probe_once(&shim, &[])
}

pub fn reset_hard(dirs: &[PathBuf]) {
    let p = dirs.iter().map(|d| d.join("git")).find(|p| p.exists()).unwrap_or(PathBuf::from("fgos"));
    let _ = std::process::Command::new(p).arg("reset").arg("--hard").status();
}
