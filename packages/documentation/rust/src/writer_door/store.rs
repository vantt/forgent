//! Where tickets are kept: `.fgos-doc/tickets/` at the root of the checkout the writer works in. It is the one place
//! a worker and a head can both write and the committing host can read. The directory holds its own `.gitignore`
//! (`*`), written before anything else, so no project has to change its ignore file and no clean-tree check or
//! settlement sees it. It is fgOS's own scratch: a ticket older than [`KEEP`] is removed by the next save, and the
//! removal of the checkout takes the whole directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The directory at the checkout root.
pub const DIR: &str = ".fgos-doc";
const TICKETS: &str = "tickets";
const IGNORE: &str = ".gitignore";

/// How long a ticket is kept.
pub const KEEP: Duration = Duration::from_secs(14 * 24 * 60 * 60);

fn plain_directory(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(io::Error::other(format!(
            "{} is a symbolic link: tickets are never written through one",
            path.display()
        ))),
        Ok(meta) if !meta.is_dir() => Err(io::Error::other(format!(
            "{} is not a directory",
            path.display()
        ))),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => fs::create_dir(path),
        Err(e) => Err(e),
    }
}

/// The directory of the tickets of the checkout at `checkout`, made when it is not there: its `.gitignore` first.
pub fn tickets_dir(checkout: &Path) -> io::Result<PathBuf> {
    let root = checkout.join(DIR);
    plain_directory(&root)?;
    let ignore = root.join(IGNORE);
    if !ignore.exists() {
        fs::write(&ignore, "*\n")?;
    }
    let tickets = root.join(TICKETS);
    plain_directory(&tickets)?;
    Ok(tickets)
}

/// Removes the tickets older than [`KEEP`] as of `now`; anything else in the directory is left.
fn prune(tickets: &Path, now: SystemTime) {
    let Ok(listing) = fs::read_dir(tickets) else {
        return;
    };
    for entry in listing.flatten() {
        let path = entry.path();
        let old = entry
            .metadata()
            .ok()
            .filter(|meta| meta.is_file())
            .filter(|_| path.extension().is_some_and(|e| e == "json"))
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age > KEEP);
        if old {
            let _ = fs::remove_file(&path);
        }
    }
}

/// Saves one ticket as `<id>.json` and prunes the old ones; returns the file. The file appears whole or not at all.
pub fn save(checkout: &Path, id: &str, text: &str, now: SystemTime) -> io::Result<PathBuf> {
    let tickets = tickets_dir(checkout)?;
    prune(&tickets, now);
    let target = tickets.join(format!("{id}.json"));
    let staging = tickets.join(format!(".{id}.tmp"));
    fs::write(&staging, text)?;
    fs::rename(&staging, &target)?;
    Ok(target)
}
