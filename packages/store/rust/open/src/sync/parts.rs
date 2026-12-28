//! A body longer than one item: cut into pieces, and put together again before anything is made of it. The pieces
//! are named by the hash of the whole, so a body sent again only fills what is still missing.

use crate::files::io_error;
use fgos_store_core::{envelope::sha256, error::Error};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use super::wire::Body;

/// Pieces older than this belong to a body nobody is sending any more.
const KEPT: Duration = Duration::from_secs(3600);
/// A body of more pieces than this is not one the store sends.
const MAX_PIECES: u32 = 4096;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Part {
    id: String,
    index: u32,
    of: u32,
    /// The bytes of this piece, in hexadecimal.
    data: String,
}

/// The pieces of `bytes`, each small enough for an item of `max` bytes.
pub(super) fn cut(bytes: &[u8], max: usize) -> Vec<Part> {
    let size = (max.saturating_sub(256) / 2).max(1);
    let id = sha256(bytes).replace("sha256:", "");
    let of = u32::try_from(bytes.len().div_ceil(size)).unwrap_or(u32::MAX);
    bytes
        .chunks(size)
        .zip(0..)
        .map(|(piece, index)| Part {
            id: id.clone(),
            index,
            of,
            data: piece.iter().map(|b| format!("{b:02x}")).collect(),
        })
        .collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok())
        .collect()
}

fn dir(root: &Path) -> PathBuf {
    root.join("sync/parts")
}

/// Keeps one piece; the whole body once every piece is there.
pub(super) fn add(root: &Path, part: &Part, now_ms: u64) -> Result<Option<Body>, Error> {
    let named = !part.id.is_empty() && part.id.bytes().all(|c| c.is_ascii_hexdigit());
    let Some(data) =
        unhex(&part.data).filter(|_| named && part.index < part.of && part.of <= MAX_PIECES)
    else {
        return Ok(None);
    };
    let dir = dir(root);
    drop_old(&dir, now_ms);
    let whole = dir.join(&part.id);
    fs::create_dir_all(&whole).map_err(|e| io_error(&whole, e))?;
    fgos_durable_file::replace_unsynced(&whole, &part.index.to_string(), &data)
        .map_err(|e| io_error(&whole, e.source))?;
    let mut bytes = Vec::new();
    for index in 0..part.of {
        match fs::read(whole.join(index.to_string())) {
            Ok(piece) => bytes.extend(piece),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io_error(&whole, e)),
        }
    }
    let _ = fs::remove_dir_all(&whole);
    if sha256(&bytes).replace("sha256:", "") != part.id {
        return Ok(None);
    }
    Ok(serde_json::from_slice(&bytes).ok())
}

fn drop_old(dir: &Path, now_ms: u64) {
    let now = UNIX_EPOCH + Duration::from_millis(now_ms);
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .is_ok_and(|at: SystemTime| now.duration_since(at).is_ok_and(|age| age > KEPT));
        if old {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}
