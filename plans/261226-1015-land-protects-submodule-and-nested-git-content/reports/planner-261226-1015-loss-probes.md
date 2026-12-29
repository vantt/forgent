# Which moves lose content: probes of 2026-12-26

Git 2.53.0, code at `b5c1b7df95`. Two methods, both in scratch directories; nothing in the repository was changed.

## 1. Plain Git: `read-tree -m -u <old> <new>`

`keep` is a file the outer repository does not track. "Dry run" is `read-tree -m -n -u`.

| Old path | New path | Result |
|---|---|---|
| submodule, with or without a repository | file or symlink | `keep` and the repository lost, whatever the ignore rules; dry run passes |
| submodule | directory with a file `keep` | not ignored: Git refuses. Ignored: `keep` lost |
| submodule | file `keep`, where a directory `keep/` holds a file | that file lost, ignored or not |
| submodule | directory without a colliding name | nothing lost |
| submodule | removed, or another commit | nothing lost |
| submodule with no files, or only empty directories | file | nothing to lose |
| directory `s` holding submodule `s/m` with content | file `s` | content of `s/m` lost |
| tracked directory holding a repository, all files tracked | file | repository lost; dry run passes |
| the same, one level down | file | repository lost |
| the same | submodule | nothing lost |
| tracked directory holding an ignored nested repository | file | lost by Git, but the present check already refuses it |
| tracked directory holding a nested repository not ignored | file | Git refuses |

## 2. The real doors of `fgos-git`

Temporary tests with the crate's own fixtures, in an export of the commit.

| Door | Shape | Answer | Content |
|---|---|---|---|
| fast-forward | submodule without repository, to file | ok | lost |
| fast-forward | submodule without repository, to directory with the same name | ok | lost |
| fast-forward | submodule without repository, removed | ok | kept |
| fast-forward | clean submodule with repository, to file | ok | lost |
| fast-forward | clean submodule with repository, removed or new commit | `checkout-recovery-required`, branch moved | kept |
| fast-forward | directory with its own repository, to file | ok | lost |
| fast-forward | directory with its own repository, to submodule | `checkout-recovery-required`, branch moved | kept |
| Sync | submodule path to file; directory with a repository to file; plain ignored file | `done` | lost in all three |
| scoped commit refused by a hook | nested repository in `writes`, not ignored | `commit-rejected` | kept |
| scoped commit refused by a hook | nested repository in `writes`, ignored | `commit-rejected` | **lost** |
| scoped commit refused by a hook | submodule path without repository, stray file | `commit-rejected` | kept |

## Not probed

Land and catch-up of the main checkout (they call the same check, by reading), other Git versions, macOS, Windows.
