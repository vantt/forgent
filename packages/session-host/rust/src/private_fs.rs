//! Owner-only folders and append-only files for the lineage records. On Unix the mode is applied at creation (folder
//! 0700, file 0600); Windows has no mode bits, so the same calls create the folder or file with the account's default
//! access control and the mode is not applied.

use std::fs::{DirBuilder, File, OpenOptions};
use std::path::Path;

/// Mode of a lineage folder.
pub const DIR_MODE: u32 = 0o700;
/// Mode of a lineage file.
pub const FILE_MODE: u32 = 0o600;

/// Creates `dir` and its missing parents, each with mode 0700 on Unix.
pub fn create_dir_all(dir: &Path) -> std::io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, DIR_MODE);
    builder.create(dir)
}

/// Opens `file` for appending, creating it with mode 0600 on Unix when it is missing.
pub fn open_append(file: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, FILE_MODE);
    options.open(file)
}
