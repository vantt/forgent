//! A first-come-first-served write queue across processes, in which the order does not come from the kernel.
//!
//! Neither `flock` nor its documentation promises which waiter is woken first, so no two waiters ever wait for the
//! same lock here. Each takes a numbered ticket file and locks it for as long as it waits and writes. It then waits
//! for the lock of the next lower ticket that exists, so every lock has one waiter. The number is one more than the
//! highest ticket present, chosen and locked under a short guard lock; the guard is the only contended lock, held
//! for one directory listing and one file creation.
//!
//! A killed process: the kernel drops its locks. Its successor then gets the ticket it waited for while the file is
//! still there (a normal release removes it first), removes it and goes on to the next lower one, so a killed
//! waiter never lets its successor pass the holder in front of it.

use std::{
    fs::{self, File, OpenOptions},
    io,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
};

pub fn flock(file: &File, operation: libc::c_int) -> io::Result<()> {
    loop {
        // SAFETY: the descriptor is open for as long as `file` is borrowed.
        if unsafe { libc::flock(file.as_raw_fd(), operation) } == 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

pub fn lock_file(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

fn highest_below(dir: &Path, limit: u64) -> io::Result<Option<u64>> {
    let mut found = None;
    for entry in fs::read_dir(dir)? {
        let number = entry?.file_name().to_str().and_then(|n| n.parse().ok());
        found = found.max(number.filter(|n| *n < limit));
    }
    Ok(found)
}

/// A place in the queue; dropping it leaves the queue.
pub struct Ticket {
    dir: PathBuf,
    number: u64,
    // Closed after the file is removed (`drop` runs before the fields are dropped).
    _lock: File,
}

impl Ticket {
    /// Join the back of the queue in `dir` (which holds only tickets; `guard` lies outside it).
    pub fn take(dir: &Path, guard: &Path) -> io::Result<Self> {
        let guard = lock_file(guard)?;
        flock(&guard, libc::LOCK_EX)?;
        let number = highest_below(dir, u64::MAX)?.unwrap_or(0) + 1;
        let lock = lock_file(&dir.join(number.to_string()))?;
        flock(&lock, libc::LOCK_EX)?;
        Ok(Self {
            dir: dir.to_owned(),
            number,
            _lock: lock,
        })
    }

    /// Block until every ticket taken before this one has left.
    pub fn wait(&self) -> io::Result<()> {
        while let Some(before) = highest_below(&self.dir, self.number)? {
            let path = self.dir.join(before.to_string());
            let file = match File::open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            flock(&file, libc::LOCK_SH)?;
            // Still there only if its owner died; a number is not reused while a higher ticket exists.
            remove(&path)?;
        }
        Ok(())
    }
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        // A file left behind is what a killed owner leaves, which the successor handles.
        let _ = remove(&self.dir.join(self.number.to_string()));
    }
}
