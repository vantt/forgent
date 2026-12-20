//! What the no-follow door says on every platform: the refusal names, the error, the identity of a directory
//! and the shape of a read. The per-platform `beneath` module supplies the opens.
use std::ffi::OsStr;
use std::io;
use std::path::{Component, Path};

/// A named reason the path may not be opened. None of them carries file content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeneathRefusal {
    /// The root, a directory component or the leaf is a symlink.
    Symlink,
    /// The relative path is absolute, empty or has `..`, or resolution left the root.
    Escape,
    /// The leaf is not a regular file, or a directory component is not a directory.
    NotRegular,
    /// The file is longer than the bound given to [`OpenedFile::read`].
    TooLarge,
}

#[derive(Debug)]
pub enum BeneathError {
    Refused(BeneathRefusal),
    Io(io::Error),
}
impl std::fmt::Display for BeneathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(why) => write!(f, "refused: {why:?}"),
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for BeneathError {}

/// Device and inode of a directory, for a re-check that a path still names the same directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirIdentity {
    pub dev: u64,
    pub ino: u64,
}

/// `name` is one plain filename: not empty, not `.` or `..`, no separator.
pub(crate) fn plain_name(name: &OsStr) -> Result<(), BeneathError> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(only)), None) if only == name => Ok(()),
        _ => Err(refused(BeneathRefusal::Escape)),
    }
}

/// The bytes read from an [`OpenedFile`] and their revision (sha256, lowercase hex).
#[derive(Debug)]
pub struct Read {
    pub bytes: Vec<u8>,
    pub revision: String,
}

pub(crate) fn refused(why: BeneathRefusal) -> BeneathError {
    BeneathError::Refused(why)
}

/// Split a relative path into plain names; anything that is not a plain downward path is an escape.
pub(crate) fn names(relative: &Path) -> Result<Vec<&OsStr>, BeneathError> {
    let mut out = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(name) => out.push(name),
            Component::CurDir => {}
            _ => return Err(refused(BeneathRefusal::Escape)),
        }
    }
    if out.is_empty() {
        return Err(refused(BeneathRefusal::Escape));
    }
    Ok(out)
}
