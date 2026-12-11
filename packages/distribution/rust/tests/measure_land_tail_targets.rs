#![cfg(target_os = "linux")]
// Measurement only (never landed): times the land-target trim and the /proc in-use probe on a synthetic cargo target.
// Run with `--ignored --nocapture`, FGOS_MEASURE_DIR set to a scratch directory on the disk to be measured.
use fgos_distribution::targets::{in_use_by_process, trim_shared_to_budget_and_floor, trim_to_budget, Trim};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

fn set_mtime(path: &Path, age_secs: u64) {
    let t = SystemTime::now() - Duration::from_secs(age_secs);
    let f = fs::File::options().read(true).open(path).unwrap();
    f.set_modified(t).unwrap();
}

/// A cargo-target-shaped tree: `scale` multiplies the file counts. Returns (dir, total apparent bytes).
fn synth(root: &Path, scale: usize) -> (PathBuf, u64) {
    let dir = root.join(format!("land-target-x{scale}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55\n").unwrap();
    let profile = dir.join("debug");
    let mut total = 0u64;
    let mut seq = 0u64;
    // age: lower seq = older. Entries of the first ~360 units carry real data (about 370 MB), the rest are sparse.
    let mut make = |path: &Path, len: u64, real: bool, total: &mut u64| {
        seq += 1;
        let mut f = fs::File::create(path).unwrap();
        if real {
            let chunk = vec![7u8; 1 << 20];
            let mut left = len;
            while left > 0 {
                let n = left.min(chunk.len() as u64) as usize;
                f.write_all(&chunk[..n]).unwrap();
                left -= n as u64;
            }
        } else {
            f.set_len(len).unwrap();
        }
        drop(f);
        *total += len;
        set_mtime(path, 10_000_000 - seq);
    };
    // deps: files
    let deps = profile.join("deps");
    fs::create_dir_all(&deps).unwrap();
    let ndeps = 4000 * scale;
    for i in 0..ndeps {
        let big = i % 40 == 0;
        let len = if big { 3_000_000 } else { 20_000 };
        let real = i < 2500;
        make(&deps.join(format!("libunit{i}-{i:016x}.rlib")), len, real, &mut total);
    }
    // .fingerprint: dirs with small files
    let fp = profile.join(".fingerprint");
    fs::create_dir_all(&fp).unwrap();
    for i in 0..(2500 * scale) {
        let d = fp.join(format!("unit{i}-{i:016x}"));
        fs::create_dir_all(&d).unwrap();
        for n in ["lib-unit", "lib-unit.json", "dep-lib-unit", "invoked.timestamp"] {
            make(&d.join(n), 200, false, &mut total);
        }
    }
    // build: dirs
    let build = profile.join("build");
    fs::create_dir_all(&build).unwrap();
    for i in 0..(300 * scale) {
        let d = build.join(format!("bs{i}-{i:016x}"));
        fs::create_dir_all(d.join("out")).unwrap();
        for n in ["build-script-build", "output", "stderr", "root-output"] {
            make(&d.join(n), 5_000, i < 60, &mut total);
        }
        make(&d.join("out").join("gen.rs"), 40_000, i < 60, &mut total);
    }
    // incremental: dirs with many files
    let inc = profile.join("incremental");
    fs::create_dir_all(&inc).unwrap();
    for i in 0..(40 * scale) {
        let d = inc.join(format!("crate{i}-{i:016x}")).join("s-abc-def");
        fs::create_dir_all(&d).unwrap();
        for k in 0..700 {
            make(&d.join(format!("{k:04x}-cgu.o")), 60_000, i < 3 && k < 100, &mut total);
        }
    }
    // candidates/: a per-candidate cargo target below the level the trim lists
    let cand = dir.join("candidates").join("cand-1").join("debug").join("deps");
    fs::create_dir_all(&cand).unwrap();
    for i in 0..(3000 * scale) {
        make(&cand.join(format!("c{i}.rlib")), 200_000, false, &mut total);
    }
    fs::write(profile.join(".cargo-lock"), "").unwrap();
    (dir, total)
}

fn time<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let v = f();
    println!("  {label}: {:?}", t.elapsed());
    v
}

fn count(dir: &Path) -> usize {
    let mut n = 0;
    for e in fs::read_dir(dir).unwrap().flatten() {
        n += 1;
        if e.file_type().unwrap().is_dir() {
            n += count(&e.path());
        }
    }
    n
}

#[test]
#[ignore]
fn measure_trim_and_in_use() {
    let root = PathBuf::from(std::env::var("FGOS_MEASURE_DIR").expect("FGOS_MEASURE_DIR"));
    let scale: usize = std::env::var("FGOS_MEASURE_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let mode = std::env::var("FGOS_MEASURE_MODE").unwrap_or_default();
    if mode == "synth" {
        let (dir, total) = time("synth build", || synth(&root, scale));
        println!("synth only: {dir:?} {total} bytes");
        return;
    }
    if mode == "cold-trim" {
        // The tree was built earlier by `synth` mode (and the page/inode caches disturbed since): one trim, as a land does.
        let dir = root.join(format!("land-target-x{scale}"));
        let total = 2_678_000_000u64 * scale as u64;
        let t = Instant::now();
        let used = in_use_by_process(&dir);
        println!("  cold: in_use_by_process: {:?} ({used})", t.elapsed());
        let t = Instant::now();
        let trim = trim_to_budget(&dir, total - 370_000_000, &|_| false);
        println!("  cold: trim_to_budget (walk + remove ~370 MB): {:?} -> {trim:?}", t.elapsed());
        return;
    }
    let (dir, total) = time("synth build", || synth(&root, scale));
    println!("synthetic target x{scale}: {} bytes apparent, {} fs entries", total, count(&dir));

    // The /proc scan, three probes as the anchor had (dir + .cargo-lock of each profile).
    for i in 0..3 {
        let t = Instant::now();
        let used = in_use_by_process(&dir);
        println!("  in_use_by_process #{i}: {:?} (in use = {used})", t.elapsed());
    }

    // size walk only (budget above the size).
    time("trim_to_budget, within budget (one size_of walk)", || {
        assert!(matches!(trim_to_budget(&dir, u64::MAX, &|_| false), Trim::WithinBudget { .. }));
    });
    // the trim itself: remove about 370 MB of the oldest entries.
    let budget = total - 370_000_000;
    let trim = time("trim_to_budget, over budget by ~370 MB (walk + per-entry size+remove)", || {
        trim_to_budget(&dir, budget, &|_| false)
    });
    println!("  result: {trim:?}");
    // the full trim_land_target-shaped call: the land target + a few small ones, with the in-use probe
    let (dir2, total2) = synth(&root, scale);
    let t = Instant::now();
    let others: Vec<PathBuf> = (0..10).map(|i| root.join(format!("small-{i}"))).collect();
    for o in &others {
        fs::create_dir_all(o).unwrap();
        fs::write(o.join("CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55\n").unwrap();
    }
    let shared: Vec<(&Path, u64)> = std::iter::once((dir2.as_path(), total2 - 370_000_000))
        .chain(others.iter().map(|o| (o.as_path(), 1u64 << 30)))
        .collect();
    let trims = trim_shared_to_budget_and_floor(&shared, Some(60 << 30), 0, &in_use_by_process);
    println!("  trim_shared_to_budget_and_floor (real in_use probe), 1 over + 10 small: {:?} -> {:?}", t.elapsed(), trims[0]);
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&dir2);
    for o in &others {
        let _ = fs::remove_dir_all(o);
    }
}
