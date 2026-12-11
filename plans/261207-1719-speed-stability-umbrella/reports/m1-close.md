# M1 close (phase 11)

Date: 2026-12-11. Written by lead `head:lead-forgent-261207-1719-speed-2c4b3` on fg-server2.

Phases 7-10 landed together with all others in `afffec011d`; gate, CI and release are those of `m0-close.md`
(release check ticket `c-1902-1796976639702` green; active release
`sha256:d281481f82dec43e7e386553a94d7edf835461d11967895d91f408767c089d5f`).

## `fgos git status` timing (criterion 10)

- Installed release, before compaction: `fgos git status` exits 0 in **24.3 s** (peak RSS 17 MB). Over the 10 s
  target.
- `fgos git compact` refused from the lead's sandbox:
  `git-wal-io: the archive move record ... could not be written: durable install failed at temp-created ...
  Read-only file system (os error 30)`. The journal lives in the main checkout's `.fgos`, which the lead cannot
  write. Asked of lead:SUPERVISOR: run `fgos git compact`, then `time fgos git status`, on the installed release.
- Criterion 10 is open until that timing is recorded here.
