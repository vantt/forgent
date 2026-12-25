//! A child that leads its own session still gets the files it was handed, on every unix: the child's
//! standard output is a file the caller opened, and a mapped slot reaches it.
#![cfg(unix)]

use std::fs::{self, File};
use std::os::fd::AsRawFd;

use fgos_process::mapped::{spawn_mapped, MappedLead, MappedSpawn, MappedStdio};
use fgos_process::FdSlot;

#[test]
fn a_session_leader_writes_to_the_file_it_was_given_and_reads_the_slot_it_was_mapped() {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-session-stdio-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let out = File::create(dir.join("out")).unwrap();
    let slot = File::create(dir.join("slot")).unwrap();
    let request = MappedSpawn {
        argv: vec![
            "/bin/sh".into(),
            "-c".into(),
            "echo out; echo mapped >&3".into(),
        ],
        env: vec![],
        clear_env: true,
        cwd: None,
        lead: MappedLead::Session,
        stdio: [
            MappedStdio::Null,
            MappedStdio::File(&out),
            MappedStdio::Null,
        ],
    };
    let mut child = spawn_mapped(&request, &[(FdSlot(3), &slot)]).expect("a session leader starts");
    assert!(child.wait().unwrap().success());
    assert_eq!(fs::read_to_string(dir.join("out")).unwrap(), "out\n");
    assert_eq!(fs::read_to_string(dir.join("slot")).unwrap(), "mapped\n");
    assert!(out.as_raw_fd() >= 0, "the caller keeps its own descriptors");
    fs::remove_dir_all(&dir).unwrap();
}
