//! The persistent identity of a directory, and the record of the Git common directory's identity and aliases.
//!
//! A block device number can change across a reboot. On ext4 and btrfs the filesystem id of `statfs`, derived
//! from the filesystem UUID, does not, so the identity there is `fsid:<16 hex digits>:<inode>`. Every other
//! filesystem keeps `<device>:<inode>`; macOS and Windows keep the forms they have.
//!
//! `<common dir>/fgos/identity.json` (Linux only) holds the name the journal's records carry and the earlier
//! names of the same directory. A record counts only while its `identity` equals the one computed now, so a
//! copied record grants nothing. The file is read the way the journal reads its own records.
use crate::wal::WalError;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io;
use std::path::Path;

const RECORD_DIR: &str = "fgos";
const RECORD_NAME: &str = "identity.json";

/// Fields of `<common dir>/fgos/identity.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    pub v: u32,
    /// The present form of the common directory.
    pub identity: String,
    /// The name the journal's records carry.
    pub journal_identity: String,
    /// Earlier names of the same directory.
    pub aliases: Vec<String>,
}

#[derive(Debug)]
pub enum IdentityError {
    Io(io::Error),
    /// The record exists and cannot be read as one.
    Malformed(String),
    /// The record is a link or not a regular file, or others could write it. No repair replaces it.
    UnsafePath(String),
    /// A repair that the evidence does not allow; nothing was written.
    Refused(String),
}
impl std::fmt::Display for IdentityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Malformed(text) | Self::Refused(text) => f.write_str(text),
            Self::UnsafePath(text) => write!(f, "git-wal-path-unsafe: {text}"),
        }
    }
}
impl std::error::Error for IdentityError {}
impl From<io::Error> for IdentityError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// The Linux form, from the `statfs` type and filesystem id and the `stat` device and inode. The digits are
/// the ones `stat -f -c %i` prints, zero padded.
pub fn identity_form(fs_type: u64, fsid: u64, dev: u64, ino: u64) -> String {
    const EXT4: u64 = 0xEF53;
    const BTRFS: u64 = 0x9123_683E;
    if matches!(fs_type, EXT4 | BTRFS) && fsid != 0 {
        format!("fsid:{fsid:016x}:{ino}")
    } else {
        format!("{dev}:{ino}")
    }
}

#[cfg(target_os = "linux")]
fn linux_form(stat: &libc::statfs, m: &fs::Metadata) -> String {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: `fsid_t` is two C ints; `libc` only keeps the field private.
    let words: [u32; 2] = unsafe { std::mem::transmute(stat.f_fsid) };
    let fsid = u64::from(words[0]) << 32 | u64::from(words[1]);
    // The magic numbers are 32 bit; `f_type` is signed and narrower on some targets.
    identity_form(u64::from(stat.f_type as u32), fsid, m.dev(), m.ino())
}

/// The present identity of an open directory.
pub fn of_dir(dir: &File) -> io::Result<String> {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: `statfs` is plain C data, valid when zeroed, and `fstatfs` fills it from an open descriptor.
        let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstatfs(dir.as_raw_fd(), &mut stat) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(linux_form(&stat, &dir.metadata()?))
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        device_form(&dir.metadata()?)
    }
    #[cfg(windows)]
    {
        crate::wal::windows_identity(dir)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = dir;
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// The inode part of a name in either form.
pub fn inode_of(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, inode)| inode)
}

/// The present identity of the directory at `path`.
pub fn of_path(path: &Path) -> io::Result<String> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        let c_path = std::ffi::CString::new(path.as_os_str().as_bytes())
            .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
        // SAFETY: a valid C string and a zeroed `statfs` the call fills.
        let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statfs(c_path.as_ptr(), &mut stat) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(linux_form(&stat, &fs::metadata(path)?))
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        device_form(&fs::metadata(path)?)
    }
    #[cfg(windows)]
    {
        let dir = crate::windows_fs::open_directory(path, crate::windows_fs::SHARE_ALL)
            .map_err(io::Error::from)?;
        of_dir(&dir)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(unix)]
fn device_form(m: &fs::Metadata) -> io::Result<String> {
    use std::os::unix::fs::MetadataExt;
    Ok(format!("{}:{}", m.dev(), m.ino()))
}

/// `<device>:<inode>` of the directory at `path`; where there is no device number, its present identity.
pub(crate) fn device_identity(path: &Path) -> io::Result<String> {
    #[cfg(unix)]
    {
        device_form(&fs::metadata(path)?)
    }
    #[cfg(not(unix))]
    {
        of_path(path)
    }
}

/// The record as stored, whether or not it still counts. A record that counts and holds a name with another
/// inode than the directory's is malformed.
fn read_record(common: &Path) -> Result<Option<Record>, IdentityError> {
    if !cfg!(target_os = "linux") {
        return Ok(None);
    }
    let path = common.join(RECORD_DIR).join(RECORD_NAME);
    let malformed = |why: &str| {
        IdentityError::Malformed(format!(
            "{}: {why}; run: fgos doctor --fix --only git-common-dir-identity",
            path.display()
        ))
    };
    // Judged here because the reader answers a link and a FIFO as an I/O or a type failure.
    match fs::symlink_metadata(&path) {
        Ok(m) if !m.is_file() => {
            return Err(IdentityError::UnsafePath(format!(
                "{} is not a regular file; remove it",
                path.display()
            )))
        }
        Ok(_) => (),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let record: Record = match crate::wal::read_json(&path, fgos_durable_file::AGENT_FILE_READ_CAP)
    {
        Ok(record) => record,
        Err(WalError::Io(e)) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(WalError::Io(e)) => return Err(e.into()),
        Err(WalError::UnsafePath(text)) => return Err(IdentityError::UnsafePath(text)),
        Err(e) => return Err(malformed(&e.to_string())),
    };
    if record.v != 1 || record.journal_identity.is_empty() {
        return Err(malformed("unknown version or empty journal identity"));
    }
    let present = of_path(common)?;
    if record.identity == present
        && std::iter::once(&record.journal_identity)
            .chain(&record.aliases)
            .any(|name| inode_of(name) != inode_of(&present))
    {
        return Err(malformed("a name has another inode than the directory"));
    }
    Ok(Some(record))
}

/// The record of `common`, when it counts: its `identity` is the present one. A malformed file is an error.
pub fn load(common: &Path) -> Result<Option<Record>, IdentityError> {
    let Some(record) = read_record(common)? else {
        return Ok(None);
    };
    Ok((record.identity == of_path(common)?).then_some(record))
}

fn record_bytes(record: &Record) -> Result<Vec<u8>, IdentityError> {
    serde_json::to_vec(record).map_err(|e| IdentityError::Malformed(e.to_string()))
}

fn installed<T>(result: Result<T, fgos_durable_file::InstallError>) -> Result<T, IdentityError> {
    result.map_err(|e| IdentityError::Io(io::Error::other(format!("{RECORD_NAME}: {e:?}"))))
}

/// `<common>/fgos`, created private to its owner and made durable.
fn record_dir(common: &Path) -> io::Result<std::path::PathBuf> {
    let dir = common.join(RECORD_DIR);
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    match builder.create(&dir) {
        Ok(()) => fgos_durable_file::sync_directory(common)?,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e),
    }
    Ok(dir)
}

/// What a writer does before it uses the journal: creates the record, or replaces one that no longer counts.
/// Answers the record that counts afterwards. It writes nothing, and answers none, when the name the journal
/// carries cannot be confirmed: a chain carries another name or cannot be read, or only compacted receipts are
/// left (a receipt keeps the name inside a digest). Linux only.
pub fn ensure(common: &Path) -> Result<Option<Record>, IdentityError> {
    if !cfg!(target_os = "linux") {
        return Ok(None);
    }
    // Asked before the record is read: a concurrent first writer installs its record before it creates the
    // journal, so a journal seen here means that writer's record is seen below.
    let journal_exists = common.join("fgos/git/operations").is_dir();
    let present = of_path(common)?;
    let found = read_record(common)?;
    if let Some(record) = &found {
        if record.identity == present {
            return Ok(found);
        }
    }
    let device = device_identity(common)?;
    let mut journal = if journal_exists {
        device.clone()
    } else {
        present.clone()
    };
    // An unreadable journal is reported by the journal's own readers.
    let Ok(names) = crate::wal::journal_names(common) else {
        return Ok(None);
    };
    if names.chains.iter().any(|chain| chain.name != journal) {
        if names.chains.iter().all(|chain| chain.name == present) {
            journal = present.clone();
        } else {
            return Ok(None);
        }
    }
    if names.chains.is_empty() && names.compacted {
        return Ok(None);
    }
    let record = Record {
        v: 1,
        identity: present,
        journal_identity: journal,
        aliases: vec![device],
    };
    let dir = record_dir(common)?;
    let bytes = record_bytes(&record)?;
    if found.is_some() {
        installed(fgos_durable_file::replace_durably(
            &dir,
            RECORD_NAME,
            &bytes,
        ))?;
        return Ok(Some(record));
    }
    match installed(fgos_durable_file::install_once(&dir, RECORD_NAME, &bytes))? {
        fgos_durable_file::Installed::Created => Ok(Some(record)),
        fgos_durable_file::Installed::AlreadyExists => load(common),
    }
}

/// Every name under which the directory is accepted: the present identity, the present `<device>:<inode>` and,
/// from a record that counts, its aliases.
pub(crate) fn accepted_names(common: &Path, record: Option<&Record>) -> io::Result<Vec<String>> {
    let mut names = vec![of_path(common)?, device_identity(common)?];
    if let Some(record) = record {
        names.extend(record.aliases.iter().cloned());
    }
    Ok(names)
}

/// Whether a value recorded for the common directory still names it.
pub fn accepts(common: &Path, recorded: &str) -> Result<bool, IdentityError> {
    let record = load(common)?;
    Ok(accepted_names(common, record.as_ref())?
        .iter()
        .any(|name| name == recorded))
}

/// Whether `recorded` names `dir`, a directory on the filesystem of `common`: its present identity `current`,
/// or `<device>:<inode>` with its inode and a device that is the present one or that of an alias of `common`.
pub(crate) fn accepts_within(
    common: &Path,
    dir: &Path,
    current: &str,
    recorded: &str,
) -> Result<bool, IdentityError> {
    if recorded == current {
        return Ok(true);
    }
    let present = device_identity(dir)?;
    let (Some((device, inode)), Some((_, present_inode))) =
        (split_device_form(recorded), present.split_once(':'))
    else {
        return Ok(false);
    };
    if inode != present_inode {
        return Ok(false);
    }
    if recorded == present {
        return Ok(true);
    }
    Ok(load(common)?.is_some_and(|record| {
        record
            .aliases
            .iter()
            .filter_map(|alias| split_device_form(alias))
            .any(|(alias_device, _)| alias_device == device)
    }))
}

fn split_device_form(name: &str) -> Option<(&str, &str)> {
    let (device, inode) = name.split_once(':')?;
    device.parse::<u64>().ok()?;
    Some((device, inode))
}

/// The names the journal's chains carry, sorted and without repeats, read without judging them.
pub fn journal_names(common: &Path) -> Result<Vec<String>, IdentityError> {
    let names =
        crate::wal::journal_names(common).map_err(|e| IdentityError::Malformed(e.to_string()))?;
    let unique: std::collections::BTreeSet<String> =
        names.chains.into_iter().map(|chain| chain.name).collect();
    Ok(unique.into_iter().collect())
}

/// Why `repair` refuses this journal although every name may have the directory's inode: unfinished operations
/// carry two names. The answer lists the operations under each name.
pub fn unfinished_name_conflict(common: &Path) -> Result<Option<String>, IdentityError> {
    let names =
        crate::wal::journal_names(common).map_err(|e| IdentityError::Malformed(e.to_string()))?;
    Ok(two_unfinished_names(&names.chains))
}

fn two_unfinished_names(chains: &[crate::wal::ChainName]) -> Option<String> {
    let mut by_name = std::collections::BTreeMap::<&str, Vec<&str>>::new();
    for chain in chains.iter().filter(|chain| chain.unfinished) {
        by_name.entry(&chain.name).or_default().push(&chain.id);
    }
    by_name.values_mut().for_each(|ids| ids.sort_unstable());
    (by_name.len() > 1).then(|| format!("unfinished operations carry two names: {by_name:?}"))
}

/// Whether `recorded` names the directory with no record to help: its present identity or `<device>:<inode>`.
pub fn accepts_without_record(common: &Path, recorded: &str) -> io::Result<bool> {
    Ok(accepted_names(common, None)?
        .iter()
        .any(|name| name == recorded))
}

/// Writes the record with `recorded_names`, and the names the chains carry, as aliases, when each of them has
/// the inode of the common directory; otherwise refuses and names the value that does not. The caller has
/// established that the machine is the same. Runs under the `repo-config` lock of `fgos_dir`. Linux only.
pub fn repair(
    common: &Path,
    fgos_dir: &Path,
    recorded_names: &[String],
) -> Result<Record, IdentityError> {
    if !cfg!(target_os = "linux") {
        return Err(IdentityError::Refused(
            "the identity record exists on Linux only".into(),
        ));
    }
    let lock_failed = |e: &dyn std::fmt::Debug| {
        IdentityError::Refused(format!("the repo-config lock was not taken: {e:?}"))
    };
    fs::create_dir_all(fgos_dir.join("locks"))?;
    let mut scope = fgos_holder_lock::LockScope::seeded(vec![]).map_err(|e| lock_failed(&e))?;
    scope
        .acquire(
            "repo-config",
            &std::collections::BTreeMap::from([(
                "fgosDir".into(),
                fgos_dir.to_string_lossy().into_owned(),
            )]),
            fgos_holder_lock::Wait::Ms(5000),
        )
        .map_err(|e| lock_failed(&e))?;

    let present = of_path(common)?;
    let device = device_identity(common)?;
    let inode = inode_of(&device);
    let chains = crate::wal::journal_names(common)
        .map_err(|e| IdentityError::Refused(format!("the journal cannot be read: {e}")))?
        .chains;
    let names: Vec<&String> = recorded_names
        .iter()
        .chain(chains.iter().map(|chain| &chain.name))
        .collect();
    if let Some(other) = names.iter().find(|name| inode_of(name) != inode) {
        return Err(IdentityError::Refused(format!(
            "recorded identity {other} does not have the inode of {} ({present})",
            common.display()
        )));
    }
    if let Some(why) = two_unfinished_names(&chains) {
        return Err(IdentityError::Refused(why));
    }
    // A malformed record does not count and is replaced; an unsafe one stays an error.
    let found = match read_record(common) {
        Err(IdentityError::Malformed(_)) => None,
        other => other?,
    };
    let counted = found.as_ref().filter(|record| record.identity == present);
    let chain_name = chains
        .iter()
        .find(|chain| chain.unfinished)
        .or_else(|| chains.iter().max_by_key(|chain| chain.changed))
        .map(|chain| &chain.name);
    let journal = match (chain_name, counted) {
        (Some(name), _) => name.clone(),
        (None, Some(record)) => record.journal_identity.clone(),
        (None, None) => {
            let given: std::collections::BTreeSet<&String> = recorded_names.iter().collect();
            match (given.len(), given.first()) {
                (1, Some(name)) => (*name).clone(),
                _ => {
                    return Err(IdentityError::Refused(format!(
                        "no operation is left to show the journal's name, and {} names were given",
                        given.len()
                    )))
                }
            }
        }
    };
    let mut aliases = counted.map(|r| r.aliases.clone()).unwrap_or_default();
    for name in names.into_iter().chain([&device]) {
        if *name != present && !aliases.contains(name) {
            aliases.push(name.clone());
        }
    }
    let record = Record {
        v: 1,
        identity: present,
        journal_identity: journal,
        aliases,
    };
    if found.as_ref() != Some(&record) {
        let dir = record_dir(common)?;
        installed(fgos_durable_file::replace_durably(
            &dir,
            RECORD_NAME,
            &record_bytes(&record)?,
        ))?;
    }
    Ok(record)
}
