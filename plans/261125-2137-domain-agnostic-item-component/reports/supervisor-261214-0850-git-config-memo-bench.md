# Query read path: Git config memo landed and released (supervisor note for the lead)

Main `293fa5dac0` (land of branch `plan/query-read-path-p17`, activated release `293fa5dac01b`) remembers proven Git config facts across processes (`packages/git/rust/src/driver/config_memo.rs`, spec in `docs/platform/git/spec.md`). One `fgos backlog query` now starts 4 contained Git children (`for-each-ref`, two `cat-file`, `ls-tree`) instead of 9; the five removed only re-proved config.

Bench on the activated release, 10 warm runs each, machine load average 6 to 7 (other heads running gates), 2026-12-14 08:48:

| query | median ms | max ms | timings ms |
|---|---|---|---|
| `ready` | 106 | 401 | 99, 99, 100, 103, 106, 111, 114, 115, 116, 401 |
| `order` | 112 | 159 | 103, 104, 105, 107, 112, 116, 125, 126, 152, 159 |
| `what-if p-09351985` | 114 | 135 | 105, 111, 112, 114, 114, 117, 118, 120, 133, 135 |
| `stale-blocked` | 114 | 193 | 108, 110, 111, 113, 114, 116, 119, 122, 124, 193 |

Still above 100 ms. What is left, from a strace of one run: a bwrap availability probe per process (about 9 ms), the bwrap wrapper around each of the 4 Git children, and an in-process phase of roughly 10k `mprotect` calls (about 40 MB of heap) while the event store's files (one 11 MB `events.jsonl`, shards of 4 MB) are read and folded. Phase 18's worker should count from 4 children and look at that fold, not at more spawns.
