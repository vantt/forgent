//! Open a regular file beneath a trusted root without following a link at any position (Windows).
//!
//! Windows has no `openat`, so each step opens one path with `FILE_FLAG_OPEN_REPARSE_POINT` (the link itself, never
//! its target) and judges the opened handle: a reparse point (symlink or junction) is `Symlink`, a directory where a
//! file is wanted, or a file where a directory is wanted, is `NotRegular`. Every directory handle stays open without
//! `FILE_SHARE_DELETE` while the [`Dir`] lives, which is what stops another process renaming or replacing that
//! directory (or any ancestor walked to reach it) with a link between the check and the later use: the same guarantee
//! a held descriptor gives on Unix. The leaf is read through the handle that was judged.
//!
//! Windows has no permission bits. [`Dir::mode`], [`OpenedFile::mode`] and [`Dir::file_mode`] report the mode a private
//! file counts as (`0o600`, `0o700` for a directory) and the setters change nothing: a file under the user profile is
//! readable by that user, the administrators and the system only, by the ACL its directory inherits. Setting an
//! explicit ACL is not done here (config spec, gate G4).
use crate::beneath_types::{
    names, plain_name, refused, BeneathError, BeneathRefusal, DirIdentity, Read,
};
use crate::{next_temp_name, sync_directory, InstallError, Installed};
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Storage::FileSystem::{
    GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

/// The mode a private file counts as on a platform with no mode bits.
const PRIVATE_FILE: u32 = 0o600;
const PRIVATE_DIR: u32 = 0o700;

/// How directory components are resolved. Windows has the one way: open each component, judge the handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    Walk,
}

/// What an opened handle is.
struct Judged {
    file: File,
    is_dir: bool,
}

/// Opens `path` itself (a link is not followed) sharing `share`; `None` when it does not exist.
fn open_node(path: &Path, share: u32) -> Result<Option<Judged>, BeneathError> {
    let opened = OpenOptions::new()
        .read(true)
        .share_mode(share)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path);
    let file = match opened {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(BeneathError::Io(error)),
    };
    let attributes = file.metadata().map_err(BeneathError::Io)?.file_attributes();
    if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(refused(BeneathRefusal::Symlink));
    }
    Ok(Some(Judged {
        file,
        is_dir: attributes & FILE_ATTRIBUTE_DIRECTORY != 0,
    }))
}

/// Held while a directory is in use: no other process may delete or rename it, others may read and write inside.
const DIR_SHARE: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE;
/// A leaf read for a moment: a writer may replace it by rename meanwhile.
const LEAF_SHARE: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;

fn open_directory(path: &Path) -> Result<Option<File>, BeneathError> {
    match open_node(path, DIR_SHARE)? {
        None => Ok(None),
        Some(node) if node.is_dir => Ok(Some(node.file)),
        Some(_) => Err(refused(BeneathRefusal::NotRegular)),
    }
}

fn identity_of(file: &File) -> Result<DirIdentity, BeneathError> {
    // SAFETY: `info` is a plain-data out parameter, and the handle is open for the whole call.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle() as HANDLE, &mut info) };
    if ok == 0 {
        return Err(BeneathError::Io(io::Error::last_os_error()));
    }
    Ok(DirIdentity {
        dev: u64::from(info.dwVolumeSerialNumber),
        ino: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    })
}

/// A directory opened without following a link; keep it to re-check the identity before a replace.
#[derive(Debug)]
pub struct Dir {
    handle: File,
    path: PathBuf,
    /// The handles of the directories walked to reach this one, held so none can be swapped for a link.
    _ancestors: Vec<File>,
}
impl Dir {
    pub fn identity(&self) -> Result<DirIdentity, BeneathError> {
        identity_of(&self.handle)
    }
    /// A directory counts as private (`0o700`): there are no mode bits to read.
    pub fn mode(&self) -> Result<u32, BeneathError> {
        Ok(PRIVATE_DIR)
    }
    /// Nothing to change: there are no mode bits.
    pub fn set_mode(&self, _mode: u32) -> Result<(), BeneathError> {
        Ok(())
    }

    /// Open the directory `path` itself without following a link (a link at its last component is refused);
    /// `None` when missing.
    pub fn open(path: &Path) -> Result<Option<Dir>, BeneathError> {
        Ok(open_directory(path)?.map(|handle| Dir {
            handle,
            path: path.to_path_buf(),
            _ancestors: Vec::new(),
        }))
    }

    /// The mode a private file counts as, `None` when `name` does not exist. A link is refused `Symlink`, anything
    /// but a regular file `NotRegular`; `name` must be one plain filename.
    pub fn file_mode(&self, name: &OsStr) -> Result<Option<u32>, BeneathError> {
        plain_name(name)?;
        match open_node(&self.path.join(name), LEAF_SHARE)? {
            None => Ok(None),
            Some(node) if node.is_dir => Err(refused(BeneathRefusal::NotRegular)),
            Some(_) => Ok(Some(PRIVATE_FILE)),
        }
    }

    /// Replace `name` in this directory atomically: a new temporary (exclusive) holding the bytes, synced, renamed over
    /// `name`, then the directory synced. A failure before the rename removes the temporary. The error's `step` is that
    /// of [`InstallError`]; `installed` is set when the rename happened. `mode` has no meaning here.
    pub fn replace(&self, name: &OsStr, bytes: &[u8], _mode: u32) -> Result<(), InstallError> {
        let fail = |source: io::Error, step: &'static str, installed| InstallError {
            source,
            step,
            installed,
            temporary: None,
        };
        plain_name(name).map_err(|e| {
            fail(
                io::Error::new(io::ErrorKind::InvalidInput, e.to_string()),
                "name-check",
                None,
            )
        })?;
        let (temporary, mut file) = loop {
            let temporary = self.path.join(next_temp_name());
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(&temporary)
            {
                Ok(file) => break (temporary, file),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(fail(e, "temp-created", None)),
            }
        };
        let written = (|| -> Result<(), (io::Error, &'static str)> {
            file.write_all(bytes).map_err(|e| (e, "bytes-written"))?;
            file.sync_all().map_err(|e| (e, "file-fsync"))?;
            drop(file);
            fs::rename(&temporary, self.path.join(name)).map_err(|e| (e, "name-installed"))
        })();
        if let Err((source, step)) = written {
            let _ = fs::remove_file(&temporary);
            return Err(fail(source, step, None));
        }
        sync_directory(&self.path).map_err(|e| fail(e, "parent-fsync", Some(Installed::Created)))
    }
}

/// A regular file opened beneath a root, with the identity of the directory that holds it.
#[derive(Debug)]
pub struct OpenedFile {
    file: File,
    parent: DirIdentity,
    _parent_dir: Dir,
}
impl OpenedFile {
    pub fn parent_identity(&self) -> DirIdentity {
        self.parent
    }
    /// A file counts as private (`0o600`): there are no mode bits to read.
    pub fn mode(&self) -> Result<u32, BeneathError> {
        Ok(PRIVATE_FILE)
    }
    /// Nothing to change: there are no mode bits.
    pub fn set_mode(&self, _mode: u32) -> Result<(), BeneathError> {
        Ok(())
    }
    /// Read to the end from this handle, refusing a file longer than `max` bytes. The revision
    /// is of exactly the bytes returned, whatever the path names by now.
    pub fn read(mut self, max: usize) -> Result<Read, BeneathError> {
        let mut bytes = Vec::new();
        (&mut self.file)
            .take(max as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(BeneathError::Io)?;
        if bytes.len() > max {
            return Err(BeneathError::Refused(BeneathRefusal::TooLarge));
        }
        let revision = format!("{:x}", Sha256::digest(&bytes));
        Ok(Read { bytes, revision })
    }
}

/// Walks `dirs` (plain names) below `start`, every step judged; `None` when a directory is missing.
fn walk(start: Dir, dirs: &[&OsStr]) -> Result<Option<Dir>, BeneathError> {
    let mut current = start;
    for name in dirs {
        let path = current.path.join(name);
        let Some(handle) = open_directory(&path)? else {
            return Ok(None);
        };
        let mut ancestors = std::mem::take(&mut current._ancestors);
        ancestors.push(current.handle);
        current = Dir {
            handle,
            path,
            _ancestors: ancestors,
        };
    }
    Ok(Some(current))
}

/// [`open_beneath`] with a chosen strategy; there is one.
pub fn open_beneath_with(
    _strategy: Strategy,
    root: &Path,
    relative: &Path,
) -> Result<Option<OpenedFile>, BeneathError> {
    let mut names = names(relative)?;
    let leaf = names.pop().ok_or_else(|| refused(BeneathRefusal::Escape))?;
    let Some(root) = Dir::open(root)? else {
        return Ok(None);
    };
    let Some(dir) = walk(root, &names)? else {
        return Ok(None);
    };
    let Some(node) = open_node(&dir.path.join(leaf), LEAF_SHARE)? else {
        return Ok(None);
    };
    if node.is_dir {
        return Err(refused(BeneathRefusal::NotRegular));
    }
    Ok(Some(OpenedFile {
        file: node.file,
        parent: dir.identity()?,
        _parent_dir: dir,
    }))
}

/// Open `relative` (a plain downward path) beneath `root` for reading. A missing root, directory
/// or file is `Ok(None)`; a link anywhere, an escape or a non-regular leaf is a refusal.
pub fn open_beneath(root: &Path, relative: &Path) -> Result<Option<OpenedFile>, BeneathError> {
    open_beneath_with(Strategy::Walk, root, relative)
}

/// Open the directory `relative` (a plain downward path) beneath `root` without creating anything.
/// A missing root or directory is `Ok(None)`; a link anywhere or a non-directory is a refusal.
pub fn open_dir_beneath(root: &Path, relative: &Path) -> Result<Option<Dir>, BeneathError> {
    let names = names(relative)?;
    let Some(root) = Dir::open(root)? else {
        return Ok(None);
    };
    walk(root, &names)
}

/// Create the directories of `relative` beneath `root` that are missing and return the last one, every step judged
/// without following a link. Existing directories are kept. `mode` has no meaning here.
pub fn ensure_dir_beneath(root: &Path, relative: &Path, _mode: u32) -> Result<Dir, BeneathError> {
    let names = names(relative)?;
    let Some(mut current) = Dir::open(root)? else {
        return Err(BeneathError::Io(io::ErrorKind::NotFound.into()));
    };
    for name in names {
        let path = current.path.join(name);
        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(BeneathError::Io(e)),
        }
        let Some(handle) = open_directory(&path)? else {
            return Err(BeneathError::Io(io::ErrorKind::NotFound.into()));
        };
        let mut ancestors = std::mem::take(&mut current._ancestors);
        ancestors.push(current.handle);
        current = Dir {
            handle,
            path,
            _ancestors: ancestors,
        };
    }
    Ok(current)
}
