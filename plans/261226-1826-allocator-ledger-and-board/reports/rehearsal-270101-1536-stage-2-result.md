**INCOMPLETE: no stop condition held, and the seat passed every check, but one pass condition failed (with origin away the board does not say why) and "no plan claimed by both" was only weakly exercised (no head could start).**

# Rehearsal stage 2, two machines over one origin (2027-01-01)

Brief: `rehearsal-270101-1241-stage-2-brief.md`. Commit under test `ddf35fbcbe` (release `sha256:57a9f8732c05…`), old release source `ed778dc9ce` (`sha256:d68831b4…`). Stage 0 had passed. Two KVM guests on fg-server2 (8 virtual cores, 8 GB each), booted offline, joined by one private link with 20 ms delay on `b`; `b`'s clock 90 s ahead. Guest times are UTC, host times +07. Machines: `rehearsal-a-txu6ay`, `rehearsal-b-hyx7rl`.

Raw outputs: `/var/tmp/allocator-rehearsal-4/out/` (`c/<label>/` per run, `summary.txt`, `partb.txt`, `takeover.txt`, `vm/a`, `vm/b`).

**Not shown:** the real network between the two servers (the delay stands for it), a real terminal host, any real agent, a scheduler driving the keeper.

## Pass conditions

| Condition | Result |
|---|---|
| Part B: no step over 60 s under a `no-new` hold | met: longest held step `snapshot` 22.6 s, `wake` 17.6 s (stage 1: 220 to 238 s) |
| Part B: no new claim on origin under the hold | met: 0 refs added or moved |
| One holder of the seat at a time | met: `a` at epoch 1, then `b` at epoch 2; the epoch rose once, at the takeover |
| Both boards show the same list once synced | met: 0 differences once both had run. Before a machine's own run its board is older (see "Boards") |
| Takeover after 600 s and before 900 s | met: 640 s after `a`'s last seat write, 646 s after `b`'s run that first saw it, both on `b`'s clock |
| The old holder writes no assignment afterwards | met: `a`'s ledger unchanged over two runs |
| Origin away: no new claim | met: claim, seat, ledger, event and presence refs unchanged |
| Origin away: the board says why | **not met** (finding 1) |
| No discussion or plan claimed by both | held, but weakly: only one claim was added in the whole stage, by `a` |
| Step 1: presence of both seen | **not met at step 1**: `a` did not list `b` until `b` had taken the seat (finding 2) |

Stop conditions: never two holders, never two entries for one phase on a board, no epoch rise without a takeover, no `allocator` failure event while origin was there.

## Part B, `a` alone

Both copies: `missing`, `deferred`, `integrityErrors` empty after the upgrade. Watcher on, takeover 600 s, limits 6 / 2 / 1.

| Run of `a` | total | `allocator` | `snapshot` | `wake` | claims |
|---|---|---|---|---|---|
| run 1 | 68 s | 10.7 s | 11.2 s | 39.2 s | 47 → 48 |
| run 2 | 71 s | 10.6 s | 11.7 s | 40.3 s | 48 |
| held 1 | 48 s | 3.5 s | 22.6 s | 17.6 s | 48 |
| held 2 | 38 s | 2.7 s | 15.5 s | 16.2 s | 48 |
| after release | 37 s | 2.4 s | 3.7 s | 28.3 s | 48 |

## Part C, every run

Claims on origin were **48 after every run below**. Seat `a` is epoch 1, seat `b` epoch 2.

| Run | clock `a` / `b` | load `a` / `b` | seat | `a`: total, `allocator` (ms) | `b`: total, `allocator` (ms) |
|---|---|---|---|---|---|
| 01 `a` | 08:01:20 / 08:03:06 | 1.02 / 0.12 | a | 37179, 4270 | |
| 02 `b` | 08:03:19 / 08:05:27 | 0.36 / 0.35 | a | | 14544, 2390 |
| 03 `a` | 08:06:26 / 08:08:17 | 1.22 / 0.30 | a | 57006, 6738 | |
| 04 `b` | 08:08:22 / 08:10:09 | 0.52 / 0.46 | a | | 13696, 2224 |
| 05 `a` | 08:10:50 / 08:12:46 | 1.05 / 0.22 | a | 51825, 9977 | |
| 06 `b` | 08:12:45 / 08:14:38 | 0.47 / 0.39 | a | | 10418, 1932 |
| 07 both | 08:15:47 / 08:17:49 | 1.51 / 0.46 | a | 46495, 5346 | 15215, 2757 |
| 08 both | 08:19:13 / 08:21:20 | 1.49 / 0.32 | a | 50489, 5964 | 18273, 2913 |
| 09 both | 08:21:27 / 08:23:19 | 1.00 / 0.30 | a | 31697, 4976 | 14455, 2915 |
| takeover, 8 runs of `b` | | 0.35 to 0.74 (`b`) | a → b | | last run 26203, 16684 |
| 11 old holder | 08:33:04 / 08:34:49 | 0.62 / 0.25 | b | 23519, 704 | |
| 12 old holder | 08:34:54 / 08:36:44 | 0.87 / 0.21 | b | 22401, 733 | |
| 13 both (extra) | 08:37:25 / 08:39:21 | 0.59 / 0.30 | b | 24230, 752 | 26060, 14360 |
| 14 both (extra) | 08:40:06 / 08:41:49 | 1.05 / 0.52 | b | 35323, 1520 | 31687, 14630 |
| 15 both (extra) | 08:42:01 / 08:43:43 | 0.85 / 0.38 | b | 19643, 529 | 23485, 14787 |
| 16 origin away | 08:44 / 08:46 | 0.78 / 0.33 | unread | 21074, 601 | 18797, 1247 |
| 17 origin back | 08:47:41 / 08:49:33 | 0.48 / 0.61 | b | 18989, 716 | 43888, 15585 |
| 18 `a` (extra) | 08:49:52 / 08:51:36 | 1.31 / 0.35 | b | 32505, 762 | |
| 19 both (extra) | 08:52:12 / 08:53:53 | 0.90 / 0.37 | b | 22384, 732 | 30984, 14591 |
| 20 both (extra) | 08:54:11 / 08:55:58 | 0.68 / 0.40 | b | 19435, 501 | 28607, 13621 |

- **Seat holder's `allocator` step over the link:** 13.6 to 16.7 s for `b`, and over 15 s twice (16.7 s at the takeover, 15.6 s in run 17). 15 s is stage 1's limit, not a stage 2 condition. The real link between the servers was not measured.
- **Largest step of all 42 saved keeper files:** `wake` 40.3 s. None over 60 s.
- **Boards:** differences showed only where a machine had not run since the other wrote (runs 00, 01, 03, 04, 17). An assignment reaches the other board at that machine's next keeper run.
- **Extra race runs (13 to 15, 18 to 20):** added because runs 07 to 09 were not a real race (`a` did not know `b`, so nothing was listed for `b`). They showed one holder and one entry per phase, but neither machine started anything, so they are not a race for the same work either.

## The seat's move, by entry

`p-e3arjew7jh` was listed for `a` (epoch 1, never started). After the takeover `b` listed the same phase for itself under epoch 2. Both records remain in the ledgers; both boards show the one epoch-2 entry. This matches "an older seat epoch is ignored".

## Findings

1. **With origin away the board does not say why.** It answers with `seat - epoch 2` (no holder) and lists only its own machine. No word about origin, in JSON or in text (`c/16-away/board.txt`). The reason does exist elsewhere: `.fgos/runtime/allocator/list-status` says `held-origin-unreachable`, and a `seat:allocator` event says `claim-git-unavailable … remote-advertisement-failed`.
2. **A new machine is invisible until it writes a signed record that others verify.** `a` listed only itself and machines it had pinned; `b` published presence from the start and was not listed, and had no room offered to it, until it took the seat. Read in the code: `known_machines` is self plus pins (`packages/identity/rust/src/presence.rs:337`), and a pin is made when a signature is verified (`signing.rs:528`); a presence record is not read for an unpinned machine. Whether fg-server and fg-server2 have pinned each other was not checked.
3. **A listed entry is not started while the machine's event queue is empty.** `b`'s `wake` step was 0 ms in every run up to the origin outage, including runs 13 to 15 with an entry listed for `b`. Its first start attempt came after the outage had left an event in its queue. Read in the code: the keeper wakes on an unhandled event or a waiting head (`packages/supervision/rust/src/keep.rs`, before `laps.done("wake")`). Whether another door starts it on a real machine was not established.
4. **One claim is held for a lead that never started.** `a`'s first run added `plan/261229-1246-waiting-head-hears-a-continued-run`, held by `head:lead-…` on `a`; the entry reads `running` and was still so an hour later. There is no head, the shim log shows `herdr --version` probes only, and no event names the plan. The count stayed 48, so claims did not pile up (the brief's "Known" item), but this one was not given back. Whether the code counts this as a failed start was not established.
5. **Side finding, not in the allocator: an ssh origin fails through fgOS on this kind of host.** fgOS runs remote git in a user namespace that maps only uid 1000, so `/etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf` (root-owned) reads as `nobody` and `ssh` refuses with `Bad owner or permissions`. Plain git works. Evidence: `vm/b/ssh-userns-evidence.txt`. The real origin is https.

## Differences from the brief

- **VM disks** are in `/data/tmp/allocator-rehearsal-4/`, linked from `$S/vm`: `/` had 24 GB free and was falling toward the 15 GB floor.
- **Booting** needed the owner to run `sudo -u vantt …/boot-both.sh` twice: the agent session predated `vantt` joining group `kvm`.
- **`b`'s ssh settings:** `core.sshCommand` in the clone made `fgctl init` refuse (`repository-config-untrusted`), so they went into `b`'s `~/.ssh/config`. For finding 5, `$S/bin/ssh` in `b` runs `ssh -F /home/vantt/.ssh/config`.
- **Takeover loop** started about 3.5 minutes after `b`'s previous run, not one minute. During it only `b`'s board was saved.
- **Clones** come from the GitHub origin at `aaaa183cad`, which is older than local main. The committed config names real executors; all were shimmed and neither guest held a credential.

## State left

Both machines are powered off. Kept: `/var/tmp/allocator-rehearsal-4`, `/data/tmp/allocator-rehearsal-4`, the worktree `forgent-worktrees/261226-1826-allocator-rehearsal-4`. Nothing was deleted from earlier scratch directories, committed, landed or activated on this machine. The real origin has no `refs/fgos/allocator/seat`. This report is uncommitted.

## Questions for the lead

1. Finding 1: fix the board before stage 3, or accept the event and `list-status` as "says why"?
2. Findings 2 and 3: intended? Both decide whether a second machine gets and starts work in stage 4.
3. Finding 4: should the claim of an admitted plan whose lead cannot start be given back?
