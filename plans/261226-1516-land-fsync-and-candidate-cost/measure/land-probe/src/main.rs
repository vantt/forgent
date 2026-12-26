use fgos_git::{GitDriver, RemoteGrant, ResolveRepo};
use fgos_land::land::{land, LandCommand, LandPorts};
use std::{
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

// land-probe <root> <branch|paths> <value> <id-prefix>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = Path::new(&a[1]);
    let main = root.join("main");
    let driver = GitDriver::new(&root.join("state")).unwrap();
    let repo = match driver.resolve_repo(&main, &main).unwrap() {
        ResolveRepo::Repository(r) => r,
        _ => panic!("not a repository"),
    };
    let grant = RemoteGrant {
        name: "origin".into(),
        pinned_url: root.join("origin.git").to_str().unwrap().into(),
    };
    let n = AtomicU64::new(0);
    let next = || format!("{}-{}", a[4], n.fetch_add(1, Ordering::Relaxed));
    let ports = LandPorts {
        git: &driver,
        repo: &repo,
        remote: &grant,
        writer: "fixture",
        operation_id: &next,
        writer_is_dead: &|_| false,
        wait_ms: 30_000,
        slot_wait_ms: 30_000,
        load_1m: None,
        capacity: None,
        consent: None,
        sibling: None,
    };
    let mut c = LandCommand {
        target: Some("main".into()),
        message: "probe land".into(),
        ..Default::default()
    };
    if a[2] == "branch" {
        c.branch = Some(a[3].clone());
    } else {
        c.paths = Some(vec![a[3].clone()]);
    }
    let t = std::time::Instant::now();
    let r = land(&c, &ports);
    println!("wall_ms={} result={:?}", t.elapsed().as_millis(), r);
}
