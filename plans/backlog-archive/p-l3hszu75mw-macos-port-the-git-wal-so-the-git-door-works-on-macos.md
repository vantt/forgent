---
id: p-l3hszu75mw
title: "macOS: port the Git WAL so the Git door works on macOS"
status: done
statusC: done
priority: P2
area: git
workType: task
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-x2in@fg-server2
---

# Why

On macOS every Git-door operation (worktree, land, init, git status) is refused with git-wal-unsupported: packages/git/rust/src/wal.rs has open_trusted returning Unsupported and Directory::path returning an empty path on macOS (about lines 1796 and 1830). 114 of the 147 macOS npm test failures (run 49996400556) trace to it. macOS has the needed primitives (O_DIRECTORY|O_NOFOLLOW, fstat owner and mode check, fstatat, fcntl F_GETPATH, F_FULLFSYNC).

# Done when

The WAL unit tests run and pass on a macOS CI runner; the Git door verbs no longer answer git-wal-unsupported on macOS; durability ordering (rename plus F_FULLFSYNC of file and parent) is proven on macOS; the Linux and Windows behaviour is unchanged.

# Notes

Scoping read 2026-12-17: minimum port is about 40-70 lines at 3-4 sites in wal.rs (store the opened path beside the handle like Windows, widen the cfg of open_trusted, add a child-beneath fstatat check, widen the test gate). The full fd-anchored variant (*at calls at about 60 sites, 400-600 lines) is not recommended. Open: confirm std File::sync_all is F_FULLFSYNC on macOS. Branch with partial macOS work: feat/macos-release-target (tip e537fe6caf); owner decided 2026-12-17 that Windows releases first and macOS follows.
