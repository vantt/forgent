# Sync merge of trunk into p12-r6 — no conflict, nothing to resolve

Unit `unit-run-1796634548117-6b0e1e6e/producer/1`. Objective: merge the trunk into this phase branch (sync only),
resolve any conflict per `phase-12-integrate-and-close.md` keeping both sides' intent, make no other change.

## What the state was on arrival

`HEAD` was `cd5d5df1d8 chore(sync): merge main` (parents `a8ee068879` + `22e7219c9a`). That is the run's own launch
sync: `unit.json` records `sync.sha = 22e7219c9a` (trunk at launch) with `sync.status = merged` and
`sync.commit.sha = cd5d5df1d8`. The worktree is clean (`git status --porcelain` empty, 0 unmerged paths) and `HEAD`
equals the evaluator baseline `gitBefore = cd5d5df1d8`.

So the merge the objective names had already been performed by the runner before the round started.

## Trunk moved one commit after that sync

```
git ls-remote origin main          -> a7cc2a0dc3
git rev-parse main                 -> a7cc2a0dc3
git rev-list --count HEAD..main    -> 1
git show --name-status main        -> M plans/backlog.md
                                      A plans/backlog/p-hegep72cd2-...-regression-of-p-ljatpf2sfr.md
```

One docs-only trunk commit (`docs(supervisor): write plans/backlog/p-hegep72cd2-...`) arrived at 16:09:58, 45 s
after the sync at 16:09:13. It touches only `plans/backlog.md` and adds one backlog row file.

## No conflict exists — proven by a real three-way merge

The confined worktree's git directory is mounted read-only, so the merge cannot be run in place (see Friction 1).
It was run in a scratch clone of the same repository at the same commits:

```
git clone --no-hardlinks /home/vantt/projects/forgent /tmp/fgos-work/mc
cd /tmp/fgos-work/mc && git checkout -B verify cd5d5df1d8
git merge --no-ff --no-edit a7cc2a0dc3
  -> "Merge made by the 'ort' strategy."
  -> plans/backlog.md | 1 +, one new backlog row file | 21 +
  -> 2 files changed, 22 insertions(+)
git diff --name-only --diff-filter=U   -> empty (no unmerged paths)
```

Why it cannot conflict, stated from the objects rather than from the run:

- `git diff 22e7219c9a HEAD -- plans/backlog.md` is empty — the branch never touched `plans/backlog.md`
  (`git log --full-history 22e7219c9a..HEAD -- plans/backlog.md` lists only the sync merge itself).
- The new trunk file is absent on the branch (`git cat-file -e HEAD:plans/backlog/p-hegep72cd2-....md` fails), so it
  is a pure add.
- The branch's own footprint since the base is 41 files, none of them touched by `a7cc2a0dc3`.

The only `<<<<<<<` / `>>>>>>>` text anywhere in the tree is in
`docs/history/events-jsonl-merge-driver-recurring-write-loss/repro-notes.md`, and it is present identically in both
sides (3 marker lines at `a7cc2a0dc3`, 3 at `cd5d5df1d8`) — it is quoted material, not a merge artifact.

## What was changed

Nothing. The objective's conflict clause did not fire, and its "make no other change" clause stands. `HEAD` is still
`cd5d5df1d8`, identical to the evaluator baseline; this report is the only file added. The residual trunk commit is
docs-only and merges cleanly, so the next round's sync picks it up at no risk.

## Two defects found while cross-checking (reported, not fixed — both outside this unit's scope)

### 1. The branch tip carries a silent revert of trunk's `.fgos/config.yaml`

```
22e7219c9a (base) .fgos/config.yaml -> ffe32ab6   TMPDIR=/var/tmp/r
cd5d5df1d8 (HEAD) .fgos/config.yaml -> 95df4824   TMPDIR=/tmp/r
a7cc2a0dc3 (main) .fgos/config.yaml -> ffe32ab6   TMPDIR=/var/tmp/r
git log --no-merges 8be438dec6..HEAD -- .fgos/config.yaml  -> empty
```

The branch has never authored a change to that file: `95df4824` is the blob the *earlier* sync merge `a8ee068879`
kept from its merge base `250b2784`. Trunk had moved the file forward at `e91235f430` ("keep TMPDIR inside the check
checkout, not /tmp/r"), and the sync merge restored the merge-base blob instead of taking trunk's — exactly backlog
row `p-z5swnbvzm2`, whose fix `1bddcaaf34` landed on trunk 2026-12-06 04:37 but postdates the active release
(`activation.json activatedAt = 2026-12-05T20:02:58Z`), so the running `fgos sync` still exhibits it.

A plain merge does not repair it. The merge base of `HEAD` and `main` is `22e7219c9a`, whose blob is already
`ffe32ab6`, so git sees "only ours changed" and keeps `95df4824`. Trunk then moved it again at `5398176252`
(`/var/tmp/r`), so the divergence survives the merge:

```
merge HEAD + a7cc2a0dc3 -> .fgos/config.yaml stays 95df4824  (branch), not ffe32ab6 (trunk)
```

Keeping both sides' intent there means writing trunk's bytes to `.fgos/config.yaml`, which is outside this unit's
write scope (`plans/.../reports/**`) and is a mechanism fix rather than a file edit. Listed in `needsWrites` and
left for the plan's lead. Landing the branch as-is would revert an owner decision on main.

### 2. The worktree git directory is read-only under confinement

`mount` shows the worktree data rw but its git dir ro:

```
/dev/nvme0n1p2 on .../forgent-worktrees/261205-1653-...-p12r6            type ext4 (rw,...
/dev/nvme0n1p2 on .../forgent/.git/worktrees/261205-1653-...-p12r6       type ext4 (ro,...
```

`git merge a7cc2a0dc3` in place fails with `update_ref failed for ref 'ORIG_HEAD': ... Read-only file system`, and
`git merge-tree --write-tree` fails with `unable to create temporary file: Read-only file system`. So a producer can
neither perform nor verify a merge in place; the merge only becomes observable from a clone outside the sandbox.
This recurs from the earlier sync unit (`unit-run-1796632246479-26ce68db`), which hit the same wall.
