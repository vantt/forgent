//! What "private" means for a lock directory on Windows. Where Unix says mode 0700, Windows says: the directory's
//! access list has no entry that lets Everyone, Users, Authenticated Users or the other broad accounts write to it
//! (the same rule the Git WAL applies to its own directories), and `make_private` gives a directory exactly that:
//! a protected access list that names only its owner, SYSTEM and Administrators.
use std::{ffi::c_void, io, os::windows::ffi::OsStrExt, path::Path, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_SUCCESS, GENERIC_ALL, GENERIC_WRITE},
    Security::{
        AclSizeInformation,
        Authorization::{
            ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW,
            SetNamedSecurityInfoW, SE_FILE_OBJECT,
        },
        CreateWellKnownSid, EqualSid, GetAce, GetAclInformation, GetSecurityDescriptorDacl,
        WinAnonymousSid, WinAuthenticatedUserSid, WinBuiltinGuestsSid, WinBuiltinUsersSid,
        WinInteractiveSid, WinWorldSid, ACE_HEADER, ACL, ACL_SIZE_INFORMATION,
        DACL_SECURITY_INFORMATION, INHERIT_ONLY_ACE, PROTECTED_DACL_SECURITY_INFORMATION,
        PSECURITY_DESCRIPTOR, PSID, SECURITY_MAX_SID_SIZE, WELL_KNOWN_SID_TYPE,
    },
    Storage::FileSystem::{
        DELETE, FILE_APPEND_DATA, FILE_DELETE_CHILD, FILE_WRITE_ATTRIBUTES, FILE_WRITE_DATA,
        FILE_WRITE_EA, WRITE_DAC, WRITE_OWNER,
    },
};

/// ACE type codes; windows-sys does not export them.
const ACCESS_ALLOWED: u8 = 0;
const ACCESS_ALLOWED_OBJECT: u8 = 5;
const ACCESS_ALLOWED_CALLBACK: u8 = 9;
const ACCESS_ALLOWED_CALLBACK_OBJECT: u8 = 11;
const ACCESS_DENIED_KINDS: [u8; 4] = [1, 6, 10, 12];
/// Object ACE flag bits that say a GUID sits before the SID.
const ACE_OBJECT_TYPE_PRESENT: u32 = 0x1;
const ACE_INHERITED_OBJECT_TYPE_PRESENT: u32 = 0x2;
/// Every right that lets a principal add to, change, delete from or take over a directory.
const WRITE_RIGHTS: u32 = FILE_WRITE_DATA
    | FILE_APPEND_DATA
    | FILE_WRITE_EA
    | FILE_WRITE_ATTRIBUTES
    | FILE_DELETE_CHILD
    | DELETE
    | WRITE_DAC
    | WRITE_OWNER
    | GENERIC_WRITE
    | GENERIC_ALL;
/// Full control for the owner (`OW`), SYSTEM and Administrators, inherited by what the directory holds; no entry is
/// inherited from the parent (`P`).
const PRIVATE_SDDL: &str = "D:P(A;OICI;FA;;;OW)(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)";

/// A `LocalAlloc` block released on drop.
struct Local(*mut c_void);
impl Drop for Local {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the block came from the security API that documents `LocalFree` as its release.
            unsafe { LocalFree(self.0) };
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn well_known(kind: WELL_KNOWN_SID_TYPE) -> Option<Vec<u8>> {
    let mut sid = vec![0u8; SECURITY_MAX_SID_SIZE as usize];
    let mut len = sid.len() as u32;
    // SAFETY: `sid` is writable for `len` bytes.
    (unsafe { CreateWellKnownSid(kind, null_mut(), sid.as_mut_ptr() as PSID, &mut len) } != 0)
        .then_some(sid)
}

fn broad_sids() -> Vec<Vec<u8>> {
    [
        WinWorldSid,
        WinBuiltinUsersSid,
        WinAuthenticatedUserSid,
        WinAnonymousSid,
        WinBuiltinGuestsSid,
        WinInteractiveSid,
    ]
    .into_iter()
    .filter_map(well_known)
    .collect()
}

/// Whether one access-list entry lets a broad account write. Denials and inherit-only entries grant nothing. An entry
/// of a kind this cannot read counts as granting, since it cannot say whom it names.
///
/// # Safety
/// `entry` must point at a complete ACE as `GetAce` returns it.
unsafe fn grants_broad_write(entry: *const u8, broad: &[Vec<u8>]) -> bool {
    let header = std::ptr::read_unaligned(entry as *const ACE_HEADER);
    if ACCESS_DENIED_KINDS.contains(&header.AceType)
        || header.AceFlags & INHERIT_ONLY_ACE as u8 != 0
    {
        return false;
    }
    let ace_size = header.AceSize as usize;
    let read_u32 = |offset: usize| -> Option<u32> {
        (offset + 4 <= ace_size).then(|| std::ptr::read_unaligned(entry.add(offset) as *const u32))
    };
    let sid_offset = match header.AceType {
        ACCESS_ALLOWED | ACCESS_ALLOWED_CALLBACK => Some(8),
        ACCESS_ALLOWED_OBJECT | ACCESS_ALLOWED_CALLBACK_OBJECT => read_u32(8).map(|flags| {
            12 + if flags & ACE_OBJECT_TYPE_PRESENT != 0 {
                16
            } else {
                0
            } + if flags & ACE_INHERITED_OBJECT_TYPE_PRESENT != 0 {
                16
            } else {
                0
            }
        }),
        _ => return true,
    };
    let (Some(mask), Some(sid_offset)) = (read_u32(4), sid_offset) else {
        return true;
    };
    if sid_offset >= ace_size {
        return true;
    }
    if mask & WRITE_RIGHTS == 0 {
        return false;
    }
    let sid = entry.add(sid_offset) as PSID;
    broad
        .iter()
        .any(|wide| EqualSid(sid, wide.as_ptr() as PSID) != 0)
}

/// True when `path`'s access list is readable and no entry lets a broad account write to it.
pub(crate) fn is_private(path: &Path) -> bool {
    let wide = wide_path(path);
    let mut dacl: *mut ACL = null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: `wide` is NUL-terminated; the out pointers are writable and `descriptor` is released by `Local`.
    let status = unsafe {
        GetNamedSecurityInfoW(
            wide.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut descriptor,
        )
    };
    if status != ERROR_SUCCESS {
        return false;
    }
    let _descriptor = Local(descriptor);
    // A directory with no access list lets every account write to it.
    if dacl.is_null() {
        return false;
    }
    let mut size = ACL_SIZE_INFORMATION::default();
    // SAFETY: `dacl` is a valid ACL and `size` is the structure the class asks for.
    if unsafe {
        GetAclInformation(
            dacl,
            (&mut size as *mut ACL_SIZE_INFORMATION).cast(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    } == 0
    {
        return false;
    }
    let broad = broad_sids();
    (0..size.AceCount).all(|index| {
        let mut entry: *mut c_void = null_mut();
        // SAFETY: `index` is below the ACE count of `dacl`; `grants_broad_write` reads the entry `GetAce` returned.
        unsafe {
            GetAce(dacl, index, &mut entry) != 0
                && !entry.is_null()
                && !grants_broad_write(entry as *const u8, &broad)
        }
    })
}

/// Replace `path`'s access list with a protected one that names only its owner, SYSTEM and Administrators.
pub(crate) fn make_private(path: &Path) -> io::Result<()> {
    let sddl = wide(PRIVATE_SDDL);
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: `sddl` is NUL-terminated and `descriptor` is released by `Local`.
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            1,
            &mut descriptor,
            null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let _descriptor = Local(descriptor);
    let (mut present, mut defaulted) = (0, 0);
    let mut dacl: *mut ACL = null_mut();
    // SAFETY: `descriptor` is the valid descriptor made above; the out pointers are writable.
    if unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) }
        == 0
        || present == 0
        || dacl.is_null()
    {
        return Err(io::Error::other(
            "the private access list could not be built",
        ));
    }
    let mut wide = wide_path(path);
    // SAFETY: `wide` is NUL-terminated and writable; `dacl` stays valid while `_descriptor` lives.
    let status = unsafe {
        SetNamedSecurityInfoW(
            wide.as_mut_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            dacl,
            null_mut(),
        )
    };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        let cause = io::Error::from_raw_os_error(status as i32);
        Err(io::Error::new(
            cause.kind(),
            format!(
                "setting a private access list on {}: {cause}",
                path.display()
            ),
        ))
    }
}
