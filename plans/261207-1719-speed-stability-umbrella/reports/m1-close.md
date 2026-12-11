# M1 close (phase 11)

Date: 2026-12-11. Written by lead `head:lead-forgent-261207-1719-speed-2c4b3` on fg-server2.

Phases 7-10 landed together with all others in `afffec011d`; gate, CI and release are those of `m0-close.md`
(release check ticket `c-1902-1796976639702` green; active release
`sha256:d281481f82dec43e7e386553a94d7edf835461d11967895d91f408767c089d5f`).

## `fgos git status` timing (criterion 10)

- Installed release, before compaction: `fgos git status` exits 0 in **24.3 s** (peak RSS 17 MB). Over the 10 s
  target.
- `fgos git compact` cannot run from the lead's sandbox (the journal is in the main checkout's `.fgos`, read-only
  there). lead:SUPERVISOR ran it on the installed release: 6027 chains compacted; `fgos git status` went from 34 s
  to **13.8 s**.
- Criterion 10 (`[core]`) is therefore not met: 13.8 s against 10 s. Recording it as debt narrows a core criterion,
  which is the owner's call: question `q-mnivqg6lfd` (recommended A, accept as named debt with its own backlog row).
  Phase 11 stays parked on that answer.
