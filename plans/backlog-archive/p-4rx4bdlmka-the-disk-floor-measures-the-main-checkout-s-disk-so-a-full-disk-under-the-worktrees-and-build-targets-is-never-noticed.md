---
id: p-4rx4bdlmka
title: The disk floor measures the main checkout's disk, so a full disk under the worktrees and build targets is never noticed
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-24
createdBy: shaper:fgos-ozcg@fg-server2
---

# Why

On 2026-12-24 fg-server2 ran out of space (ENOSPC) on /data, a separate disk bind-mounted at forgent-worktrees, .claude/worktrees and .fgos/runtime/seat, while the disk of the main checkout had 237 GB free. The floors read free space at the main checkout only, so the automatic trim never started. A head's draft file was cut off mid-write.

# Done when

The trim floor, the trim itself and the start floor judge free space on the filesystem that holds each directory they protect, and a filesystem under its floor has the directories on it trimmed. A test with the main checkout and the worktrees on two filesystems shows the trim starting when only the second is under the floor. The build directories fgOS creates are declared once, as a section of their own in the Convention component (kind, root name, path template, opaque properties); the code that creates them and the cleanup both ask it, and the old hardcoded paths are gone. Convention stores and returns the properties and never branches on them; it holds no sizes, free space or lists of existing directories. The Convention spec says so.

# Notes

Owner decision, 2026-12-27: do the measuring fix and the Convention declaration in one change, for the build directories fgOS creates. Reason: a fixed disk cannot be named, because data is written across several disks, so free space is asked of the operating system per directory; and the list of directories comes from one declaration instead of paths spread through the code. Out of scope: directories an agent invents, and the other Convention faults (row p-aq3eeqr7wp). Conditions from the audit (plans/reports/research-261227-1449-convention-data-audit.md, section 5): a top-level section, not a new rule shape; properties are an opaque string map; a writer and the cleanup read it in the same change; the spec and component boundary are updated. A value that must differ per project is configuration, not convention.

Read in code: below_disk_floor(main) and the trim call disk_space(main) (apps/fgos/src/wiring/supervision.rs:2970, apps/fgos/src/wiring/worktree.rs:405). supervisor.diskFreeFloorGb is documented as the filesystem holding the project; its code path was not checked. Second factor: worktree targets --reap keeps every head directory with a build inside cleanup.ttlDays (5 here); 24 directories and about 56 GB went when the owner lowered it to 1 for one run. The head trim only cuts a directory over 15 GB, while most were about 5 GB, so many small ones can still fill a disk after the floor is fixed: consider removing the oldest idle head directories first when under the floor. Related: p-khgtqedkk5, p-hpxdx4w2rf, p-3h3wwbka2r.
