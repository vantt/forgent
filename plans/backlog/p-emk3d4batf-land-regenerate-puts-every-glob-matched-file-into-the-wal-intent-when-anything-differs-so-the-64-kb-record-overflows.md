---
id: p-emk3d4batf
title: "land.regenerate puts every glob-matched file into the WAL intent when anything differs, so the 64 KB record overflows"
status: done
priority: P1
area: supervision
created: 2026-12-08
---

# Why

On 2026-12-08 a branch land refused with prepare: wal-record-too-large. `regenerate` in `packages/supervision/rust/src/land.rs` pushes every tracked file matching a `land.regenerate.files` glob (about 1500 once `**/*.rs` was added) into the land intent as soon as one file differs; each costs a path and a blob id in the record, past the 64 KiB bound. A stale mutation census was enough to trigger it.

# Done when

Only files whose bytes differ from the committed ones enter the land intent; a land whose regeneration changes one file succeeds with the glob set of `.fgos/config.yaml`; an owning test pins it.

# Notes

Found on the landing machine, 2026-12-08. Workaround: regenerate and commit the census before landing. Fixed by commit bc3ebffd21: the land regeneration records in the land intent only the regenerated files whose bytes differ from the committed ones (landed with f9efaaed40).
