//! The identity of the Git common directory across a renumbered disk. A journal "written under another device
//! number" is built by seeding the record with that name before the first operation; the directory standing in
//! for the common directory needs no Git.
#![cfg(target_os = "linux")]

use fgos_git::common_dir_identity::{self as identity, IdentityError, Record};
use fgos_git::wal::{
    self, Begin, Intent, ObservedRef, OperationKind, OsFileSystem, Phase, Recovery, Tip, Wal,
};
use fgos_git::ObjectFormat;
use std::fs;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static SERIAL: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "fgos-identity-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        private_dir(&root);
        Self(root)
    }
    fn common(&self) -> PathBuf {
        let common = self.0.join("common");
        private_dir(&common);
        common
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn private_dir(path: &Path) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .unwrap();
}
fn copy_tree(from: &Path, to: &Path) {
    private_dir(to);
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

struct Authority;
impl wal::PublicationAuthority for Authority {
    fn validate_publication_borrow(&self, _: &Intent) -> wal::WalResult<()> {
        Ok(())
    }
}
struct Untouched;
impl wal::RecoveryReader for Untouched {
    fn read_ref(&self, name: &str) -> wal::WalResult<ObservedRef> {
        Ok(ObservedRef::Direct(if name.contains("git-operations") {
            Tip::Oid("b".repeat(40))
        } else {
            Tip::Absent
        }))
    }
    fn candidate_intact(&self, _: &Intent) -> wal::WalResult<bool> {
        Ok(true)
    }
}
fn open(common: &Path) -> Wal {
    Wal::with_filesystem(common, OsFileSystem).unwrap()
}
fn begin(wal: &Wal, id: &str) {
    let intent = Intent {
        kind: OperationKind::PublicationCas,
        request_digest: "a".repeat(64),
        repo_identity: wal.repository_identity().into(),
        resource_set: vec![format!("refs/fgos/events/{id}")],
        authority_binding: "event-seal:machine".into(),
        writer_identity: "performer-1".into(),
        object_format: ObjectFormat::Sha1,
        expected: Tip::Absent,
        next: Tip::Oid("b".repeat(40)),
    };
    let Begin::Created(chain) = wal.begin(id, intent, &Authority).unwrap() else {
        panic!("{id} was not created")
    };
    wal.append(&chain, Phase::Prepared).unwrap();
}
fn record_path(common: &Path) -> PathBuf {
    common.join("fgos/identity.json")
}
fn inode(path: &Path) -> u64 {
    fs::metadata(path).unwrap().ino()
}
fn device_form(path: &Path) -> String {
    let m = fs::metadata(path).unwrap();
    format!("{}:{}", m.dev(), m.ino())
}
/// The bytes of every record of operation `id`, in order.
fn records(common: &Path, id: &str) -> Vec<Vec<u8>> {
    let dir = common.join("fgos/git/operations").join(id);
    let mut paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    paths.iter().map(|path| fs::read(path).unwrap()).collect()
}
/// A journal with one pending operation recorded under a device this machine does not have, and the record
/// that holds that name.
fn renumbered(common: &Path) -> String {
    let old = format!("999999:{}", inode(common));
    private_dir(&common.join("fgos"));
    let record = Record {
        v: 1,
        identity: identity::of_path(common).unwrap(),
        journal_identity: old.clone(),
        aliases: vec![old.clone()],
    };
    fs::write(record_path(common), serde_json::to_vec(&record).unwrap()).unwrap();
    begin(&open(common), "pending");
    old
}

#[test]
fn the_form_uses_the_filesystem_id_on_ext4_and_btrfs_only() {
    let form = |kind, fsid| identity::identity_form(kind, fsid, 66306, 12);
    assert_eq!(form(0xEF53, 0x4dbae7baf355b089), "fsid:4dbae7baf355b089:12");
    assert_eq!(form(0x9123683E, 0xab), "fsid:00000000000000ab:12");
    assert_eq!(form(0x01021994, 0xab), "66306:12");
    assert_eq!(form(0xEF53, 0), "66306:12");
}

#[test]
fn a_fresh_repository_starts_its_journal_with_the_present_form() {
    let temp = Temp::new();
    let common = temp.common();
    let present = identity::of_path(&common).unwrap();
    assert_eq!(open(&common).repository_identity(), present);
    let record = identity::load(&common).unwrap().unwrap();
    assert_eq!(record.journal_identity, present);
    assert_eq!(record.aliases, vec![device_form(&common)]);
    if let Some(rest) = present.strip_prefix("fsid:") {
        let stat = Command::new("stat")
            .args(["-f", "-c", "%i"])
            .arg(&common)
            .output()
            .unwrap();
        let printed = u64::from_str_radix(String::from_utf8_lossy(&stat.stdout).trim(), 16);
        assert_eq!(
            rest,
            format!("{:016x}:{}", printed.unwrap(), inode(&common))
        );
    }
}

#[test]
fn an_existing_journal_keeps_its_device_name_in_the_record() {
    let temp = Temp::new();
    let common = temp.common();
    for dir in ["fgos", "fgos/git", "fgos/git/operations"] {
        private_dir(&common.join(dir));
    }
    let device = device_form(&common);
    let wal = open(&common);
    begin(&wal, "pending");
    assert_eq!(wal.repository_identity(), device);
    let record = identity::load(&common).unwrap().unwrap();
    assert_eq!(record.journal_identity, device);
    assert!(identity::accepts(&common, &device).unwrap());
}

#[test]
fn a_journal_of_another_device_number_takes_new_work_and_recovers_once_the_record_holds_it() {
    let temp = Temp::new();
    let common = temp.common();
    let old = renumbered(&common);
    let before = records(&common, "pending");
    let wal = open(&common);
    assert_eq!(wal.repository_identity(), old);
    begin(&wal, "next");
    assert_eq!(
        wal.recover("pending", &Untouched).unwrap(),
        Recovery::FirstAttemptEligible
    );
    assert_eq!(records(&common, "pending"), before);
}

#[test]
fn without_the_record_the_journal_is_refused_until_a_repair_names_the_old_device() {
    let temp = Temp::new();
    let common = temp.common();
    let old = renumbered(&common);
    let before = records(&common, "pending");
    fs::remove_file(record_path(&common)).unwrap();

    assert_eq!(identity::ensure(&common).unwrap(), None);
    let refusal = open(&common).inspect("pending").unwrap_err().to_string();
    assert!(
        refusal.starts_with("repository-identity-changed: ")
            && refusal.contains("fgos doctor --fix --only git-common-dir-identity"),
        "{refusal}"
    );
    assert!(!record_path(&common).exists());

    let fgos_dir = temp.0.join(".fgos");
    let other = format!("999999:{}", inode(&common) + 1);
    let Err(IdentityError::Refused(why)) =
        identity::repair(&common, &fgos_dir, std::slice::from_ref(&other))
    else {
        panic!("another inode was accepted")
    };
    assert!(why.contains(&other), "{why}");
    assert!(!record_path(&common).exists());

    let repaired = identity::repair(&common, &fgos_dir, std::slice::from_ref(&old)).unwrap();
    assert_eq!(repaired.journal_identity, old);
    let bytes = fs::read(record_path(&common)).unwrap();
    identity::repair(&common, &fgos_dir, std::slice::from_ref(&old)).unwrap();
    assert_eq!(fs::read(record_path(&common)).unwrap(), bytes);
    open(&common).inspect("pending").unwrap();
    assert_eq!(records(&common, "pending"), before);
}

#[test]
fn a_journal_with_only_compacted_receipts_gets_no_record() {
    let temp = Temp::new();
    let common = temp.common();
    for dir in [
        "fgos",
        "fgos/git",
        "fgos/git/operations",
        "fgos/git/compacted",
    ] {
        private_dir(&common.join(dir));
    }
    fs::write(common.join("fgos/git/compacted/done"), b"receipt").unwrap();
    assert_eq!(identity::ensure(&common).unwrap(), None);
    assert!(!record_path(&common).exists());
}

#[test]
fn a_copied_repository_is_refused_although_it_carries_the_record() {
    let temp = Temp::new();
    let common = temp.common();
    let name = {
        let wal = open(&common);
        begin(&wal, "pending");
        wal.repository_identity().to_owned()
    };
    let copy = temp.0.join("copy");
    copy_tree(&common, &copy);
    let carried = fs::read(record_path(&copy)).unwrap();

    assert_eq!(identity::load(&copy).unwrap(), None);
    assert!(!identity::accepts(&copy, &name).unwrap());
    assert_eq!(identity::ensure(&copy).unwrap(), None);
    assert_eq!(fs::read(record_path(&copy)).unwrap(), carried);
    let reader = Wal::open_existing(&copy, OsFileSystem).unwrap();
    assert_eq!(
        reader.inspect("pending").unwrap_err().to_string(),
        "repository-identity-changed"
    );
    assert!(identity::repair(&copy, &temp.0.join(".fgos"), &[name]).is_err());

    fs::write(record_path(&copy), b"{").unwrap();
    assert!(matches!(
        identity::load(&copy),
        Err(IdentityError::Malformed(_))
    ));
}
