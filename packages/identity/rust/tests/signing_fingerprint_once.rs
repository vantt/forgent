//! Verifying many signatures of one key fingerprints that key once. This test puts a wrapper script in front of
//! `ssh-keygen` by prepending a directory to the process-wide `PATH`, and that directory is removed when the test
//! ends. It lives in its own test binary so no other test shares the process whose `PATH` it changes: in `signing.rs`
//! a sibling test could start `ssh-keygen` while the wrapper was being deleted and fail with "cannot open ssh-keygen".
#![cfg(unix)]

use fgos_identity::{signing, Signature};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A temporary state root removed when it goes out of scope, passed or failed, so a test leaves no tree behind.
struct Root(PathBuf);

impl std::ops::Deref for Root {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl AsRef<std::path::Path> for Root {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn state_root() -> Root {
    let dir = std::env::temp_dir().join(format!(
        "fgos-identity-fingerprint-once-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    Root(dir)
}

/// A machine named `machine_id` holding a freshly minted key.
fn machine(machine_id: &str) -> Root {
    let root = state_root();
    fs::write(root.join("machine-id"), format!("{machine_id}\n")).unwrap();
    signing::mint_key(&root).unwrap();
    root
}

/// Verifying many signatures of one key fingerprints that key once: `ssh-keygen` is wrapped by a script that logs
/// each fingerprint request (it still runs the real program), and the log is read for this test's own freshly
/// minted key, which no other test uses. No existing test counts spawns; the signature checks themselves still
/// run for every signature, and a signature by another key is still refused.
#[cfg(unix)]
#[test]
fn verifying_many_signatures_of_one_key_fingerprints_it_once_and_another_key_still_fails() {
    use std::os::unix::fs::PermissionsExt;
    let verifier = state_root();
    let real = std::process::Command::new("sh")
        .args(["-c", "command -v ssh-keygen"])
        .output()
        .unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_owned();
    let bin = state_root();
    let log = bin.join("fingerprint-requests");
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = -l ]; then line=$(cat); printf '%s\\n' \"$line\" >> '{}'; printf '%s\\n' \"$line\" | exec '{real}' \"$@\"; exit; fi\nexec '{real}' \"$@\"\n",
        log.display()
    );
    let wrapper = bin.join("ssh-keygen");
    fs::write(&wrapper, script).unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs = vec![bin.0.clone()];
    dirs.extend(std::env::split_paths(&path));
    std::env::set_var("PATH", std::env::join_paths(dirs).unwrap());

    let signer = machine("alpha-aaaaaa");
    let other = machine("beta-bbbbbb");
    let signatures: Vec<Signature> = (0..5)
        .map(|n| signing::sign(&signer, format!("fgos-test/1\n{n}").as_bytes()).unwrap())
        .collect();
    for (n, signature) in signatures.iter().enumerate() {
        signing::verify(&verifier, format!("fgos-test/1\n{n}").as_bytes(), signature).unwrap();
    }
    let asked = fs::read_to_string(&log).unwrap_or_default();
    let for_key = asked
        .lines()
        .filter(|line| line.trim() == signatures[0].public_key)
        .count();
    assert_eq!(
        for_key, 1,
        "minting, signing and verifying five signatures asks for one fingerprint of the key"
    );

    // A signature by another key under the first key's claim still fails its check.
    let forged = Signature {
        public_key: signatures[0].public_key.clone(),
        ..signing::sign(&other, b"fgos-test/1\n0").unwrap()
    };
    assert_eq!(
        signing::verify(&verifier, b"fgos-test/1\n0", &forged)
            .expect_err("expected a refusal")
            .reason,
        "bad-signature"
    );
}
