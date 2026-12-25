//! Git C5 admission owned by the activation controller, never a candidate.
use crate::init::{ActivationLockGuard, InitError};
use crate::manifest::ReleaseManifest;
use fgos_git::wal::{OsFileSystem, Wal, WAL_SCAN_BOUND};
use fgos_git::GitDriver;
use fgos_holder_lock::origin::{is_script_runtime, FGOS_BINARIES};
use std::path::{Path, PathBuf};

fn refusal(code: &str, detail: impl std::fmt::Display) -> InitError {
    InitError::Custom(format!("{code}: {detail}"))
}

/// Scan only. A missing WAL is clean; a partially created or corrupt WAL is
/// unreadable. Incomplete enumeration can never authorize a rollback.
pub fn check_wal(common: &Path, supports_wal: bool) -> Result<(), InitError> {
    let root = common.join("fgos/git");
    match std::fs::symlink_metadata(&root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(refusal("git-wal-unreadable", e)),
        Ok(_) => (),
    }
    let wal =
        Wal::open_existing(common, OsFileSystem).map_err(|e| refusal("git-wal-unreadable", e))?;
    let scan = wal
        .scan(WAL_SCAN_BOUND)
        .map_err(|e| refusal("git-wal-unreadable", e))?;
    if !scan.complete || scan.entries.iter().any(|e| e.error.is_some()) {
        return Err(refusal(
            "git-wal-unreadable",
            "incomplete or corrupt operation scan",
        ));
    }
    if !supports_wal && scan.unresolved != 0 {
        return Err(refusal(
            "git-wal-pending",
            format!("{} unresolved operations", scan.unresolved),
        ));
    }
    Ok(())
}

fn has_wal(manifest: &ReleaseManifest) -> bool {
    manifest.capabilities.iter().any(|c| c == "git-wal-v1")
}

/// Every worktree the workspace's repository registers, read through the Git
/// component's Inspect listing; empty outside a repository. Only a direct
/// `.git` directory makes the workspace a repository here, so an enclosing
/// repository never widens the scan. A refused listing fails closed: an
/// incomplete enumeration can never authorize activation.
fn linked_worktrees(workspace: &Path) -> Result<Vec<PathBuf>, InitError> {
    if !workspace.join(".git").is_dir() {
        return Ok(Vec::new());
    }
    let unlisted = |e: fgos_git::OperationError| {
        refusal(
            "git-predecessor-writer-live",
            format!("linked worktree listing unavailable: {}", e.cause),
        )
    };
    let Some((driver, repo)) = GitDriver::open_at(workspace).map_err(unlisted)? else {
        return Ok(Vec::new());
    };
    let mut dirs = Vec::new();
    let mut cursor = None;
    loop {
        let page = driver
            .list_worktrees(&repo, cursor, 4096)
            .map_err(unlisted)?;
        dirs.extend(
            page.entries
                .into_iter()
                .filter(|row| !row.bare)
                .map(|row| path_from_bytes(row.path)),
        );
        if page.complete {
            return Ok(dirs);
        }
        cursor = page.next_cursor;
    }
}

#[cfg(unix)]
fn path_from_bytes(bytes: Vec<u8>) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}

#[cfg(not(unix))]
fn path_from_bytes(bytes: Vec<u8>) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(&bytes).into_owned())
}

/// How often, and how far apart, the scan is repeated while its only objection is a process that is still starting.
const STARTING_PROCESS_ATTEMPTS: u32 = 8;
const STARTING_PROCESS_PAUSE: std::time::Duration = std::time::Duration::from_millis(250);

/// What `quiesce-scan` says of a process whose command line could not be judged yet. A process whose argv is still
/// empty was forked and has not yet run its program; one whose argv cannot be read at all is, on Windows, most often a
/// process that is ending (its parameter block is already gone while its handle is still open, as a detached
/// `fgos events sync` child's is just after it finishes). Both show their real argv or leave the table within
/// moments, so the scan is judged again; a process that stays unreadable for the whole wait still refuses.
const STARTING_PROCESS_MARKS: [&str; 2] = ["argv empty (still starting?)", "argv unreadable"];

fn settle_starting_processes(
    attempts: u32,
    pause: std::time::Duration,
    mut scan: impl FnMut() -> Result<(), InitError>,
) -> Result<(), InitError> {
    let mut last = scan();
    for _ in 1..attempts {
        match &last {
            Err(error)
                if STARTING_PROCESS_MARKS
                    .iter()
                    .any(|mark| error.to_string().contains(mark)) =>
            {
                std::thread::sleep(pause);
                last = scan();
            }
            _ => break,
        }
    }
    last
}

fn predecessor_scan(workspace: &Path) -> Result<(), InitError> {
    settle_starting_processes(STARTING_PROCESS_ATTEMPTS, STARTING_PROCESS_PAUSE, || {
        predecessor_scan_once(workspace)
    })
}

fn predecessor_scan_once(workspace: &Path) -> Result<(), InitError> {
    let mut command = std::process::Command::new(std::env::current_exe()?);
    command
        .args(["internal", "quiesce-scan", "--protocol", "1", "--root"])
        .arg(workspace);
    for dir in linked_worktrees(workspace)? {
        command.arg("--dir").arg(dir);
    }
    let output = command
        .args([
            "--workspace-only",
            "--exclude-pid",
            &std::process::id().to_string(),
        ])
        .output()?;
    validate_predecessor_scan(&output.stdout, output.status.code())
}

/// Whether the process runs fgOS: `argv[0]` is a fgOS binary, or it is a
/// script runtime (node, bun, deno) whose arguments name a fgOS script. A shell
/// whose `-c` text merely mentions fgos runs neither.
fn runs_fgos(argv: &[&str]) -> bool {
    let base = |arg: &str| {
        let name = Path::new(arg)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        // A Windows program name carries its `.exe` and any letter case.
        #[cfg(windows)]
        let name = {
            let lowered = name.to_ascii_lowercase();
            lowered.strip_suffix(".exe").unwrap_or(&lowered).to_string()
        };
        #[cfg(not(windows))]
        let name = name.to_string();
        name
    };
    let Some((program, args)) = argv.split_first().map(|(p, a)| (base(p), a)) else {
        return false;
    };
    if FGOS_BINARIES.contains(&program.as_str()) {
        return true;
    }
    is_script_runtime(&program)
        && args.iter().any(|arg| {
            let name = base(arg);
            FGOS_BINARIES.contains(&name.as_str())
                || matches!(name.as_str(), "fgos.mjs" | "fgos-runner.mjs")
        })
}

/// A scan must carry its unreadable list as an array whose length equals the
/// count; anything else is malformed and never passes.
fn unreadable_list_matches_count(scan: &serde_json::Value) -> bool {
    scan["unreadableProcesses"]
        .as_array()
        .is_some_and(|list| Some(list.len() as u64) == scan["unreadable"].as_u64())
}

fn validate_predecessor_scan(bytes: &[u8], exit_code: Option<i32>) -> Result<(), InitError> {
    let scan: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| refusal("git-predecessor-writer-live", e))?;
    if scan["v"] != 1
        || scan["protocol"] != 1
        || scan["result"] == "unavailable"
        || scan["unreadable"].as_u64().is_none()
        || !unreadable_list_matches_count(&scan)
        || !matches!(exit_code, Some(0 | 10))
    {
        return Err(refusal(
            "git-predecessor-writer-live",
            format!(
                "process scan unavailable or incomplete: {}",
                scan["detail"].as_str().unwrap_or("no detail")
            ),
        ));
    }
    let processes = scan["processes"]
        .as_array()
        .ok_or_else(|| refusal("git-predecessor-writer-live", "invalid process scan"))?;
    for process in processes {
        let argv: Vec<&str> = process["argv"]
            .as_array()
            .ok_or_else(|| {
                refusal(
                    "git-predecessor-writer-live",
                    "process scan lacks the exact argv",
                )
            })?
            .iter()
            .map(|word| word.as_str().unwrap_or(""))
            .collect();
        let cmdline = argv.join(" ");
        // quiesce-scan also reports ordinary shells in the workspace. Only a
        // process that runs fgOS can be a predecessor writer at this capability
        // split, so judge what it executes, never words in its arguments.
        if !runs_fgos(&argv) {
            continue;
        }
        let compatible = argv
            .iter()
            .filter(|arg| Path::new(arg).is_absolute())
            .any(|arg| {
                Path::new(arg)
                    .ancestors()
                    .skip(1)
                    .find_map(|dir| {
                        std::fs::read(dir.join("manifest.json")).ok().map(|bytes| {
                            serde_json::from_slice::<ReleaseManifest>(&bytes)
                                .is_ok_and(|m| has_wal(&m))
                        })
                    })
                    .unwrap_or(false)
            });
        if !compatible {
            return Err(refusal(
                "git-predecessor-writer-live",
                format!(
                    "pid {} argv {cmdline:?} lacks proven git-wal-v1",
                    process["pid"]
                ),
            ));
        }
    }
    // An unreadable process only blocks when it could be fgOS. One whose argv
    // was read and runs nothing of fgOS (a shell, an editor, another tool's
    // worker) cannot be a predecessor writer, however much else of it is hidden.
    let could_hold: Vec<&serde_json::Value> = scan["unreadableProcesses"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter(|p| {
                    let argv: Option<Vec<&str>> = p["argv"]
                        .as_array()
                        .map(|a| a.iter().map(|w| w.as_str().unwrap_or("")).collect());
                    match argv {
                        Some(argv) if !argv.is_empty() => runs_fgos(&argv),
                        _ => true,
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    // A count with no list to judge it by still refuses.
    let unlisted = scan["unreadable"].as_u64() != Some(0) && scan["unreadableProcesses"].is_null();
    if !could_hold.is_empty() || unlisted {
        let named = Some(&could_hold)
            .filter(|list| !list.is_empty())
            .map(|list| {
                list.iter()
                    .map(|p| {
                        let argv = p["argv"].as_array().map(|a| {
                            a.iter()
                                .map(|w| w.as_str().unwrap_or(""))
                                .collect::<Vec<_>>()
                                .join(" ")
                        });
                        format!(
                            "pid {} argv {} ({})",
                            p["pid"],
                            argv.map_or("unreadable".to_string(), |a| format!("{a:?}")),
                            p["reason"].as_str().unwrap_or("unreadable")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .unwrap_or_default();
        return Err(refusal(
            "git-predecessor-writer-live",
            format!(
                "process scan incomplete: {} unreadable process(es) could be fgOS: {named}",
                could_hold.len().max(usize::from(unlisted))
            ),
        ));
    }
    Ok(())
}

pub(crate) fn admit(
    workspace: &Path,
    _state_root: &Path,
    manifest: &ReleaseManifest,
    lock: &ActivationLockGuard,
) -> Result<(), InitError> {
    if has_wal(manifest) && !cfg!(any(target_os = "linux", windows)) {
        return Err(refusal(
            "git-wal-unsupported-platform",
            "C5/fence support exists on Linux and Windows only",
        ));
    }
    // C5 needs the journal, not Publication's Git floor, command policy or
    // hooks probe. Activation owns a main checkout; indirect gitdirs require
    // explicit resolution support rather than silently skipping their WAL.
    let common = workspace.join(".git");
    let wal_exists = match std::fs::symlink_metadata(&common) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => return Err(refusal("git-wal-unreadable", e)),
        Ok(meta) => {
            if !meta.is_dir() || meta.file_type().is_symlink() {
                return Err(refusal(
                    "git-wal-unreadable",
                    "activation requires a direct main-checkout git directory",
                ));
            }
            check_wal(&common, has_wal(manifest))?;
            common.join("fgos/git").symlink_metadata().is_ok()
        }
    };
    let fence = workspace.join(".fgos/locks/activation.lock");
    if has_wal(manifest) || wal_exists {
        predecessor_scan(workspace)?;
    }
    if has_wal(manifest) {
        lock.fence_legacy(workspace)?;
    } else if (fence.is_dir() || wal_exists)
        && !fgos_holder_lock::tombstone::is_tombstone(&fence, "activation", "fgos git")
    {
        return Err(refusal("git-fence-missing", "invalid old-controller fence"));
    }
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use fgos_git::wal::{
        Begin, Intent, OperationKind, Phase, PublicationAuthority, Tip, WalResult,
    };
    #[test]
    fn a_scan_that_only_objects_to_a_process_still_starting_is_repeated_until_it_settles() {
        let starting = || {
            refusal(
                "git-predecessor-writer-live",
                format!("pid 7 ({})", STARTING_PROCESS_MARKS[0]),
            )
        };
        let pause = std::time::Duration::ZERO;

        let mut calls = 0;
        let settled = settle_starting_processes(8, pause, || {
            calls += 1;
            if calls < 3 {
                Err(starting())
            } else {
                Ok(())
            }
        });
        assert!(settled.is_ok());
        assert_eq!(
            calls, 3,
            "the scan is repeated only while the starting process remains"
        );

        let mut calls = 0;
        let ending = settle_starting_processes(8, pause, || {
            calls += 1;
            if calls < 2 {
                Err(refusal(
                    "git-predecessor-writer-live",
                    "process scan incomplete: 1 unreadable process(es) could be fgOS: pid 3076 argv unreadable (argv unreadable, cwd unreadable)",
                ))
            } else {
                Ok(())
            }
        });
        assert!(ending.is_ok());
        assert_eq!(
            calls, 2,
            "a process whose argv cannot be read is judged again, and is gone the second time"
        );

        let mut calls = 0;
        let stuck = settle_starting_processes(4, pause, || {
            calls += 1;
            Err(starting())
        });
        assert!(
            stuck.is_err(),
            "a process that never shows its argv still refuses"
        );
        assert_eq!(calls, 4);

        let mut calls = 0;
        let other = settle_starting_processes(8, pause, || {
            calls += 1;
            Err(refusal(
                "git-predecessor-writer-live",
                "pid 9 argv \"fgos\" lacks proven git-wal-v1",
            ))
        });
        assert!(other.is_err());
        assert_eq!(calls, 1, "any other refusal is final at once");
    }

    #[test]
    fn predecessor_scan_refuses_unavailable_incomplete_and_names_live_writer() {
        for (body, exit) in [
            (
                serde_json::json!({"v":1,"protocol":1,"result":"unavailable","unreadable":0,"processes":[]}),
                Some(0),
            ),
            (
                serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":1,"processes":[]}),
                Some(0),
            ),
            (
                serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"processes":[]}),
                Some(2),
            ),
        ] {
            assert!(validate_predecessor_scan(&serde_json::to_vec(&body).unwrap(), exit).is_err());
        }
        let scan = serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"unreadableProcesses":[],"processes":[{"pid":424242,"cmdline":"node bin/fgos.mjs","argv":["node","bin/fgos.mjs"]}]});
        let error = validate_predecessor_scan(&serde_json::to_vec(&scan).unwrap(), Some(10))
            .unwrap_err()
            .to_string();
        assert!(error.contains("424242") && error.contains("node bin/fgos.mjs"));
        // A hidden process whose argv was read and runs nothing of fgOS cannot hold the
        // project; one whose argv is hidden, or runs fgOS, still refuses by pid.
        let hidden = |argv: serde_json::Value| {
            serde_json::json!({"v":1,"protocol":1,"result":"processes","unreadable":1,"processes":[],
            "unreadableProcesses":[{"pid":777,"argv":argv,"reason":"cwd unreadable"}]})
        };
        let accepted = hidden(serde_json::json!(["/usr/bin/other-tool", "serve"]));
        validate_predecessor_scan(&serde_json::to_vec(&accepted).unwrap(), Some(10)).unwrap();
        for argv in [
            serde_json::json!(null),
            serde_json::json!(["node", "bin/fgos.mjs"]),
        ] {
            let refused =
                validate_predecessor_scan(&serde_json::to_vec(&hidden(argv)).unwrap(), Some(10))
                    .unwrap_err()
                    .to_string();
            assert!(refused.contains("pid 777"), "{refused}");
        }
        let shell = serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"unreadableProcesses":[],"processes":[{"pid":1,"argv":["zsh","-c","fgos run x; fgctl upgrade"]}]});
        validate_predecessor_scan(&serde_json::to_vec(&shell).unwrap(), Some(10)).unwrap();
        let binary = serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"unreadableProcesses":[],"processes":[{"pid":2,"argv":["/opt/old/bin/fgos","run","x"]}]});
        assert!(
            validate_predecessor_scan(&serde_json::to_vec(&binary).unwrap(), Some(10)).is_err()
        );
        let clean = serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"unreadableProcesses":[],"processes":[]});
        validate_predecessor_scan(&serde_json::to_vec(&clean).unwrap(), Some(0)).unwrap();
        // A malformed scan never passes: no list, a non-array list, or a list whose
        // length differs from the count.
        for malformed in [
            serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"processes":[]}),
            serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"unreadableProcesses":"none","processes":[]}),
            serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":0,"unreadableProcesses":[{"pid":9,"argv":["/usr/bin/other-tool"]}],"processes":[]}),
            serde_json::json!({"v":1,"protocol":1,"result":"ok","unreadable":2,"unreadableProcesses":[{"pid":9,"argv":["/usr/bin/other-tool"]}],"processes":[]}),
        ] {
            assert!(
                validate_predecessor_scan(&serde_json::to_vec(&malformed).unwrap(), Some(0))
                    .is_err(),
                "{malformed}"
            );
        }
    }
    #[test]
    fn predecessor_scan_reads_the_program_from_the_exact_argv_not_the_joined_text() {
        let scan = |argv: serde_json::Value| {
            let cmdline = argv
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_str().unwrap())
                .collect::<Vec<_>>()
                .join(" ");
            serde_json::to_vec(&serde_json::json!({"v":1,"protocol":1,"result":"processes","unreadable":0,"unreadableProcesses":[],"processes":[{"pid":7,"cmdline":cmdline,"argv":argv}]})).unwrap()
        };
        assert!(
            validate_predecessor_scan(
                &scan(serde_json::json!(["/opt/my dir/fgos", "run"])),
                Some(10)
            )
            .is_err(),
            "a fgOS binary under a path with a space is still a writer"
        );
        validate_predecessor_scan(
            &scan(serde_json::json!([
                "/usr/bin/zsh",
                "-c",
                "fgos run x; fgctl upgrade"
            ])),
            Some(10),
        )
        .unwrap();
        assert!(validate_predecessor_scan(
            &scan(serde_json::json!(["node", "/my dir/bin/fgos.mjs"])),
            Some(10)
        )
        .is_err());
        assert!(
            validate_predecessor_scan(
                &scan(serde_json::json!([
                    "/usr/bin/node20",
                    "--import",
                    "x.mjs",
                    "bin/fgos.mjs"
                ])),
                Some(10)
            )
            .is_err(),
            "a versioned node counts"
        );
        let no_argv = serde_json::json!({"v":1,"protocol":1,"result":"processes","unreadable":0,"unreadableProcesses":[],"processes":[{"pid":9,"cmdline":"fgos run"}]});
        assert!(
            validate_predecessor_scan(&serde_json::to_vec(&no_argv).unwrap(), Some(10)).is_err(),
            "a scan without the exact argv is refused"
        );
    }
    #[test]
    fn non_git_non_wal_admission_needs_no_git_or_state_root() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-nongit-admission-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut manifest: ReleaseManifest = serde_json::from_str(include_str!(
            "../tests/goldens/release-manifest-minimal.json"
        ))
        .unwrap();
        // M10 requires an addon only on linux-x64; this test proves the
        // non-WAL Windows admission remains independent of Git/state roots.
        manifest.target.os = "windows".into();
        let lock = ActivationLockGuard::acquire(&root).unwrap();
        admit(&root, &root.join("missing-state-root"), &manifest, &lock).unwrap();
        std::fs::create_dir(root.join(".git")).unwrap();
        admit(&root, &root.join("missing-state-root"), &manifest, &lock).unwrap();
        assert!(!root.join("missing-state-root").exists());
        drop(lock);
        std::fs::remove_dir_all(root).unwrap();
    }
    struct Seed;
    impl PublicationAuthority for Seed {
        fn validate_publication_borrow(&self, _: &Intent) -> WalResult<()> {
            Ok(())
        }
    }
    #[test]
    fn rollback_refuses_pending_or_corrupt_wal_and_accepts_terminal_records() {
        use std::os::unix::fs::PermissionsExt;
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-git-gate-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(check_wal(&root, false).is_ok());
        let wal = Wal::with_filesystem(&root, OsFileSystem).unwrap();
        let intent = Intent {
            kind: OperationKind::PublicationCas,
            request_digest: "1".repeat(64),
            repo_identity: wal.repository_identity().into(),
            resource_set: vec!["refs/fgos/events/test".into()],
            authority_binding: "seal".into(),
            writer_identity: "test".into(),
            object_format: fgos_git::ObjectFormat::Sha1,
            expected: Tip::Absent,
            next: Tip::Oid("1".repeat(40)),
        };
        let chain = match wal.begin("pending", intent, &Seed).unwrap() {
            Begin::Created(c) => c,
            _ => panic!(),
        };
        assert!(check_wal(&root, false)
            .unwrap_err()
            .to_string()
            .starts_with("git-wal-pending"));
        assert!(check_wal(&root, true).is_ok());
        wal.append(
            &chain,
            Phase::Outcome(fgos_git::wal::Outcome::AbandonedBeforeAttempt),
        )
        .unwrap();
        assert!(check_wal(&root, false).is_ok());
        let operation = root.join("fgos/git/operations/pending");
        let first = std::fs::read_dir(operation)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        std::fs::write(first, "corrupt").unwrap();
        assert!(check_wal(&root, true)
            .unwrap_err()
            .to_string()
            .starts_with("git-wal-unreadable"));
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(all(test, target_os = "windows"))]
mod windows_tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-windows-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".fgos/locks")).unwrap();
        root
    }

    fn claiming_manifest() -> ReleaseManifest {
        let mut manifest: ReleaseManifest = serde_json::from_str(include_str!(
            "../tests/goldens/release-manifest-minimal.json"
        ))
        .unwrap();
        manifest.target.os = "windows".into();
        manifest.capabilities.push("git-wal-v1".into());
        manifest
    }

    #[test]
    fn windows_activation_without_wal_claim_needs_no_scan_or_fence() {
        let root = scratch("no-wal");
        let mut manifest = claiming_manifest();
        manifest.capabilities.clear();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let lock = ActivationLockGuard::acquire(&root).unwrap();
        admit(&root, &root.join("state"), &manifest, &lock).unwrap();
        drop(lock);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn windows_places_the_fence_over_the_held_legacy_lock_and_a_later_activation_sees_it() {
        let root = scratch("fence");
        let old = root.join(".fgos/locks/activation.lock");
        std::fs::write(&old, b"").unwrap();
        let lock = ActivationLockGuard::acquire(&root).unwrap();
        lock.fence_legacy(&root).unwrap();
        assert!(fgos_holder_lock::tombstone::is_tombstone(
            &old,
            "activation",
            "fgos git"
        ));
        drop(lock);
        let again = ActivationLockGuard::acquire(&root).unwrap();
        again.fence_legacy(&root).unwrap();
        drop(again);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn windows_refuses_a_legacy_path_that_is_not_a_fence() {
        let root = scratch("missing-fence");
        // A directory that is not a tombstone: no old controller's lock file,
        // no fence of ours. Either taking the lock or placing the fence refuses.
        std::fs::create_dir(root.join(".fgos/locks/activation.lock")).unwrap();
        let refused = match ActivationLockGuard::acquire(&root) {
            Err(error) => error.to_string(),
            Ok(lock) => lock.fence_legacy(&root).unwrap_err().to_string(),
        };
        assert!(refused.contains("git-fence-missing"), "{refused}");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn windows_names_a_live_predecessor_writer_by_its_program_not_its_text() {
        let scan = |argv: serde_json::Value| {
            serde_json::to_vec(&serde_json::json!({"v":1,"protocol":1,"result":"processes","unreadable":0,"unreadableProcesses":[],"processes":[{"pid":4242,"cmdline":"x","argv":argv}]})).unwrap()
        };
        for argv in [
            serde_json::json!(["C:\\old\\bin\\fgos.exe", "run", "x"]),
            serde_json::json!(["C:\\Program Files\\FGOS-RUNNER.EXE"]),
            serde_json::json!(["C:\\Program Files\\nodejs\\node.exe", "bin\\fgos.mjs"]),
        ] {
            let error = validate_predecessor_scan(&scan(argv), Some(10))
                .unwrap_err()
                .to_string();
            assert!(error.starts_with("git-predecessor-writer-live") && error.contains("4242"));
        }
        validate_predecessor_scan(
            &scan(serde_json::json!([
                "C:\\Windows\\System32\\cmd.exe",
                "/C",
                "fgos run x"
            ])),
            Some(10),
        )
        .unwrap();
    }
}
