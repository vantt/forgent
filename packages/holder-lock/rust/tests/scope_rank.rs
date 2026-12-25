use crate::common;
use fgos_holder_lock::{
    acquire, probe, release, Acquire, BorrowedHandle, LockScope, Mode, Probe, Resource, ScopeError,
    Wait,
};
use std::collections::BTreeMap;

fn held(root: &std::path::Path, name: &str) -> fgos_holder_lock::Handle {
    match acquire(
        &Resource::new(name, root.join(format!("{name}.lock"))),
        Mode::Ex,
        Wait::Try,
        2000,
    ) {
        Acquire::Acquired(h) => h,
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_r30_acquisition_profile_against_every_held_rank_subset() {
    let _serial = common::serial();
    let root = common::temp_dir("scope-r30");
    let names = [
        "runner",
        "attempt",
        "merge-slot",
        "dispatch-cwd",
        "worktree-admin",
        "main-checkout",
        "event-seal",
        "state",
        "event-append",
        "activation",
    ];
    let owners: Vec<_> = names.iter().map(|name| held(&root, name)).collect();
    // R30 rows with acquisitions, including recovery's final rank-80 leaf.
    // Rows with no acquire (linked commit, sync, restore, publication, Remote)
    // cannot invert an order: their separate admission policy is Git's job.
    let profiles: &[&[&str]] = &[
        &["main-checkout"],
        &["merge-slot", "worktree-admin", "main-checkout"],
        &["worktree-admin"],
        &["repo-config"],
        &["merge-slot", "worktree-admin", "main-checkout", "recovery"],
        &["worktree-admin", "recovery"],
        &["main-checkout", "recovery"],
        &["recovery"],
    ];
    for mask in 0usize..(1 << owners.len()) {
        let copies = owners
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, h)| BorrowedHandle::new(h).unwrap())
            .collect();
        let scope = LockScope::seeded(copies).unwrap();
        let held_max = scope
            .holding()
            .unwrap()
            .iter()
            .map(|h| h.rank)
            .max()
            .unwrap_or(0);
        for profile in profiles {
            // The first acquisition decides admission; subsequent acquisitions
            // in each profile are strictly increasing in the registry.
            let first = profile[0];
            let rank = fgos_holder_lock::scope::rank(first).unwrap();
            assert_eq!(
                scope.assert_can_acquire(first).is_ok(),
                rank > held_max,
                "mask={mask}, profile={profile:?}"
            );
            for pair in profile.windows(2) {
                assert!(
                    fgos_holder_lock::scope::rank(pair[0]).unwrap()
                        < fgos_holder_lock::scope::rank(pair[1]).unwrap()
                );
            }
        }
    }
    for h in owners {
        release(h);
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn scope_acquires_exact_template_refuses_before_io_and_closes_before_return() {
    let _serial = common::serial();
    let root = common::temp_dir("scope-acquire");
    let params = BTreeMap::from([("fgosDir".into(), root.to_str().unwrap().into())]);
    let resource = Resource::new("worktree-admin", root.join("locks/worktree-admin.lock"));
    let busy_error;
    {
        let mut scope = LockScope::seeded(vec![]).unwrap();
        scope.acquire("worktree-admin", &params, Wait::Try).unwrap();
        assert_eq!(probe(&resource).unwrap(), Probe::Held);
        assert!(matches!(
            scope.acquire("worktree-admin", &BTreeMap::new(), Wait::Try),
            Err(ScopeError::Order { .. })
        ));
        assert!(matches!(
            scope.acquire("merge-slot", &BTreeMap::new(), Wait::Try),
            Err(ScopeError::Order { .. })
        ));
        // Another scope sees no process-wide ranks, only kernel exclusion.
        let mut other = LockScope::seeded(vec![]).unwrap();
        let error = other
            .acquire("worktree-admin", &params, Wait::Try)
            .unwrap_err();
        assert!(matches!(&error, ScopeError::Acquire { name, .. } if name == "worktree-admin"));
        let text = error.to_string();
        assert!(text.starts_with("lock-busy: lock=worktree-admin"), "{text}");
        assert!(text.contains("waited_ms="), "{text}");
        assert!(text.contains("kernel-lock-held"), "{text}");
        assert!(
            !text.contains("domain="),
            "absent domain must be omitted: {text}"
        );
        #[cfg(target_os = "linux")]
        {
            assert!(
                text.contains(&format!("pid={} verb=", std::process::id())),
                "{text}"
            );
            let verb = text.split(" verb=").nth(1).unwrap();
            assert!(!verb.is_empty() && verb.chars().count() <= 80, "{text}");
            assert!(
                !text.contains("cmdline:") && !text.contains("ProcId("),
                "{text}"
            );
        }
        let error = other
            .acquire("worktree-admin", &params, Wait::Ms(5))
            .unwrap_err();
        assert!(matches!(&error, ScopeError::Acquire { acquire, .. }
            if matches!(acquire.as_ref(), Acquire::Timeout { waited_ms } if *waited_ms >= 5)));
        let text = error.to_string();
        assert!(text.starts_with("lock-busy: lock=worktree-admin"), "{text}");
        #[cfg(target_os = "linux")]
        assert!(
            text.contains(&format!("pid={} verb=", std::process::id())),
            "{text}"
        );
        busy_error = error;
    }
    assert_eq!(probe(&resource).unwrap(), Probe::Free);
    // Diagnostics observe reporting time, not a saved process scan from acquisition.
    assert!(!busy_error.to_string().contains("pid="));
    // A directory in place of a lock file fails at open, not by contention.
    std::fs::remove_file(&resource.path).unwrap();
    std::fs::create_dir(&resource.path).unwrap();
    let mut unavailable = LockScope::seeded(vec![]).unwrap();
    let error = unavailable
        .acquire("worktree-admin", &params, Wait::Try)
        .unwrap_err();
    let text = error.to_string();
    assert!(
        text.starts_with("lock-unavailable: lock=worktree-admin, reason=io-error, detail="),
        "{text}"
    );
    // Failure to create the lock directory also uses the unavailable code.
    let obstructed = root.join("not-a-directory");
    std::fs::write(&obstructed, b"").unwrap();
    let obstructed_params =
        BTreeMap::from([("fgosDir".into(), obstructed.to_str().unwrap().into())]);
    let text = unavailable
        .acquire("worktree-admin", &obstructed_params, Wait::Try)
        .unwrap_err()
        .to_string();
    assert!(
        text.starts_with("lock-unavailable: lock=worktree-admin, reason=io-error, detail="),
        "{text}"
    );
    // Acquire is public: even an acquired answer must be safe to format.
    let acquired = ScopeError::Acquire {
        name: "main-checkout".into(),
        acquire: Box::new(Acquire::Acquired(held(&root, "main-checkout"))),
        waited_ms: 0,
        resource: Resource::new("main-checkout", root.join("main-checkout.lock")),
    };
    assert_eq!(acquired.to_string(), "lock-acquired: lock=main-checkout");
    drop(acquired);
    let owner = held(&root, "main-checkout");
    let mut scope = LockScope::seeded(vec![BorrowedHandle::new(&owner).unwrap()]).unwrap();
    let absent = root.join("must-not-create");
    let params = BTreeMap::from([("fgosDir".into(), absent.to_str().unwrap().into())]);
    assert!(matches!(
        scope.acquire("worktree-admin", &params, Wait::Try),
        Err(ScopeError::Order { .. })
    ));
    assert!(!absent.exists());
    drop(scope);
    assert_eq!(
        probe(&Resource::new("main-checkout", owner.path())).unwrap(),
        Probe::Held
    );
    release(owner);
    std::fs::remove_dir_all(root).unwrap();
}

// The live holder proof uses this test binary, not an interpreter script.
#[test]
fn holder_verb_keeps_the_subcommand_after_long_interpreter_script_paths() {
    let argv = |parts: &[&str]| parts.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        fgos_holder_lock::scope::holder_verb(&argv(&[
            "/usr/bin/node",
            "/long/path/legacy-node/bin/fgos.mjs",
            "land",
            "--json",
        ])),
        "node fgos.mjs land"
    );
    for interpreter in ["bash", "sh"] {
        assert_eq!(
            fgos_holder_lock::scope::holder_verb(&argv(&[
                interpreter,
                "/long/path/fgos.sh",
                "--json",
                "land",
            ])),
            format!("{interpreter} fgos.sh land")
        );
    }
    assert_eq!(
        fgos_holder_lock::scope::holder_verb(&argv(&["/usr/bin/fgos", "--json", "land",])),
        "fgos land"
    );
    let long = "界".repeat(100);
    assert_eq!(
        fgos_holder_lock::scope::holder_verb(&argv(&["fgos", &long]))
            .chars()
            .count(),
        80
    );
}

// The real lock holder proof has no predecessor domain to print.
#[test]
fn busy_predecessor_domain_is_compact_json_not_rust_debug() {
    let domain = serde_json::json!({"domainKind": "linux-gate", "domainId": {"pid": 123}});
    let error = ScopeError::Acquire {
        name: "main-checkout".into(),
        acquire: Box::new(Acquire::Held {
            reason: fgos_holder_lock::HeldReason::PredecessorDomainNotEmpty,
            domain: Some(domain.clone()),
        }),
        waited_ms: 7,
        resource: Resource::new(
            "main-checkout",
            fgos_process::test_support::temp_dir().join("absent-domain-diagnostic.lock"),
        ),
    };
    assert_eq!(error.to_string(), format!(
        "lock-busy: lock=main-checkout, waited_ms=7, reason=predecessor-domain-not-empty, domain={domain}"
    ));
}

#[test]
fn borrowed_copy_never_unlocks_owner_and_replaced_authority_is_refused() {
    let _serial = common::serial();
    let root = common::temp_dir("scope-copy");
    let owner = held(&root, "dispatch-cwd");
    let copy = BorrowedHandle::new(&owner).unwrap();
    let path = owner.path().to_owned();
    drop(copy);
    assert_eq!(
        probe(&Resource::new("dispatch-cwd", &path)).unwrap(),
        Probe::Held
    );
    let copy = BorrowedHandle::new(&owner).unwrap();
    let duplicate = BorrowedHandle::new(&owner).unwrap();
    assert!(matches!(
        LockScope::seeded(vec![copy, duplicate]),
        Err(ScopeError::InvalidHandle(_))
    ));
    let scope = LockScope::seeded(vec![BorrowedHandle::new(&owner).unwrap()]).unwrap();
    std::fs::rename(&path, root.join("old-lock")).unwrap();
    std::fs::write(&path, b"").unwrap();
    assert!(scope.validate().is_err());
    assert!(BorrowedHandle::new(&owner).is_err());
    drop(scope);
    release(owner);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
#[cfg(target_os = "linux")]
fn borrowed_handle_runs_through_the_existing_io_door_without_extra_inherited_copies() {
    let _serial = common::serial();
    let root = common::temp_dir("scope-io");
    let owner = held(&root, "dispatch-cwd");
    let copy = BorrowedHandle::new(&owner).unwrap();
    let spec = fgos_holder_lock::BorrowSpec {
        argv: vec!["python3".into(), "-c".into(), "import os; key=(os.fstat(3).st_dev,os.fstat(3).st_ino); matches=[]\nfor fd in os.listdir('/proc/self/fd'):\n try:\n  st=os.fstat(int(fd))\n  if (st.st_dev,st.st_ino)==key: matches.append(int(fd))\n except OSError: pass\nprint(matches)".into()],
        ..Default::default()
    };
    let result = fgos_holder_lock::run_borrowed_io(
        &copy,
        &spec,
        &fgos_holder_lock::BorrowIo {
            stdin: vec![],
            stdout_limit: 4096,
            stderr_limit: 4096,
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(10),
        },
        &fgos_holder_lock::HelperExe::current().unwrap(),
    )
    .unwrap();
    assert_eq!(result.outcome.exit, Some(0));
    assert_eq!(result.stdout, b"[3]\n");
    drop(copy);
    assert_eq!(
        probe(&Resource::new("dispatch-cwd", owner.path())).unwrap(),
        Probe::Held
    );
    release(owner);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_recorded_hold_names_its_holder_to_a_busy_taker_and_appends_its_duration_on_release() {
    let _serial = common::serial();
    let root = common::temp_dir("scope-hold-record");
    let params = BTreeMap::from([("fgosDir".to_owned(), root.to_string_lossy().into_owned())]);
    let history = root.join("locks/work-item-record.lock.holds.jsonl");
    let mut holder = LockScope::seeded(Vec::new()).unwrap();
    holder
        .acquire("work-item-record", &params, Wait::Try)
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(30));

    let mut taker = LockScope::seeded(Vec::new()).unwrap();
    let refusal = taker
        .acquire("work-item-record", &params, Wait::Ms(20))
        .unwrap_err()
        .to_string();
    assert!(refusal.starts_with("lock-busy:"), "{refusal}");
    assert!(refusal.contains("holder_verb="), "{refusal}");
    let held_ms: u64 = refusal
        .split("held_ms=")
        .nth(1)
        .and_then(|rest| rest.split(',').next())
        .and_then(|ms| ms.parse().ok())
        .unwrap_or_else(|| panic!("no held_ms in {refusal}"));
    assert!(held_ms >= 30, "{refusal}");
    assert!(!history.exists(), "a hold is recorded when it ends");

    drop(holder);
    let lines = std::fs::read_to_string(&history).unwrap();
    let line: serde_json::Value = serde_json::from_str(lines.trim()).unwrap();
    assert!(line["heldMs"].as_u64().unwrap() >= 30, "{line}");
    assert_eq!(line["pid"], std::process::id());
    assert!(!root
        .join("locks/work-item-record.lock.holder.json")
        .exists());
}
