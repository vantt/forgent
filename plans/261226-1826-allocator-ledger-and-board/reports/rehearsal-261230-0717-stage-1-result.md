**STOP (incomplete): the recipe's sandbox cannot activate a release on this busy machine. No rehearsal pass condition was measured.**

# Rehearsal stage 1 of the allocator, result (2026-12-30, fg-server2)

## What stopped the run

The release build of the commit under test, with the build directory the brief requires (`export CARGO_TARGET_DIR="$S/target"`),
was refused by the Claude Code `PreToolUse:Bash` hook of the main checkout, `.claude/hooks/scout-block.cjs`:

```
BLOCKED: Access to '$S/target' denied
  Pattern:  target
  Config: /home/vantt/projects/forgent/.claude/.ckignore
```

The hook matches the word `target` in the command text. It calls the block intentional, to keep context small. It is not one of the
recipe's guards. The brief says to stop when a hook refuses a command and not to work around it, so the run did not rename the
directory, edit `.ckignore` or retry. The whole command was refused, so `cargo` never started.

## Done before the stop

| Step | Result |
|---|---|
| Host | `fg-server2`, identity `fg-server2-jdp2bv` |
| `/var/tmp/allocator-rehearsal` | did not exist before this run; **it exists now** |
| Worktree | `/home/vantt/projects/forgent-worktrees/261226-1826-allocator-rehearsal-stage-1`, detached, HEAD `a4cc901b243fea1f65023a86a8248f5a8f295290`, clean |
| Commit ancestry | contains `0ae9924f8b`; does not contain `dfc32d018e` |
| Deny shims | written for `agy claude codex omp pi herdr tmux`; `started.log` is empty |
| `$S/origin.git`, `$S/old`, `$S/new` | cloned; 3370 refs under `refs/fgos/` in each, same count as the main checkout |
| `$S/prev` | copied from the `sha256:5ad2690f…` release; `sourceRevision` `0ae9924f8b89d2d7d464dc54da24ee4f3431b9c4` |
| `$S/bin/fgctl` | same checksum as `~/.local/bin/fgctl` |
| Main checkout | `git status --porcelain` unchanged between the start and the stop (this report was written afterwards) |

## Pass conditions

| Condition | Result |
|---|---|
| `missing` and `deferred` are 0 | not measured |
| Allocator step time of each run | not measured |
| Allocation events under `refs/fgos/events` before and after | not measured |
| What each second run appended | not measured |
| Differences between `old` and `new`, with `heldBy` | not measured |
| Way back to the old release and forward | not run |
| Addition: a person's start under a `no-new` hold | not run |

## Not checked

The guard proof inside `box` (shim paths, masked home, origin URL, no network) was not run, because no box command was run.
No keeper run happened. No agent process was started by this run. No activation, commit or land happened.

## Corrections to the recipe

- `--no-hardlinks` added to the three clones, so that the clones do not change the link counts of object files in the main checkout.
- Found by reading, not yet tried: `scripts/build-rust-distribution.mjs` itself runs `cargo build --release --locked --workspace`,
  so the recipe's separate `cargo build` line is probably redundant.

## Writes outside `$S` and the new worktree

The worktree creation (`fgos worktree create`, which writes Git worktree metadata) and this report. `cargo`
did not run, but when it does it will also use `~/.cargo` for its registry and locks; the brief's stop condition does not name that
exception.

The friction record was not written after all: the same hook refused the `fgos friction record` command, because its detail text
quoted the refusal. It was not reworded. The friction to record: signature `scout-hook-blocks-common-word`, kind `awkward`,
disposition `halted`, subject `plan:261226-1826-allocator-ledger-and-board`; the hook stops a command that only names a build output
directory outside the repository.

## Before the next attempt

1. Get past the hook by a decision, not by a workaround. Either add `!target` to `.claude/.ckignore` for the run (or for good), or
   change the brief to a build directory without that word, such as `$S/cargo-out`.
2. The brief says to stop and ask if `/var/tmp/allocator-rehearsal` exists. It now holds only the setup above, so the next session
   needs permission to reuse it or to delete it.

## Second attempt (same day, after the owner chose build directory `$S/cargo-out`)

The scratch directory was reused with the owner's answer. This section supersedes "What stopped the run" as the current blocker; the
tables above describe the first attempt.

| Step | Result |
|---|---|
| Build and staging of `a4cc901b24` | done, 4m52s; `sourceRevision` of `$S/rel` is `a4cc901b243fea1f65023a86a8248f5a8f295290`; digest `sha256:f47726e6…` |
| Guard proof in both copies | passed: only shim paths, empty `/home/vantt` and `/run/user`, origin is `$S/origin.git`, network unreachable (`$S/out/guard-proof.txt`) |
| `fgctl init --from $S/prev` in `old` and `new` | **refused**, so no release is active in either copy |
| `started.log` | empty |

Refusals in order, with the correction tried:

1. `pin-mismatch`: the committed `.fgos/distribution.json` pins `sha256:ea6b6ada…`. Corrected with `fgctl stage` then
   `fgctl init --override-pin`; the pin file is not changed.
2. `untrusted-driver-directory`: the scratch state directories had mode 0775. Corrected with `chmod 700`.
3. `git-predecessor-writer-live: ... the scan runs inside a PID namespace that hides the host's processes`. **Not corrected.**

Why the third cannot be corrected inside the recipe: a release with `git-wal-v1` always scans the host's processes on activation
(`packages/distribution/rust/src/git_gate.rs`, `admit`), and the scan refuses inside any non-initial PID namespace
(`packages/holder-lock/rust/src/route.rs`). Removing `--unshare-pid` alone is not enough: a read-only probe of a box without it
(`$S/out/pid-namespace-probe.txt`) could not read the working directory of any of 48 real fgOS processes, and an unreadable process
whose arguments run fgOS is refused. So activation needs a machine or virtual machine where no other fgOS process runs, or a quiet
window on this one. No VM tool is installed here (`qemu`, `virsh`, `multipass`, `incus`, `lxc` and `vagrant` are all absent;
`/dev/kvm` exists).

Other differences seen: the clones hold the committed `.fgos/config.yaml`, `distribution.json` and `coexistence.json`, while the
main checkout has uncommitted edits to all three, so the copy's facts may differ from the real ones. Not yet compared.

Seen beside the task and left alone: several `fgosd` processes from `/tmp/fgosd-install-wishes-*` are still running on this machine;
they look like leftovers of tests.

## Third attempt: a virtual machine (owner installed the tools and allowed KVM)

Ubuntu 26.04 cloud image (checksum verified) booted under KVM in `$S/vm`; `bubblewrap` and `rsync` installed on the first boot,
which had network. The next command (power off, boot without network, copy the inputs, prove the guard) was refused as a whole by
the main-checkout delete guard hook: `sh with a computed script: its target cannot be resolved`. The command held a `sh -c` wait
loop and no deletion. Per the brief it was not reworded. The VM was then powered off; no repository data had been copied into it,
and no rehearsal pass condition has been measured.
