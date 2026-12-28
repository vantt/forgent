# After: what changed and what stays, with the reason

Taken on fg-server2, 2026-12-28, ext4 on NVMe, Git 2.53.0, `measure/measure-lands.sh`. Before is `d026d6d206`; after is
the same commit plus the changed sources, on the same fixture commit. 17,631 tracked files.

## fsync calls, one traced land each

| place | paths before | paths after | branch before | branch after |
|---|---|---|---|---|
| object directories | 263 | 263 | 267 | 267 |
| `objects/` | 4 | 4 | 10 | 10 |
| object files | 16 | 16 | 8 | 8 |
| journal records and directories | 56 | 56 | 137 | 137 |
| ref directories and files | 23 | 21 | 114 | 79 |
| other | 5 | 5 | 8 | 8 |
| **total** | **367** | **365** | **544** | **509** |
| elapsed fsync under strace, load 10 to 17 | 3.0 s | 1.0 s | 5.5 s | 2.3 s |

The limits of criterion 1 (130 and 285) are not met.

## The candidate

Raw `git worktree add` on the fixture, nine alternating runs each, load 18 to 33, `core.fsync=all`:
median 2,014 ms with one checkout worker, 769 ms with eight. Same Git command, same files.

Whole branch lands, the two builds alternating on one fixture, eight each, load 9 to 24:

| median | before | after |
|---|---|---|
| land wall time | 5,308 ms | 5,053 ms |
| merge slot held | 3,571 ms | 3,209 ms |

Three untraced runs per build, taken minutes apart, showed no difference above the noise.

## Kept, and why

- **Every object directory after a fetch (about 260 calls).** Phase 1 syncs only the directories of the fetched objects.
  That drops the sync plain Git's writes get by accident, which the plan puts to the owner (Beyond the rule) and which
  is not answered. Kept; the syncs now run together, 32 at a time.
- **Object files, journal records, pins, the target ref.** Each carries a guarantee (the plan's non-goals).
- **The full candidate checkout.** The small candidate of phase 2 is not built. It changes how an edit in a candidate is
  noticed, where a miss loses work, and it changes `test/git/land.test.mjs`, outside this change's write scope. It stays
  open. The checkout itself is unchanged and only written by more workers.

## Changed

- A ref's directory chain is synced up to the first directory this process already made durable, plus the common
  directory; the whole chain when that directory is replaced during the sync. Proof:
  `a_ref_chain_is_synced_up_to_the_first_durable_directory_and_the_common_directory_always`. The directories above the
  cut get no sync from this step, including for entries that other programs put there.

## Quyết định khi gộp (2026-12-28)

Phần nhớ thư mục đã ghi bền trong `refs.rs` và `wal.rs` đã bỏ trước khi land: nó chỉ bớt 2 trên 367 lần fsync (paths
land) và 35 trên 544 (branch land), đổi lại thêm code khó ở đường an toàn dữ liệu. Số fsync ở trên là số đo khi còn
phần đó. Giữ lại: fsync song song sau fetch và `checkout.workers=8` khi tạo worktree.
