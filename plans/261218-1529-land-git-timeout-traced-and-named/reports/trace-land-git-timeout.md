# Trace: a land's Git commands on a loaded machine

Phase 2 of `261218-1529-land-git-timeout-traced-and-named`, criterion 3. Taken 2026-12-18 17:24-17:36 (Asia/Saigon)
on this machine (`nproc` 24). Every number below carries the 1-minute load average read by `uptime` just before and
just after its run.

## Method

- **Fixture** (scratch, under `/var/tmp/gt15/fgos-work/land-trace/`, removed after): a bare `origin.git` cloned from
  this repository's `main` at `1da7afd873`; a full clone `main/` of it (15,261 tracked files, the same as the live
  main checkout); 28 linked worktrees added with `git worktree add --no-checkout` (the live checkout has 28); one
  dirty tracked file (`README.md`); 300 untracked files (later 3,000); before each run, two commits pushed to
  `origin.git` from a second clone so `main/` is two commits behind.
- **Probe**: a scratch binary outside the repository that calls `fgos_land::land::land` with a `LandCommand`
  (`paths` or `branch`, target `main`) and `LandPorts` like the land crate's own test (`writer_is_dead` false, no
  consent, capacity or worktree-removal port), built `--release` from the plan branch at `39039d0330`. A paths land
  runs `sync` (fetch, then the catch-up `catch_up_main_checkout_settling`), then the scoped commit and the push.
  `fgos backlog checkpoint` lands its rendered files through this same paths land (`land_paths_held`, Facts row of
  `plan.md`), so the paths runs stand for it; no checkpoint-only Git read exists on this path. The dev host was not
  used: it needs an fgctl-activated project, which the throwaway clone is not.
- **Trace**: `strace -f -tt -s 400 -e trace=execve` (branch run: also `clone3,wait4,openat,flock,poll`; run `f28`:
  also `fsync,fdatasync,syncfs -T`). A Git argv's wall time is its `execve` to its `+++ exited` line. Raw traces were
  scratch and are gone with the fixture; the tables below are what they said.
- **Hand re-time**: the slowest whole-checkout reads run three times each by hand on the live main checkout
  (read-only, `git --no-optional-locks`).

## Runs

| run | land | linked worktrees | untracked | load before → after | land wall | Git processes | wall with a Git alive | wall with no Git alive |
|---|---|---|---|---|---|---|---|---|
| `paths` (first, cold) | paths | 28 | 300 | 27.13 → 25.79 | 90.9 s | 244 | 40.1 s | 53.4 s |
| `branch` (first, cold) | branch | 28 | 300 | 22.37 → 20.17 | 112.8 s (`sync` 38.7 s) | 733 | 30.2 s | 83.5 s |
| `base28` (no strace) | paths | 28 | 300 | 35.06 → 30.68 | 56.4 s | - | - | - |
| `s28u300` | paths | 28 | 300 | 30.07 → 25.30 | 24.8 s | 196 | 4.0 s | 21.5 s |
| `s28u3000` | paths | 28 | 3,000 | 25.30 → 23.28 | 10.2 s | 196 | 2.7 s | 7.6 s |
| `s0u3000` | paths | 0 | 3,000 | 22.75 → 21.64 | 7.3 s | 86 | 2.6 s | 5.1 s |
| `b0` | branch | 0 | 3,000 | 21.19 → 19.61 | 21.5 s (`sync` 4.0 s) | 257 | 8.7 s | 12.8 s |
| `f28` (fsync traced) | paths | 28 | 3,000 | 23.85 → 28.44 | 19.0 s | 196 | 4.2 s | 15.5 s; 230 fsync-family calls, 7.9 s, max 217 ms |

"Git processes" counts `execve("/usr/bin/git")`. Unborrowed reads run inside `bwrap`; its start to Git's `execve`
took a median of 7 ms (p90 9-31 ms, max 136 ms) in every run, so containment start is not the cost.

## Slowest Git argvs (first, cold runs)

Wall time of the one call; deadline from `driver.rs`: a borrowed checkout call (`checkout_call_borrowed`, every
`land_call` and the scoped commit's reads) has the 120 s tree-walk deadline, an unborrowed read the 30 s plumbing one
(`read_deadline`).

| argv | run (load) | wall | deadline | caller | reads |
|---|---|---|---|---|---|
| `ls-files --others --exclude-standard -z` | `paths` (27 → 26) | 16,771 ms | 120 s (14%) | `scoped_commit.rs` `dirty_paths` (paths commit step; 3 calls per paths land) | untracked tree, every directory of the checkout |
| `reset -q --hard <target>` | `branch` (22 → 20) | 11,576 ms | 120 s (10%) | `land.rs` candidate build | every tracked file (writes a 15,261-file checkout) |
| `diff --name-only --no-renames --ignore-submodules=dirty -z` | `paths` (27 → 26) | 8,775 ms | 120 s (7%) | `scoped_commit.rs` `dirty_paths` | every tracked file's stat |
| `push --atomic --porcelain ...` (+ `receive-pack`, `rev-list --objects`) | `paths` (27 → 26) | 4,353 ms | - | push step | object store |
| `fetch --no-write-fetch-head ...` | `branch` (22 → 20) | 4,136 ms | - | `sync` fetch | object store |
| `write-tree` | `paths` (27 → 26) | 1,045 ms | 120 s | scoped commit | index |
| `worktree list --porcelain -z` | `branch` (22 → 20) | 921 ms | 30 s | `refs.rs` `checkouts` | every linked worktree's admin dir |
| `status --porcelain=v2 -z --untracked-files=all` | `branch` (22 → 20) | 476 ms max of 6 | 120 s | catch-up dirty check (`scan_main_checkout_dirty`) and land gate | every tracked file and the untracked tree |
| `read-tree -m -u <old> <new>` | `paths` (27 → 26) | 424 ms | 120 s | catch-up tree update | the move's paths |
| `update-index --refresh` | `paths` (27 → 26) | 170 ms | 120 s | catch-up | every tracked file's stat |

Hand re-time on the live main checkout (15,261 tracked, 22 untracked, 29 worktrees), load 19.40 → 21.05, three runs
each: `ls-files --others --exclude-standard` 3,395 / 75 / 94 ms; `diff --name-only ...` 122 / 30 / 24 ms; `status
--porcelain=v2 --untracked-files=all` 138 / 76 / 149 ms; `worktree list --porcelain` 95 / 10 / 11 ms. Cold (first
run) against warm is a factor of 30 to 45; warm, none is slow.

## What grows with what

| dimension | argv that grows | evidence |
|---|---|---|
| linked worktrees | `symbolic-ref -q` (one per linked worktree per listing) and `rev-parse --show-object-format --show-ref-format` (one per worktree resolution), both from `refs.rs` `checkouts` after each `worktree list` | paths land: 196 Git processes at 28 worktrees against 86 at 0, so 3.9 per linked worktree (`s28u3000` against `s0u3000`): the catch-up lists the worktrees 3 times, each listing followed by ~28 `symbolic-ref`. Branch land: 733 against 257, so 17 per linked worktree: 16 listings in one land. In the cold `paths` run the 28 worktree resolutions of one listing took 23 s of wall (10.25 s to 33.10 s), each Git call 2-8 ms and the rest host time between spawns. |
| untracked entries | none in count; time of `ls-files --others` and `status --untracked-files=all` | 300 → 3,000 untracked: Git processes 196 → 196; `ls-files --others` max 155 ms at 3,000 (warm) |
| tracked files / checkout size | `ls-files --others` (walks every directory), `diff --name-only` and `update-index --refresh` (stat every tracked file), `status`, `reset --hard` (candidate), `write-tree` | cold: 16.8 s, 8.8 s, 11.6 s; warm: under 0.4 s each |
| the move | `read-tree -m -u`, `diff <old> <new>` | 424 ms cold, under 10 ms warm |

## Findings

1. **No Git argv passed its deadline at load 20 to 35**, and none came within half of it: the closest was the scoped
   commit's `ls-files --others --exclude-standard` at 16.8 s against 120 s (14%), cold, load 27. The unborrowed
   (30 s) reads never took more than 0.9 s. The refusals in the friction records (160 s to 2,207 s, `git-timeout`)
   were taken at loads of 50 and above; this machine did not reach that load during the trace window, and the
   phase does not generate load (step 1). Phase 1's refusal detail (the Git command and its prepare, spawn and run
   times) is what will name the call at those loads.
2. **Most of a land's wall time is spent with no Git process alive**: 53 s of 91 s (paths, cold), 84 s of 113 s
   (branch, cold), 15.5 s of 19 s (`f28`). Of that, 7.9 s in `f28` was 230 `fsync`-family calls of the durable
   writes (WAL records and the directories above each pinned ref: the branch trace shows the host opening and
   syncing `refs/fgos/git-operations/<id>`, `refs/fgos/git-operations`, `refs/fgos`, `refs`, `.git`,
   `objects/<xx>` and `objects` in turn, 80 ms to 500 ms each, at load 22). The rest is CPU wait of the host between
   spawns. This time multiplies with the number of Git spawns, so the spawn count is the lever.
3. **The spawn count grows with linked worktrees** (3.9 per worktree for a paths land and a checkpoint, 17 for a
   branch land), from `refs.rs` `checkouts` resolving every listed worktree with its own `rev-parse` and
   `symbolic-ref` after each `worktree list`. `worktree list --porcelain` already prints each worktree's `branch`
   line, so the per-worktree `symbolic-ref` repeats what the listing returned.
4. **The whole-checkout reads are the scoped commit's `dirty_paths`** (`diff --name-only` plus
   `ls-files --others --exclude-standard`, run 3 times in a paths land), not the catch-up's own dirty check
   (`status` 0.2 to 0.5 s, `update-index --refresh` 0.17 s). They cost with the checkout's directory tree, not
   with the paths the land commits.

## Reads phase 3 should change

- `refs.rs` `checkouts` (in phase 3's footprint): take each worktree's branch from the `worktree list --porcelain`
  output instead of a `symbolic-ref` per worktree, and list once per catch-up where `classify_ref_attempt` allows
  (the catch-up lists 3 times). This makes the catch-up's and the branch land's spawn count independent of the
  number of linked worktrees (criterion 4, first half).
- The catch-up's dirty check (`land.rs` `scan_main_checkout_dirty`, in the footprint): restrict `status` and
  `update-index --refresh` to the move's paths plus the declared footprint (criterion 4, second half). At the loads
  measured it is not the slow read; it is the one that would grow cold at higher load.
- **Outside the footprint, named for the lead:** the slowest whole-checkout read of a paths land and a checkpoint is
  `scoped_commit.rs` `dirty_paths` (`ls-files --others` 16.8 s cold, `diff --name-only` 8.8 s cold), which reads the
  whole checkout to commit a handful of paths. Narrowing it to the committed pathspec belongs with phase 3's rule
  ("reads follow the move") but `packages/git/rust/src/scoped_commit.rs` is not in the plan's footprint; adding it is
  the lead's call.

## Follow-up candidates (not this plan's work)

- The host-side durable-write cost (230 fsyncs, 7.9 s per paths land at load 24 to 28): a candidate row for the Git
  crate's WAL and pin writes (batch the directory syncs of one step).
- `reset --hard` of the 15,261-file candidate in a branch land (11.6 s cold): a branch land's candidate build costs
  with the checkout size; a sparse or index-only candidate is a separate design question.
- `fetch` (4.1 s cold, 0.2 s warm) and the merge-slot wait (0 ms here): not slow at this load; no row.
