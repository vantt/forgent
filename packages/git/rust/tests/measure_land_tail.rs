#![cfg(all(target_os = "linux", target_arch = "x86_64"))]
// Measurement only (never landed): times the Git-journal steps a land runs after its merge, against the real
// repository's journal read-only. Run with `--ignored --nocapture` and FGOS_MEASURE_MAIN set.
use fgos_git::*;
use std::{path::PathBuf, time::Instant};

fn real_main() -> PathBuf {
    PathBuf::from(std::env::var("FGOS_MEASURE_MAIN").expect("FGOS_MEASURE_MAIN"))
}

#[test]
#[ignore]
fn measure_wal_scan_and_listing_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let main = real_main();
    let state = PathBuf::from(std::env::var("FGOS_MEASURE_STATE").expect("FGOS_MEASURE_STATE"));
    std::fs::create_dir_all(&state).unwrap();
    std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
    let t = Instant::now();
    let driver = GitDriver::new(&state).unwrap();
    let repo = match driver.resolve_repo(&main, &main).unwrap() {
        ResolveRepo::Repository(r) => r,
        _ => panic!("not a repository"),
    };
    println!("resolve_repo: {:?}", t.elapsed());
    let common = repo.common_dir().to_path_buf();
    for round in 0..2 {
        let t = Instant::now();
        let wal = wal::Wal::open_existing(&common, wal::OsFileSystem).unwrap();
        let scan = wal.scan(wal::WAL_SCAN_BOUND).unwrap();
        println!(
            "round {round}: Wal::scan  {:?} entries={} ledger_entries={} unresolved={} complete={}",
            t.elapsed(),
            scan.entries.len(),
            scan.ledger_entries,
            scan.unresolved,
            scan.complete
        );
        let t = Instant::now();
        let listing = driver
            .list_retained_land(&repo, wal::WAL_SCAN_BOUND)
            .unwrap();
        println!(
            "round {round}: list_retained_land {:?} candidates={}",
            t.elapsed(),
            listing["candidates"].as_array().map_or(0, |a| a.len())
        );
        if round == 0 {
            for c in listing["candidates"].as_array().into_iter().flatten() {
                if c["worktreePresent"] != true {
                    continue;
                }
                let path = PathBuf::from(c["worktree"].as_str().unwrap());
                let t = Instant::now();
                let target = match driver.resolve_repo(&path, repo.trusted_main_root()).unwrap() {
                    ResolveRepo::Repository(r) => r,
                    _ => panic!("candidate is not a repository"),
                };
                let entries = driver
                    .status(&target, Untracked::All, Submodules::Configured, Ignored::Excluded, None, 4096)
                    .unwrap()
                    .entries;
                println!(
                    "  candidate {} status: {:?} dirty_entries={}",
                    c["operationId"].as_str().unwrap(),
                    t.elapsed(),
                    entries.len()
                );
            }
            let mut by: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
            for c in listing["candidates"].as_array().into_iter().flatten() {
                let e = by.entry(c["writer"].as_str().unwrap_or("?").to_owned()).or_default();
                e.0 += 1;
                if c["worktreePresent"] == true {
                    e.1 += 1;
                }
            }
            for (w, (n, present)) in by {
                println!("  writer {w}: candidates={n} worktreePresent={present}");
            }
        }
    }
}

// ---- throwaway repository: the closing "free retained candidates" pass of a land ----
mod fixture {
    use super::*;
    use std::{fs, path::Path, process::Command};
    pub fn git(root: &Path, args: &[&str]) -> String {
        let o = Command::new("git").arg("-C").arg(root).args(args).output().unwrap();
        assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap().trim().into()
    }
    pub struct Fx {
        pub temp: PathBuf,
        pub main: PathBuf,
        pub driver: GitDriver,
        pub repo: RepoHandle,
        pub request: LandRequest,
    }
    pub fn new(files: usize) -> Fx {
        use std::os::unix::fs::PermissionsExt;
        let base = PathBuf::from(std::env::var("FGOS_MEASURE_DIR").unwrap());
        let temp = base.join(format!("fx-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o700)).unwrap();
        let main = temp.join("repo");
        fs::create_dir(&main).unwrap();
        git(&main, &["init", "-q", "--initial-branch=trunk"]);
        git(&main, &["config", "user.name", "Fixture"]);
        git(&main, &["config", "user.email", "fixture@example.invalid"]);
        fs::write(main.join("a"), "base\n").unwrap();
        for d in 0..(files / 100) {
            let dir = main.join(format!("src/d{d}"));
            fs::create_dir_all(&dir).unwrap();
            for f in 0..100 {
                fs::write(dir.join(format!("f{f}.txt")), format!("file {d} {f}\n").repeat(20)).unwrap();
            }
        }
        git(&main, &["add", "."]);
        git(&main, &["commit", "-qm", "base"]);
        let target = git(&main, &["rev-parse", "HEAD"]);
        git(&main, &["checkout", "-qb", "source"]);
        fs::write(main.join("a"), "incoming\n").unwrap();
        git(&main, &["commit", "-qam", "source"]);
        let source = git(&main, &["rev-parse", "HEAD"]);
        git(&main, &["checkout", "-q", "trunk"]);
        let fence = main.join(".fgos/locks/activation.lock");
        fs::create_dir_all(&fence).unwrap();
        fs::write(fence.join("TOMBSTONE"), r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#).unwrap();
        let state = temp.join("state");
        fs::create_dir(&state).unwrap();
        fs::set_permissions(&state, fs::Permissions::from_mode(0o700)).unwrap();
        let driver = GitDriver::new(&state).unwrap();
        let repo = match driver.resolve_repo(&main, &main).unwrap() {
            ResolveRepo::Repository(r) => r,
            _ => panic!(),
        };
        let request = LandRequest {
            source,
            target,
            destination: "refs/heads/trunk".into(),
            message: "consumer land".into(),
            squash: false,
            footprint: Some(vec![]),
            subtree: None,
            files: vec![],
        };
        Fx { temp, main, driver, repo, request }
    }
}

#[test]
#[ignore]
fn measure_free_retained_pass_on_throwaway_repo() {
    let files: usize = std::env::var("FGOS_MEASURE_FILES").ok().and_then(|s| s.parse().ok()).unwrap_or(15000);
    let rounds: usize = std::env::var("FGOS_MEASURE_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    let chains: usize = std::env::var("FGOS_MEASURE_CHAINS").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    let f = fixture::new(files);
    let mut tag = 0;
    for round in 0..rounds {
        let mut paths = vec![];
        let t = Instant::now();
        for k in 0..chains {
            tag += 1;
            let id = format!("measure-{tag}");
            let s = f
                .driver
                .prepare_land(&f.repo, vec![], &f.request, "fixture", &id, &wal::OsFileSystem, 0)
                .unwrap();
            let wt = s.candidate().unwrap().worktree.clone();
            paths.push(wt.clone());
            drop(s);
            f.driver.recover_land(&f.repo, vec![], "fixture", &id).unwrap();
            // one chain in four keeps an untracked file: the dirty-preserved path
            if k % 4 == 1 {
                std::fs::write(wt.join("untracked-note.txt"), "keep\n").unwrap();
            }
        }
        println!("round {round}: setup of {chains} chains: {:?}", t.elapsed());
        let t = Instant::now();
        let freed = f
            .driver
            .free_retained_land_chains(&f.repo, "fixture", &|_| false)
            .unwrap();
        println!(
            "round {round}: free_retained_land_chains {:?} freed={} kept={}",
            t.elapsed(),
            freed.freed.len(),
            freed.kept.len()
        );
        for (id, why) in &freed.kept {
            println!("   kept {id}: {}", &why[..why.len().min(120)]);
        }
        let t = Instant::now();
        let gate = f.driver.free_dead_gate_candidates(&f.repo, "fixture").unwrap();
        println!("round {round}: free_dead_gate_candidates {:?} freed={}", t.elapsed(), gate.freed.len());
        for p in paths {
            if p.exists() {
                let _ = std::fs::remove_dir_all(&p);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&f.temp);
}
