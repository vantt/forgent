//! The one reader of the operating system's random generator. There is no
//! fallback: when the system source fails the caller gets the error and no
//! id or token is made.

use std::io;

/// Fills `buf` with bytes from the kernel generator.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn fill(buf: &mut [u8]) -> io::Result<()> {
    let mut done = 0;
    while done < buf.len() {
        // SAFETY: writes at most `buf.len() - done` bytes into the unfilled tail of `buf`.
        let n = unsafe {
            libc::getrandom(
                buf[done..].as_mut_ptr().cast::<libc::c_void>(),
                buf.len() - done,
                0,
            )
        };
        if n < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        done += n as usize;
    }
    Ok(())
}

/// Fills `buf` with bytes from the kernel generator.
#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
pub fn fill(buf: &mut [u8]) -> io::Result<()> {
    // getentropy refuses more than 256 bytes per call.
    for chunk in buf.chunks_mut(256) {
        // SAFETY: writes exactly `chunk.len()` bytes into `chunk`.
        let status =
            unsafe { libc::getentropy(chunk.as_mut_ptr().cast::<libc::c_void>(), chunk.len()) };
        if status != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Fills `buf` with bytes from the system-preferred generator.
#[cfg(windows)]
pub fn fill(buf: &mut [u8]) -> io::Result<()> {
    use windows_sys::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };
    let len = u32::try_from(buf.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many random bytes"))?;
    // SAFETY: fills `buf` with the system-preferred generator; no algorithm handle is passed.
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            buf.as_mut_ptr(),
            len,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status != 0 {
        return Err(io::Error::other(format!(
            "the system random generator failed: {status:#x}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn fills_a_buffer_larger_than_one_kernel_call_with_fresh_bytes() {
        let mut a = [0u8; 600];
        let mut b = [0u8; 600];
        fill(&mut a).unwrap();
        fill(&mut b).unwrap();
        assert_ne!(a, b);
        assert!(a.iter().any(|x| *x != 0));
    }
}
