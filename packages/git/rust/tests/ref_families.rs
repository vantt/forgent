//! The locks of the handed ref families: which lock a publication of a ref is made under, the records an earlier
//! release made of the ref holding `event-seal`, and the way back to that release.
#![cfg(target_os = "linux")]

use crate::families;

use fgos_git::{
    wal::{self, FileSystem},
    *,
};
use fgos_holder_lock::{acquire, Acquire, BorrowedHandle, Handle, LockScope, Mode, Resource, Wait};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

/// The same families as an earlier release published them: every one under `event-seal`.
const fn old(prefix: &'static str) -> RefFamily {
    RefFamily::local(prefix, "event-seal")
}
const EARLIER: &[RefFamily] = &[
    old("refs/fgos/claims/plan/"),
    old("refs/fgos/presence/"),
    old("refs/fgos/mail-bodies/"),
];

fn git(path: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

const WINDOW: &str = "refs/fgos/window/";
/// A family published under `event-seal` that no lock was retired for.
const WINDOWS: &[RefFamily] = &[RefFamily::local(WINDOW, "event-seal")];

struct World {
    root: PathBuf,
    driver: GitDriver,
    repo: RepoHandle,
    seal: PathBuf,
}
impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
impl World {
    fn new() -> Self {
        use std::os::unix::fs::PermissionsExt;
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = fgos_process::test_support::temp_dir().join(format!(
            "fgos-ref-families-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
        git(&root, &["init", "-q", "repo"]);
        let path = root.join("repo");
        let fence = path.join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        std::fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        let driver = GitDriver::new(&root).unwrap();
        let repo = match driver.resolve_repo(&path, &path).unwrap() {
            ResolveRepo::Repository(repo) => repo,
            _ => panic!("a repository"),
        };
        let seal = root.join("event-seal.lock");
        Self {
            root,
            driver,
            repo,
            seal,
        }
    }
    fn lock(&self, name: &str) -> (Handle, PathBuf) {
        let path = if name == "event-seal" {
            self.seal.clone()
        } else {
            self.root.join(format!("{name}.lock"))
        };
        match acquire(
            &Resource::new(name, &path),
            Mode::Ex,
            Wait::Ms(30_000),
            2000,
        ) {
            Acquire::Acquired(handle) => (handle, path),
            other => panic!("{other:?}"),
        }
    }
    /// Runs `work` on a port of `reference` as `families` say it is published, under `stop` if it names a step.
    fn publish<T>(
        &self,
        families: &'static [RefFamily],
        reference: &RefName,
        writer: &str,
        stop: &'static str,
        work: impl FnOnce(&PublicationPort<'_, Stop>) -> Result<T>,
    ) -> Result<T> {
        let lock = ref_family_of(families, reference.as_str()).unwrap().lock;
        // The window refs publish under `event-seal` at its registry path; EARLIER's refs use the world's own file.
        let (mut handle, path) = if lock == "event-seal" && !reference.as_str().starts_with(WINDOW)
        {
            self.lock(lock)
        } else {
            let resource = ref_lock(&self.repo, families, reference).unwrap();
            match acquire(&resource, Mode::Ex, Wait::Ms(30_000), 2000) {
                Acquire::Acquired(handle) => (handle, resource.path),
                other => panic!("{other:?}"),
            }
        };
        let authority = HolderAuthority::new(
            &self.repo,
            &mut handle,
            &path,
            families,
            reference.clone(),
            writer,
        )?;
        work(&PublicationPort::with_filesystem(
            &self.driver,
            authority,
            Stop(stop),
        ))
    }
    fn tip(&self, reference: &RefName) -> ExpectedTip {
        match self
            .driver
            .resolve_commit_ref(&self.repo, reference.as_str())
            .unwrap()
        {
            Some(oid) => ExpectedTip::Oid(oid),
            None => ExpectedTip::Absent,
        }
    }
    /// One publication of a new commit on `reference`: whether this invocation's swap won.
    fn swap(
        &self,
        families: &'static [RefFamily],
        reference: &RefName,
        writer: &str,
        stop: &'static str,
        id: &str,
        expected: &ExpectedTip,
    ) -> Result<bool> {
        self.publish(families, reference, writer, stop, |port| {
            let tree = port.write_tree(&self.repo, &[])?;
            let who = || Identity {
                name: "a".into(),
                email: "a@b".into(),
            };
            let next = port.write_commit(
                &self.repo,
                &CommitInput {
                    tree,
                    parents: vec![],
                    author: who(),
                    committer: who(),
                    author_date: "1 +0000".into(),
                    committer_date: "1 +0000".into(),
                    message: id.as_bytes().to_vec(),
                },
            )?;
            let receipt = port.compare_and_swap(
                &self.repo,
                reference,
                expected,
                &ExpectedTip::Oid(next),
                id,
            )?;
            Ok(matches!(
                receipt.attribution,
                Attribution::ThisInvocationWonCas
            ))
        })
    }
    fn chains(&self) -> usize {
        wal::Wal::open(&self.repo)
            .unwrap()
            .retained(100)
            .unwrap()
            .len()
    }
    fn drain(&self) -> RefDrain {
        drain_ref_chains(
            &self.driver,
            &self.repo,
            families::FAMILIES,
            &self.seal,
            None,
            30_000,
        )
        .unwrap()
    }
}
struct Stop(&'static str);
impl FileSystem for Stop {
    fn checkpoint(&self, step: &'static str) -> std::io::Result<()> {
        if step == self.0 {
            Err(std::io::Error::other("crash probe"))
        } else {
            Ok(())
        }
    }
}
fn name(name: &str) -> RefName {
    RefName::parse(name).unwrap()
}

#[test]
fn a_port_takes_only_the_lock_the_family_of_its_ref_names() {
    let world = World::new();
    for (lock, reference, granted) in [
        ("claim-ref", "refs/fgos/claims/plan/a", true),
        ("event-seal", "refs/fgos/claims/plan/a", false),
        ("presence-ref", "refs/fgos/claims/plan/a", false),
        ("event-seal", "refs/fgos/events/m", true),
        ("claim-ref", "refs/fgos/events/m", false),
        ("claim-ref", "refs/fgos/claims/plan/a/b", false),
        ("event-seal", "refs/fgos/unknown/m", false),
    ] {
        let (mut handle, path) = world.lock(lock);
        let authority = HolderAuthority::new(
            &world.repo,
            &mut handle,
            &path,
            families::FAMILIES,
            name(reference),
            "writer",
        );
        assert_eq!(authority.is_ok(), granted, "{lock} for {reference}");
    }
}

#[test]
fn a_ref_lock_follows_event_seal_and_never_another_ref_lock() {
    let world = World::new();
    let order = |held: &str, next: &str| {
        let (handle, _) = world.lock(held);
        let scope = LockScope::seeded(vec![BorrowedHandle::new(&handle).unwrap()]).unwrap();
        scope.assert_can_acquire(next).is_ok()
    };
    for lock in ["claim-ref", "presence-ref", "mail-body-ref"] {
        assert!(order("event-seal", lock), "{lock} under event-seal");
        assert!(!order(lock, "event-seal"), "event-seal under {lock}");
        for other in ["claim-ref", "presence-ref", "mail-body-ref"] {
            assert!(!order(lock, other), "{other} under {lock}");
        }
    }
}

#[test]
fn records_of_an_earlier_release_are_finished_before_the_new_lock_publishes() {
    // A finished record, one that never reached its attempt, and one whose attempt has no outcome.
    for stop in ["", "after-pin-cas", "before-target-cas"] {
        let world = World::new();
        let body = name("refs/fgos/mail-bodies/machine");
        world
            .swap(
                EARLIER,
                &body,
                "mailbox-body",
                "",
                "first",
                &ExpectedTip::Absent,
            )
            .unwrap();
        let tip = world.tip(&body);
        let left = world.swap(EARLIER, &body, "mailbox-body", stop, "second", &tip);
        assert_eq!(left.is_err(), !stop.is_empty(), "{stop}: {left:?}");
        let tip = world.tip(&body);
        let blocked = world.swap(families::FAMILIES, &body, "mailbox-body", "", "new", &tip);
        assert!(
            blocked.is_err(),
            "{stop}: the earlier record stands in the way"
        );
        assert!(has_retired_chains(&world.repo, families::FAMILIES, &body, &world.seal).unwrap());

        let drain = world.drain();

        assert_eq!(drain.left, Vec::<String>::new(), "{stop}");
        assert_eq!(world.chains(), 0, "{stop}");
        assert!(!has_retired_chains(&world.repo, families::FAMILIES, &body, &world.seal).unwrap());
        let tip = world.tip(&body);
        assert!(
            world
                .swap(families::FAMILIES, &body, "mailbox-body", "", "after", &tip)
                .unwrap(),
            "{stop}"
        );
    }
}

#[test]
fn the_way_back_leaves_an_earlier_release_nothing_of_the_new_locks_in_its_way() {
    for (reference, stop) in [
        "refs/fgos/claims/plan/example",
        "refs/fgos/presence/machine",
        "refs/fgos/mail-bodies/machine",
    ]
    .into_iter()
    .flat_map(|r| ["", "after-pin-cas", "before-target-cas"].map(|stop| (r, stop)))
    {
        let world = World::new();
        let claim = name(reference);
        world
            .swap(
                families::FAMILIES,
                &claim,
                "one",
                "",
                "first",
                &ExpectedTip::Absent,
            )
            .unwrap();
        let tip = world.tip(&claim);
        let left = world.swap(families::FAMILIES, &claim, "one", stop, "second", &tip);
        assert_eq!(
            left.is_err(),
            !stop.is_empty(),
            "{reference} {stop}: {left:?}"
        );
        let tip = world.tip(&claim);
        assert!(
            world
                .swap(EARLIER, &claim, "two", "", "early", &tip)
                .is_err(),
            "{reference} {stop}: the earlier release is refused while the record stands"
        );

        let drain = world.drain();

        assert_eq!(drain.left, Vec::<String>::new(), "{reference} {stop}");
        assert_eq!(world.chains(), 0, "{reference} {stop}");
        let tip = world.tip(&claim);
        assert!(
            world
                .swap(EARLIER, &claim, "two", "", "back", &tip)
                .unwrap(),
            "{reference} {stop}"
        );
    }
}

/// During an upgrade an earlier release still guards a ref with `event-seal` while this one holds the family's lock:
/// the two exclude nothing, so the swap of the ref decides between them.
#[test]
fn of_an_earlier_and_a_new_writer_racing_on_one_tip_at_most_one_wins() {
    let world = World::new();
    let claim = name("refs/fgos/claims/plan/example");
    let mut wins = 0;
    for round in 0..12 {
        // What a release finds left of the other one is finished first, as its door does.
        world.drain();
        let tip = world.tip(&claim);
        let barrier = std::sync::Barrier::new(2);
        let (old, new) = std::thread::scope(|threads| {
            let race = |families: &'static [RefFamily], writer: &'static str| {
                let (world, claim, tip, barrier) = (&world, &claim, &tip, &barrier);
                threads.spawn(move || {
                    barrier.wait();
                    let id = format!("{writer}-{round}");
                    world.swap(families, claim, writer, "", &id, tip)
                })
            };
            let old = race(EARLIER, "earlier");
            let new = race(families::FAMILIES, "new");
            (old.join().unwrap(), new.join().unwrap())
        });
        let won = [&old, &new]
            .iter()
            .filter(|r| matches!(r, Ok(true)))
            .count();
        assert!(won <= 1, "round {round}: {old:?} {new:?}");
        assert_eq!(world.tip(&claim) != tip, won == 1, "round {round}");
        wins += won;
    }
    assert!(wins > 0, "no round was decided by the swap");
}

#[test]
fn records_of_a_family_published_under_event_seal_are_finished() {
    for stop in ["", "after-pin-cas", "before-target-cas"] {
        let world = World::new();
        let window = name("refs/fgos/window/alpha.100.machine");
        world
            .swap(
                WINDOWS,
                &window,
                "writer",
                "",
                "first",
                &ExpectedTip::Absent,
            )
            .unwrap();
        let tip = world.tip(&window);
        let left = world.swap(WINDOWS, &window, "writer", stop, "second", &tip);
        assert_eq!(left.is_err(), !stop.is_empty(), "{stop}: {left:?}");

        let drain = drain_ref_chains(
            &world.driver,
            &world.repo,
            WINDOWS,
            &world.seal,
            None,
            30_000,
        )
        .unwrap();

        assert_eq!(drain.left, Vec::<String>::new(), "{stop}");
        assert_eq!(world.chains(), 0, "{stop}");
    }
}

const MIRRORED_MAIL: &[RefFamily] = &[RefFamily {
    published: true,
    ..RefFamily::local("refs/fgos/mail-bodies/", "event-seal")
}];

impl World {
    /// A mail-body fetch as an earlier release made it (the publication port, under `event-seal`), stopped after
    /// the download; `settled` records its outcome and compacts nothing, as `git recover` does.
    fn left_fetch(&self, body: &RefName, settled: bool) {
        let url = self.root.join("remote").display().to_string();
        let path = self.root.join("repo");
        git(&self.root, &["init", "-q", "--bare", "remote"]);
        git(&path, &["remote", "add", "origin", &url]);
        let spec = format!("{}:refs/fgos/mail-bodies/other", body.as_str());
        git(&path, &["push", "-q", "origin", &spec]);
        let (mut handle, seal) = self.lock("event-seal");
        let authority = HolderAuthority::new(
            &self.repo,
            &mut handle,
            &seal,
            MIRRORED_MAIL,
            body.clone(),
            "mailbox-body",
        )
        .unwrap();
        let port = PublicationPort::with_filesystem(&self.driver, authority, Stop("after-fetch"))
            .with_remote(RemoteGrant {
                name: "origin".into(),
                pinned_url: url,
            });
        let mapping = "+refs/fgos/mail-bodies/*:refs/fgos/remotes/origin/mail-bodies/*";
        let id = port
            .fetch_refs(&self.repo, "origin", &[mapping.into()])
            .unwrap_err()
            .operation_id
            .unwrap();
        drop(port);
        drop(handle);
        if settled {
            self.driver
                .recover_transfer(&self.repo, vec![], "mailbox-body", &id)
                .unwrap();
        }
    }
    /// The journal now goes by another name of the same directory, as after a renumbered disk was repaired: the
    /// records already on disk keep the earlier one.
    fn rename_journal(&self) {
        use std::os::unix::fs::MetadataExt;
        let common = self.repo.common_dir();
        let record = common.join("fgos/identity.json");
        let mut identity: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap();
        let ino = std::fs::metadata(common).unwrap().ino();
        identity["journalIdentity"] = format!("7:{ino}").into();
        std::fs::write(&record, serde_json::to_vec(&identity).unwrap()).unwrap();
    }
}

/// A mail-body record that carries an earlier name of the repository is still this repository's: it is finished like
/// any other record of the retired lock, whether its attempt has an outcome or not.
#[test]
fn records_under_an_earlier_repository_name_are_finished() {
    for settled in [false, true] {
        let world = World::new();
        let body = name("refs/fgos/mail-bodies/machine");
        world
            .swap(
                EARLIER,
                &body,
                "mailbox-body",
                "",
                "first",
                &ExpectedTip::Absent,
            )
            .unwrap();
        world.left_fetch(&body, settled);
        world.rename_journal();

        assert!(has_retired_chains(&world.repo, families::FAMILIES, &body, &world.seal).unwrap());
        let drain = world.drain();

        assert_eq!(drain.left, Vec::<String>::new(), "{settled}");
        assert_eq!(world.chains(), 0, "{settled}");
        let tip = world.tip(&body);
        assert!(world
            .swap(families::FAMILIES, &body, "mailbox-body", "", "after", &tip)
            .unwrap());
    }
}

/// A transfer never writes the local ref, so one recorded under an authority this publication cannot rebuild (here
/// another writer) never refuses the ref's next publication.
#[test]
fn a_transfer_of_another_authority_never_refuses_a_local_publication() {
    for settled in [false, true] {
        let world = World::new();
        let body = name("refs/fgos/mail-bodies/machine");
        let path = world.root.join("repo");
        git(
            &path,
            &[
                "-c",
                "user.name=a",
                "-c",
                "user.email=a@b",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "c",
            ],
        );
        git(&path, &["update-ref", body.as_str(), "HEAD"]);
        world.left_fetch(&body, settled);

        let tip = world.tip(&body);
        let won = world.swap(families::FAMILIES, &body, "other-writer", "", "next", &tip);

        assert!(won.unwrap(), "{settled}");
    }
}
