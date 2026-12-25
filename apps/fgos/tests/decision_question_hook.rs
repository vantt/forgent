//! The native `hook decision-question` kind as a process, over the answers recorded from the Node hook
//! (`packages/questions/contracts/decision-question-vectors.v1.json`): each payload, in the standard and the agy
//! protocol, with the transcript it names, gets the exact exit code and streams. Which texts carry the template is
//! owned by `packages/questions/rust/tests/free_text.rs`; a panicking verdict by the wiring module's unit test.
#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn every_recorded_hook_payload_gets_the_answer_the_node_hook_gave() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/questions/contracts/decision-question-vectors.v1.json");
    let vectors: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-decision-question-hook-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cases = vectors["hook"].as_array().unwrap();
    assert!(cases.len() >= 30);
    for (index, case) in cases.iter().enumerate() {
        let mut stdin = case["stdin"].as_str().unwrap().to_owned();
        if let Some(transcript) = case["transcript"].as_str() {
            let file = dir.join(format!("{index}.jsonl"));
            fs::write(&file, transcript).unwrap();
            stdin = stdin.replace("{transcript}", &file.display().to_string());
        }
        let flags: Vec<&str> = case["flags"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f.as_str().unwrap())
            .collect();
        let mut child = Command::new(env!("CARGO_BIN_EXE_fgos"))
            .args(["hook", "decision-question"])
            .args(&flags)
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("FGOS_HEAD_REQUEST_SOCKET")
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let answer = &case["answer"];
        assert_eq!(
            (
                out.status.code().unwrap(),
                String::from_utf8_lossy(&out.stdout).into_owned(),
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ),
            (
                answer["exitCode"].as_i64().unwrap() as i32,
                answer["stdout"].as_str().unwrap().to_owned(),
                answer["stderr"].as_str().unwrap().to_owned(),
            ),
            "{}",
            case["name"]
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
