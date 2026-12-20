//! Event Store owns clone identities; the machine id is the Identity component's.
use crate::errors::invalid;
use crate::{
    envelope::{line, valid_timestamp},
    errors::{Error, ErrorCode},
    layout::Layout,
};
use crate::{errors::io, validation::valid_store_id};
use fgos_identity::machine::valid_machine_id;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
fn moved(detail: impl Into<String>) -> Error {
    Error::new(ErrorCode::EventStoreStoreMoved, detail)
}
/// The machine id Event Store names refs with: the git-config override when
/// set, else the one the Identity component minted under the state root.
pub fn machine_id(config_value: Option<&str>, state_root: &Path) -> Result<String, Error> {
    let value = match config_value {
        Some(value) => value.to_owned(),
        None => fgos_identity::machine::read(state_root).map_err(|e| match e {
            fgos_identity::Error::Io(e) => io("read_machine_id", state_root)(e),
            e => Error::new(ErrorCode::EventStoreMachineId, e.to_string()),
        })?,
    };
    if !valid_machine_id(&value) {
        return Err(Error::new(
            ErrorCode::EventStoreMachineId,
            "invalid machine id in the git config key fgos.machineid: correct it with git config fgos.machineid <id>, or unset it to use the machine id file",
        ));
    }
    Ok(value)
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoreIdentity {
    pub v: u32,
    pub store_id: String,
    pub machine_id: String,
    pub created_at: String,
    pub common_dir: String,
    /// File identity of the common directory: `<st_dev>:<st_ino>` on Linux,
    /// `<volume-uuid-32-lowercase-hex>:<st_ino>` on macOS, `<volume-serial-16-lowercase-hex>:<file-id-32-lowercase-hex>`
    /// on Windows (the 128-bit NTFS/ReFS file id of the directory).
    pub common_dir_dev_ino: String,
}
#[cfg(target_os = "linux")]
fn dev_ino(path: &Path) -> Result<String, Error> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::metadata(path).map_err(io("metadata", path))?;
    Ok(format!("{}:{}", meta.dev(), meta.ino()))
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

    let meta = fs::metadata(path).map_err(io("metadata", path))?;
    let c_path = CString::new(path.as_os_str().as_bytes()).map_err(|_| {
        io("statfs", path)(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "path holds a NUL byte",
        ))
    })?;
    // SAFETY: `libc::statfs` is a C POD struct whose all-zero bit pattern is valid before `statfs` initializes it.
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c_path` is a valid NUL-terminated C string and `&mut stat` points to a writable `libc::statfs`.
    if unsafe { libc::statfs(c_path.as_ptr(), &mut stat) } != 0 {
        return Err(io("statfs", path)(std::io::Error::last_os_error()));
    }
    let mount_bytes = stat.f_mntonname.map(|b| b as u8);
    let mount_cstr = CStr::from_bytes_until_nul(&mount_bytes).map_err(|_| {
        io("statfs", path)(std::io::Error::new(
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
                ErrorCode::EventStoreUnsupportedFilesystem,
                format!(
                    "volume at {} (for {}) does not support a persistent volume UUID ({err})",
                    mount_path.display(),
                    path.display()
                ),
            ));
        }
        return Err(Error::new(
            ErrorCode::EventStoreIo,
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
            ErrorCode::EventStoreUnsupportedFilesystem,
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
        .map_err(io("open", path))?;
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
                ErrorCode::EventStoreUnsupportedFilesystem,
                format!("{} has no persistent file id ({err})", path.display()),
            ));
        }
        return Err(io("file_id", path)(err));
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
        ErrorCode::EventStoreUnsupportedPlatform,
        "store identity requires a native file identity driver",
    ))
}
pub(crate) fn random_id() -> Result<String, Error> {
    fgos_identity::text::random_hex128().map_err(|e| {
        if e.kind() == std::io::ErrorKind::Unsupported {
            Error::new(ErrorCode::EventStoreUnsupportedPlatform, e.to_string())
        } else {
            io("read_random", Path::new("<os random source>"))(e)
        }
    })
}
impl StoreIdentity {
    /// Recovery only: caller must hold event-append and exclude live initializers.
    /// Phase 02 calls this before initialization, never concurrently with publication.
    pub fn sweep_temps_under_append_lock(layout: &Layout) -> Result<(), Error> {
        fgos_durable_file::sweep_stale_temps(&layout.root)
            .map_err(io("sweep_temps", &layout.root))?;
        let mut removed = false;
        let entries = match fs::read_dir(&layout.root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(io("read_dir", &layout.root)(e)),
        };
        for entry in entries {
            let entry = entry.map_err(io("read_dir_entry", &layout.root))?;
            if entry
                .file_name()
                .to_str()
                .and_then(|n| n.strip_prefix("store."))
                .and_then(|n| n.strip_suffix(".tmp"))
                .is_some_and(valid_store_id)
            {
                fs::remove_file(entry.path()).map_err(io("remove_file", &entry.path()))?;
                removed = true;
            }
        }
        if removed {
            crate::fsio::sync_dir(&layout.root)?;
        }
        Ok(())
    }

    pub fn open(layout: &Layout, machine: &str) -> Result<Self, Error> {
        let bytes = fs::read(layout.store()).map_err(io("read", &layout.store()))?;
        let identity: Self = serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
        if identity.v != 1
            || !valid_store_id(&identity.store_id)
            || !valid_timestamp(&identity.created_at)
        {
            return Err(invalid("malformed store identity"));
        }
        if !valid_machine_id(machine) || identity.machine_id != machine {
            return Err(moved(format!(
                "this store belongs to machine {}, not {machine}: fgos.machineId changed after the store was created; restore it, or use a fresh clone for the new id",
                identity.machine_id
            )));
        }
        // A moved clone keeps the inode of its common directory, so the store keeps its id wherever the clone now
        // lives; the recorded path is where it was created. A copy has a new inode and must never reuse the store id.
        if identity.common_dir_dev_ino != dev_ino(&layout.common_dir)? {
            return Err(moved(format!(
                "{} is a copy of the clone that created this store (created at {}), or was moved to another filesystem; it cannot reuse that store id, use a fresh clone",
                layout.common_dir.display(),
                identity.common_dir
            )));
        }
        Ok(identity)
    }
    /// First append only. Caller MUST hold event-append across this call (phase 02).
    /// This function never re-mints an existing or malformed store.json.
    pub fn initialize_under_append_lock(
        layout: &Layout,
        machine: &str,
        created_at: &str,
    ) -> Result<Self, Error> {
        match fs::symlink_metadata(layout.store()) {
            Ok(_) => return Self::open(layout, machine),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(io("stat", &layout.store())(e)),
        }
        if !valid_machine_id(machine) || !valid_timestamp(created_at) {
            return Err(invalid("invalid machine id or creation timestamp"));
        }
        let identity = Self {
            v: 1,
            store_id: random_id()?,
            machine_id: machine.into(),
            created_at: created_at.into(),
            common_dir: layout
                .common_dir
                .to_str()
                .ok_or_else(|| invalid("common directory must be UTF-8"))?
                .into(),
            common_dir_dev_ino: dev_ino(&layout.common_dir)?,
        };
        fs::create_dir_all(&layout.root).map_err(io("create_dir_all", &layout.root))?;
        // Persist newly created directory entries as well as store.json itself.
        for parent in [layout.root.parent().unwrap(), layout.common_dir.as_path()] {
            crate::fsio::sync_dir(parent)?;
        }
        fgos_durable_file::install_once(&layout.root, "store.json", &line(&identity)?)
            .map_err(|e| io("install_once", &layout.root.join("store.json"))(e.source))?;
        Self::open(layout, machine)
    }
}
