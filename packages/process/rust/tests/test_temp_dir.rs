//! `test_support::temp_dir`: what a test leaves there does not outlive its process. No other test exits a
//! process to look, so this one starts itself again as that process.

use fgos_process::test_support::temp_dir;

const NAME: &str = "what_a_test_process_leaves_in_its_temp_dir_is_gone_when_it_exits";
const CHILD: &str = "FGOS_TEST_TEMP_DIR_CHILD";

#[test]
fn what_a_test_process_leaves_in_its_temp_dir_is_gone_when_it_exits() {
    if std::env::var_os(CHILD).is_some() {
        let left = temp_dir().join("left");
        std::fs::create_dir(&left).unwrap();
        let mut read_only = std::fs::metadata(&left).unwrap().permissions();
        read_only.set_readonly(true);
        std::fs::set_permissions(&left, read_only).unwrap();
        println!("made {}", temp_dir().display());
        return;
    }
    let test = module_path!().split_once("::").map_or_else(
        || NAME.to_owned(),
        |(_, module)| format!("{module}::{NAME}"),
    );
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child.args(["--exact", &test, "--nocapture"]);
    child.envs([(CHILD, "1")]);
    let out = child.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let made = stdout
        .lines()
        .find_map(|line| line.split_once("made ").map(|(_, path)| path))
        .unwrap_or_else(|| panic!("the child made nothing: {stdout}"));
    assert!(out.status.success(), "{stdout}");
    assert!(!std::path::Path::new(made).exists(), "{made} is left");
}
