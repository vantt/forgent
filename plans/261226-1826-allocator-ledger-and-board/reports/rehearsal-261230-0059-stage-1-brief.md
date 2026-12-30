# Brief: rehearsal stage 1 of the allocator, on two scratch copies

For one ordinary agent session on machine fg-server2, opened by the owner in `/home/vantt/projects/forgent`, outside a head's cage.
You run this stage and write down what you see. You fix no code, commit nothing, land nothing, activate nothing on this machine.

Read first, whole:
`/home/vantt/projects/forgent-worktrees/261226-1826-allocator-ledger-and-board-plan/plans/261226-1826-allocator-ledger-and-board/release-rehearsal.md`,
sections "Guard for every scratch run" and "Stage 1". Follow them with the changes below. The recipe has never been run; where a
command does not work, correct the smallest thing, and write down what and why. Never drop a guard to get further.

## Changes to the recipe

1. **Commit under test:** `a4cc901b243fea1f65023a86a8248f5a8f295290` (tip of branch `allocator-ledger-and-board/plan`, host verify passed on
   2026-12-30, 8617 tests, ticket `c-100704-1798559616213`). Make a detached worktree of it with
   `fgos worktree create <path beside the other worktrees> --detach --base allocator-ledger-and-board/plan`, check `git rev-parse HEAD`, and build
   there. Never build in the existing worktrees.
2. **Own build directory:** `export CARGO_TARGET_DIR="$S/target"` for both `cargo build` and `build-rust-distribution.mjs`. The
   shared one mixes crates of other worktrees; that gave two false results on 2026-12-29.
3. **The old release is not the active one.** The active release moved to `dfc32d018e`, which the commit under test does not
   contain. Use the release of `0ae9924f8b`, which it contains. In place of the `activation.json` line:
   `cp -a "/home/vantt/.local/state/fgos/releases/sha256:5ad2690fe5c26777e1a55f7d3a7e1404a188c0fab16b8501f871cca9811a6283" "$S/prev"`, and check that
   `sourceRevision` in its `manifest.json` starts with `0ae9924f8b`. The two releases differ in the message bus only; Store,
   work items, supervision and installation are the same.
4. **If `/var/tmp/allocator-rehearsal` exists already, stop and ask.** Leave it in place at the end: the lead reads it.

## Before the first keeper run

Prove the guard: inside `box new`, `command -v agy claude codex omp pi herdr tmux` must answer only paths under `$S/shims`, `ls /home/vantt`
must show no agent credentials, `git remote -v` must name only `$S/origin.git`, and the network must be unreachable. If one fails, stop.

## One addition, in `new`, after the runs of the recipe

The owner asked whether a held kind of work still starts when a person asks for it. No real agent is needed: the shim logs the attempt.
With the higher limits still set: `fgos supervisor hold --all --level no-new --reason rehearsal`, one keeper run (expected: nothing new starts and
the board names the hold), then start one lead by hand with `fgos session start lead --name <a ready plan>` (expected: the
attempt goes through and a line appears in `started.log`), then `fgos supervisor release-hold --all`. If a session cannot be started in the box
for a reason other than the hold, write that down as not proven.

## Stop at once when

- any real agent process starts, or anything outside `$S` and your new worktree is written;
- a hook refuses a command: do not work around it, report it;
- a stop condition of the recipe holds.

## What to hand back

Write one report, `/home/vantt/projects/forgent/plans/261226-1826-allocator-ledger-and-board/reports/` plus the name that
`fgos convention name --type rehearsal --slug stage-1-result` gives. Leave it uncommitted. Put raw outputs (json, logs) in `$S/out/`. The report holds:

- pass, stop or incomplete, first line;
- every pass condition of the recipe with the number or line that proves it: `missing` and `deferred`, the allocator step's time of
  each run, the count of allocation events under `refs/fgos/events` before and after, what each second run appended;
- a table of every difference between what `old` and `new` would start, with the board's `heldBy`, and which rule explains it;
- the way back: result of going to the old release and forward again, store status before and after;
- the addition above;
- every correction made to the recipe, and what was not checked.

Then tell the owner the first line of the report. No secret or credential goes in the report or the outputs.

# Continue in the virtual machine (lead, 2026-12-30, after three attempts)

Read `rehearsal-261230-0717-stage-1-result.md` first. This section goes before anything above it that says otherwise.

**Why a virtual machine.** Activation scans the processes of the machine and refuses inside a separate process space, so the recipe's
`box` can never activate here. In the virtual machine there is no other fgOS process, no credential and, booted offline, no network.
The build of `a4cc901b24` in `$S/rel` stays valid: do not build again.

**What you may reuse.** Everything in `/var/tmp/allocator-rehearsal` (`$S`) and the worktree made for it. Change 4 above no longer holds. Delete nothing.

**The refused command.** The delete guard refused `sh -c` with a script it could not read. Its own header
(`packages/git/rust/src/delete_guard.rs`) says a false refusal costs a rephrased command, so rephrase it: plain commands, literal paths, no
`sh -c` on the host, no wait loop, run from `$S` and not from the main checkout. That holds for this guard, in this form, only. A refusal that
names a real deletion or a path outside `$S`, or any other hook, still stops the run. Put no deletion in a script file either.

## Steps, each its own command, from `/var/tmp/allocator-rehearsal`

1. `/var/tmp/allocator-rehearsal/vm/boot.sh offline`
2. `/var/tmp/allocator-rehearsal/vm/vm.sh cloud-init status --wait`; run it again by hand until it answers.
3. `/var/tmp/allocator-rehearsal/vm/vm.sh mkdir -p -m 700 /var/tmp/allocator-rehearsal`
4. Copy `bin shims rel prev origin.git vm/setup-in-vm.sh` with `rsync -a` over ssh (key, port and known hosts as in `vm.sh`) to
   `vantt@127.0.0.1:/var/tmp/allocator-rehearsal/`. Never `--delete`. Do not copy the private key, `old` or `new`.
5. `/var/tmp/allocator-rehearsal/vm/vm.sh bash /var/tmp/allocator-rehearsal/setup-in-vm.sh`. It clones both copies, defines `box` without
   `bwrap`, and proves the guard. Go on only when the shims are the only agents found, `/home/vantt` holds no agent credential
   (`.ssh` with `authorized_keys` alone is right), `origin` is `$S/origin.git`, and `network-exit` is not 0.
6. The rest of the recipe, inside the machine, from "Two copies of the same facts" on: write it as script files in `$S/vm`, copy them in, run
   them with `vm.sh bash <file>`. Use `fgctl stage`, then `fgctl init --override-pin`, as in the second attempt. Then the way back, the
   three keeper runs as is, the three with higher limits, and the addition above.
7. Copy the machine's `$S/out` and `started.log` back to `$S/out/vm/`, then power the machine off with `vm.sh sudo poweroff`.

## What differs in the machine, and must be said in the report

- It is a machine of its own, not fg-server2. Work pinned to or claimed by fg-server or fg-server2 shows as elsewhere in both copies: compare
  what is unpinned and unclaimed. If the board answers `older-machine` or holds everything for that reason, write the count and the
  presence it read; that is a result, not a fault of the copy.
- The step time is that of 12 virtual cores: report it as such. If it is over 15 s, also give the time of the other keeper steps.
- The copies hold the committed configuration. The real one differs in one line that matters, `supervisor.maxLeads` 2 for 1, which the run
  with higher limits covers.

If activation is refused in the machine too, stop and write the refusal whole. Append to the same result report; its first line states
the present result.
