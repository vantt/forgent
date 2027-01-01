# Brief: rehearsal stage 2, two machines over one origin

For one ordinary agent session on fg-server2, opened by the owner in `/home/vantt/projects/forgent`, outside a head's cage, after the owner's
yes. You run the stage and write down what you see. You fix no code, commit nothing, land nothing, activate nothing on this machine itself,
touch no real origin and no running session.

Read first, whole: `../release-rehearsal.md` ("Guard for every scratch run", "Stage 1", "Stage 2"), then in this directory
`rehearsal-261230-0059-stage-1-brief.md` (the section on the virtual machine) and `rehearsal-270101-0941-stage-1-run-3-result.md`.

## What differs from the recipe, and why

1. **Two virtual machines on fg-server2 instead of two hosts.** Each has its own disk, boot, clock, machine identity and key. What this
   cannot show is the real network between the two servers; the delay below stands for it. Say so in the report.
2. **`supervisor.claimTakeoverAfterSec` is 600 in both copies, not 1800.** The rule is the same; only the wait is shorter. Pass: takeover after
   600 s and before 900 s, by the observer's own clock.
3. **First check:** a keeper run under a hold, which took 460 s in stage 1.

## Commit and releases

- Under test: `ddf35fbcbe01ff6cb4c96ea7697e603479c3409d`, in the local repository only. Build it from a detached worktree of your own, with
  your own build directory, as stage 1 run 3 did.
- Old release: the active one, source `ed778dc9ce`. Its directory is `releasePath` in `.fgos/installation/activation.json`.
- **Prepare at once; judge nothing before stage 0 passed.** The lead's verify of this commit runs at the same time. The last line of this
  file says how it ended. While it says `running`, do parts A and B and look again. When it says `failed`, stop and tell the owner.

## Part A: the two machines

1. Scratch directory `S=/var/tmp/allocator-rehearsal-4`. Leave `-rehearsal` and `-rehearsal-3` as they are; delete nothing. Stop when less than
   15 GB of disk is free. About 28 GB of memory was free at 12:45: give each machine 8 virtual cores and 8 GB, and look again before you start.
2. Copy the scripts of `/var/tmp/allocator-rehearsal-3/vm`. Make **two new** disks, `a` and `b`, over the same untouched base image, each with its
   own seed (own `instance-id` and host name) and its own ssh port. Never copy a disk that has booted: two copies would share one identity.
3. Install packages online, then boot both offline, as before. Give each a second network card that joins only the two:
   `-netdev socket,id=n1,listen=127.0.0.1:<port>` on `a`, `connect=` on `b`, with different `mac=` values, and fixed addresses inside.
4. In `a`: the bare repository `origin.git`, made from a mirror of the URL the main checkout's `origin` names. `b` reaches it over ssh with a
   key made for this stage, limited in `authorized_keys` to that one repository. The clone in `a` uses the same repository.
5. Put 20 ms of delay on `b`'s second card (`tc qdisc add dev <card> root netem delay 20ms`) and set the clock of `b` 90 s ahead of `a`.
6. In each: one clone `new`, with all `refs/fgos/*`, the shims, `box`, and the guard proof. Go on only when the shims are the only agents, no
   credential is there, and the outside network does not answer. Check `git remote -v` before every run.

## Part B: install, and the held run (in `a` alone)

1. In both: old release, doctor, upgrade to the release under test, store status (`missing`, `deferred`, `integrityErrors` empty).
2. In both: `watcher.enabled` true, `supervisor.claimTakeoverAfterSec` 600, the higher limits of stage 1 (6, 2, 1).
3. In `a`: two keeper runs, a `no-new` hold on everything, two keeper runs, release the hold, one keeper run. Write down every step's time.
   **Pass:** no step over 60 s under the hold, and no claim on origin new while it stands. **Stop:** a step over 60 s.

## Part C: two machines

Write down for each run: time on both clocks, load, the seat (`git ls-remote origin refs/fgos/allocator/seat` and its content), claims on
origin, the board of both.

1. Both: machine identity, presence heartbeat, presence of both seen. Then both run the keeper by turns, three times each.
2. Both at the same instant, three times, so they race for the same work.
3. Stop the keeper and the heartbeat of the seat's holder. The other one runs every minute, heartbeat included, until it takes the seat, 900 s at most.
4. Run the old holder again, twice.
5. Move the bare repository away, run both once, move it back, run both once.

- **Pass:** one holder of the seat at a time; both boards show the same list once synced; the takeover comes in time; the old holder
  writes no assignment afterwards; with origin away no new claim, and the board says why; no discussion or plan is claimed by both.
- **Stop:** two holders, two entries for one phase, a seat epoch that rises without a takeover, an `allocator` failure event while origin is there.
- **Known, no stop:** every start of a head fails by design. A claim taken for such a start must now be gone after the run (stage 1 kept
  it): write down the number of claims after each run. If they grow, report it; that is a finding.

## Hand back

One report in this directory, named by `fgos convention path --kind report --type rehearsal --plan 261226-1826-allocator-ledger-and-board --slug
stage-2-result`, first line pass, stop or incomplete, with the numbers and what was not shown. Copy the raw outputs to `$S/out`, power both machines
off, keep everything. Tell the owner the first line. The lead reads the report by itself.

Stage 0 on `ddf35fbcbe`: passed (2027-01-01, ticket c-30053-1798784504531)
