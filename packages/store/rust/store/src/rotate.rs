//! The short append-locked rotation stage; publication belongs to phase 04.
use crate::{
    append::{prepare_stream, read_hint, recover},
    errors::{io, Error},
    fsio::{point, sync_dir, write_hwm, FileSystem, OsFileSystem, Point},
    identity::StoreIdentity,
    layout::{Layout, StreamId},
    locks::acquire_append,
};
use std::{fs, path::PathBuf};
#[derive(Debug)]
pub struct Rotation {
    pub segment: Option<PathBuf>,
    pub last_seq: u64,
    pub guarantee: fgos_holder_lock::Guarantee,
}
pub fn rotate(
    layout: &Layout,
    machine: &str,
    stream: &StreamId,
    held_ranks: &[u32],
) -> Result<Rotation, Error> {
    rotate_with_fs(layout, machine, stream, held_ranks, &OsFileSystem)
}
pub fn rotate_with_fs(
    layout: &Layout,
    machine: &str,
    stream: &StreamId,
    held_ranks: &[u32],
    fs: &dyn FileSystem,
) -> Result<Rotation, Error> {
    let seal = crate::locks::acquire_seal(layout, held_ranks, 0, false)?.expect("waited seal");
    rotate_guarded(layout, machine, stream, &seal, fs)
}
pub fn rotate_guarded(
    layout: &Layout,
    machine: &str,
    stream: &StreamId,
    seal: &crate::locks::SealGuard,
    fs: &dyn FileSystem,
) -> Result<Rotation, Error> {
    seal.validate(layout)?;
    let guard = acquire_append(layout, &[crate::locks::SEAL_RANK], fs)?;
    StoreIdentity::sweep_temps_under_append_lock(layout)?;
    let identity = StoreIdentity::open(layout, machine)?;
    let paths = prepare_stream(layout, stream, fs)?;
    let active = recover(&paths, &identity.store_id, stream, &guard, fs)?;
    let high = active
        .events
        .last()
        .map(|e| e.seq)
        .unwrap_or(read_hint(&paths.hwm())?.unwrap_or(0));
    let mut segment = None;
    if let Some(first) = active.events.first() {
        // Write access: flushing a file handle needs it on Windows.
        fs::OpenOptions::new()
            .write(true)
            .open(paths.active())
            .and_then(|f| f.sync_all())
            .map_err(io("sync_file", &paths.active()))?;
        point(fs, Point::AfterRotationFsync)?;
        let target = paths.segment(first.seq, high)?;
        // Recovery rejects overlapping closed ranges, so this name cannot
        // already exist. Never overwrite an immutable segment on a bad input.
        match fs::symlink_metadata(&target) {
            Ok(_) => return Err(crate::errors::invalid("rotation target already exists")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(io("stat", &target)(e)),
        }
        point(fs, Point::BeforeRotationRename)?;
        fs::rename(paths.active(), &target).map_err(io("rename", &target))?;
        point(fs, Point::AfterRotationRename)?;
        sync_dir(&paths.closed())?;
        point(fs, Point::AfterClosedDirFsync)?;
        sync_dir(&paths.root)?;
        point(fs, Point::AfterStreamDirFsync)?;
        if read_hint(&paths.hwm())? != Some(high) {
            write_hwm(&paths.root, high, fs)?;
        }
        segment = Some(target);
    }
    Ok(Rotation {
        segment,
        last_seq: high,
        guarantee: guard.guarantee.clone(),
    })
}
