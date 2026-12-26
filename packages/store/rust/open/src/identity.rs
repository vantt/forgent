//! The file identity of the git common directory: what tells a moved clone, which keeps its store, from a copied
//! one, which must never write under the same clone id.

use crate::files::{io_error, Layout, Record};
use fgos_git::common_dir_identity::{self, IdentityError};
use fgos_store_core::error::{invalid, Error, ErrorCode};
use std::path::Path;

#[cfg(any(target_os = "macos", windows))]
use std::fs;

#[cfg(any(target_os = "macos", windows))]
fn io_at(path: &Path) -> impl FnOnce(std::io::Error) -> Error + '_ {
    move |e| io_error(path, e)
}

#[cfg(target_os = "macos")]
fn dev_ino(path: &Path) -> Result<String, Error> {
    use std::{
        ffi::{CStr, CString, OsStr},
        fmt::Write as _,
        os::unix::{ffi::OsStrExt as _, fs::MetadataExt as _},
    };

    #[repr(C)]
    struct VolUuidAttr {
        length: u32,
        uuid: [u8; 16],
    }

    let meta = fs::metadata(path).map_err(io_at(path))?;
    let c_path = CString::new(path.as_os_str().as_bytes()).map_err(|_| {
        io_at(path)(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "path holds a NUL byte",
        ))
    })?;
    // SAFETY: `libc::statfs` is a C POD struct whose all-zero bit pattern is valid before `statfs` initializes it.
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c_path` is a valid NUL-terminated C string and `&mut stat` points to a writable `libc::statfs`.
    if unsafe { libc::statfs(c_path.as_ptr(), &mut stat) } != 0 {
        return Err(io_at(path)(std::io::Error::last_os_error()));
    }
    let mount_bytes = stat.f_mntonname.map(|b| b as u8);
    let mount_cstr = CStr::from_bytes_until_nul(&mount_bytes).map_err(|_| {
        io_at(path)(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "statfs returned an unterminated mount path",
        ))
    })?;
    let mount_path = Path::new(OsStr::from_bytes(mount_cstr.to_bytes()));
    let mut attrs = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: 0,
        volattr: libc::ATTR_VOL_INFO | libc::ATTR_VOL_UUID,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    let mut buf = VolUuidAttr {
        length: 0,
        uuid: [0; 16],
    };
    // SAFETY: `mount_cstr` is NUL-terminated; `attrs` requests `ATTR_VOL_INFO | ATTR_VOL_UUID`,
    // matching `VolUuidAttr`'s `u32` length header followed by 16 UUID bytes.
    let rc = unsafe {
        libc::getattrlist(
            mount_cstr.as_ptr(),
            (&mut attrs as *mut libc::attrlist).cast(),
            (&mut buf as *mut VolUuidAttr).cast(),
            std::mem::size_of::<VolUuidAttr>(),
            0,
        )
    };
    if rc != 0 {
        let err = std::io::Error::last_os_error();
        if matches!(
            err.raw_os_error(),
            Some(libc::ENOTSUP | libc::EOPNOTSUPP | libc::EINVAL)
        ) {
            return Err(Error::new(
                ErrorCode::StoreUnsupportedFilesystem,
                format!(
                    "volume at {} (for {}) does not support a persistent volume UUID ({err})",
                    mount_path.display(),
                    path.display()
                ),
            ));
        }
        return Err(Error::new(
            ErrorCode::StoreIo,
            format!(
                "{:?}: {err} (during getattrlist of {} for {})",
                err.kind(),
                mount_path.display(),
                path.display()
            ),
        ));
    }
    if (buf.length as usize) < std::mem::size_of::<VolUuidAttr>()
        || buf.uuid.iter().all(|&byte| byte == 0)
    {
        return Err(Error::new(
            ErrorCode::StoreUnsupportedFilesystem,
            format!(
                "volume at {} (for {}) has no persistent volume UUID",
                mount_path.display(),
                path.display()
            ),
        ));
    }
    let mut hex = String::with_capacity(32);
    for byte in buf.uuid {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    Ok(format!("{hex}:{}", meta.ino()))
}
#[cfg(windows)]
fn dev_ino(path: &Path) -> Result<String, Error> {
    use std::os::windows::{fs::OpenOptionsExt as _, io::AsRawHandle as _};
    use windows_sys::Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{
            FileIdInfo, GetFileInformationByHandleEx, FILE_FLAG_BACKUP_SEMANTICS, FILE_ID_INFO,
        },
    };
    // A directory handle needs backup semantics; no access right beyond attribute reads is asked for.
    let dir = fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .map_err(io_at(path))?;
    let mut info = FILE_ID_INFO {
        VolumeSerialNumber: 0,
        FileId: unsafe { std::mem::zeroed() },
    };
    // SAFETY: the handle is open for the whole call and `info` is a writable `FILE_ID_INFO` of the size passed.
    let ok = unsafe {
        GetFileInformationByHandleEx(
            dir.as_raw_handle() as HANDLE,
            FileIdInfo,
            (&mut info as *mut FILE_ID_INFO).cast(),
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if ok == 0 {
        let err = std::io::Error::last_os_error();
        // ERROR_INVALID_PARAMETER: the file system keeps no 128-bit file id (FAT, some network shares).
        if err.raw_os_error() == Some(87) {
            return Err(Error::new(
                ErrorCode::StoreUnsupportedFilesystem,
                format!("{} has no persistent file id ({err})", path.display()),
            ));
        }
        return Err(io_at(path)(err));
    }
    Ok(format!(
        "{:016x}:{:032x}",
        info.VolumeSerialNumber,
        u128::from_le_bytes(info.FileId.Identifier)
    ))
}
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn dev_ino(_: &Path) -> Result<String, Error> {
    Err(Error::new(
        ErrorCode::StoreUnsupportedPlatform,
        "store identity requires a native file identity driver",
    ))
}
/// The identity a store records for the common directory.
pub(crate) fn of(path: &Path) -> Result<String, Error> {
    #[cfg(target_os = "linux")]
    {
        common_dir_identity::of_path(path).map_err(|e| io_error(path, e))
    }
    #[cfg(not(target_os = "linux"))]
    {
        dev_ino(path)
    }
}

fn record_error(layout: &Layout) -> impl FnOnce(IdentityError) -> Error + '_ {
    move |error| match error {
        IdentityError::Io(e) => io_error(&layout.common_dir, e),
        other => invalid(other.to_string()),
    }
}

/// Keeps what a repair after a renumbered disk needs (Linux).
pub(crate) fn remember(layout: &Layout) -> Result<(), Error> {
    common_dir_identity::ensure(&layout.common_dir)
        .map(|_| ())
        .map_err(record_error(layout))
}

/// Refuses a store of another machine id, and one whose recorded value no longer names this common directory.
pub(crate) fn require(layout: &Layout, record: &Record, machine: &str) -> Result<(), Error> {
    let moved = |detail: String| Error::new(ErrorCode::StoreMoved, detail);
    if record.machine_id != machine {
        return Err(moved(format!(
            "this store belongs to machine {}, not {machine}: fgos.machineId changed after the store was created; restore it, or use a fresh clone for the new id",
            record.machine_id
        )));
    }
    let recorded = &record.common_dir_dev_ino;
    #[cfg(target_os = "linux")]
    {
        if common_dir_identity::accepts(&layout.common_dir, recorded)
            .map_err(record_error(layout))?
        {
            return Ok(());
        }
        let present = of(&layout.common_dir)?;
        if common_dir_identity::inode_of(recorded) == common_dir_identity::inode_of(&present) {
            return Err(moved(format!(
                "{} has the inode this store recorded but another device ({recorded} recorded, {present} now): the disk was renumbered; `fgos doctor --fix --only git-common-dir-identity` repairs it",
                layout.common_dir.display()
            )));
        }
    }
    #[cfg(not(target_os = "linux"))]
    if *recorded == of(&layout.common_dir)? {
        return Ok(());
    }
    Err(moved(format!(
        "{} is a copy of the clone that created this store (created at {}), or was moved to another filesystem; it cannot reuse that store id, use a fresh clone",
        layout.common_dir.display(),
        record.common_dir
    )))
}
