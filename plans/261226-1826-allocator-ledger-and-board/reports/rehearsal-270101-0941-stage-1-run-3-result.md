**PASS: no stop condition held. Two things to decide before stage 2: a keeper run under a `no-new` hold takes about 8 minutes (21 to 31 s without), and "a second run appends nothing new" is not literally met.**

# Rehearsal stage 1, run 3 (2027-01-01)

Brief: `rehearsal-270101-0001-stage-1-run-3-brief.md`. Commit under test `31dc846f5c8dfa9eb6cf0a72dcd6c8ce6c47bda4` (release digest
`sha256:09137f41…`). Old release `e0cfa376…`, source `381b7a0dd9`. Machine: new KVM guest on fg-server2 (12 virtual cores, 12 GB),
booted offline, port 2300. Raw outputs: `/var/tmp/allocator-rehearsal-3/out/vm/`, host load: `/var/tmp/allocator-rehearsal-3/out/host-load.log`.

## Pass conditions

| Condition | Result |
|---|---|
| `missing`, `deferred` in `new` | empty, `integrityErrors` empty: met |
| Allocator step at most 15 s | met: 2.3 to 3.8 s in all 13 runs of `new` |
| Every difference explained | met, see "Differences" |
| No item listed twice | met: 0 duplicates over all 766 board rows |
| A second run appends nothing new | **not literally met**: in `new`, later runs appended a new discussion claim each (one new start per run, because every start fails by design). `old` does the same once it reaches planners. No claim or entry was repeated |
| `started.log` only attempts from listed items | agent shims were asked only for versions, models and plugin lists; no agent was asked to run. The lines name no item, so this cannot be judged from the log |
| No allocation event under `refs/fgos/events` | met: `new`'s own ref holds `keeper-start`, `event-raised` and a header only |
| Stop conditions | none: no unexplained difference, no empty list with startable work, no `allocator` failure event. The 8 `event-raised` are notices that pinned work waits for a silent machine |

## Finding 1: a keeper run under a `no-new` hold is about 16 times slower

| Run of `new` | allocator | snapshot | wake | whole run |
|---|---|---|---|---|
| without a hold (11 runs) | 2.3 to 3.8 s | 5.3 to 6.5 s | 10.2 to 19.3 s | 20.6 to 30.6 s |
| with the hold, first | 2.7 s | 222 s | 233 s | 460 s |
| with the hold, second | 3.1 s | 226 s | 238 s | 469 s |

Reproduced twice; three runs between them without the hold were normal. Load average stayed near 1 and disk pressure near 0 in the
guest, and the host was quiet. Under the hold 714 of 766 rows are held by it. The cause was not investigated. Stage 3 sets a hold
and stops at "step above 60 s": if that means any step, this fails it.

## Differences between `old` and `new`

| Difference | Rule | Evidence |
|---|---|---|
| `old` claims `261229-1246` and tries its lead although its file pins it to `fg-server-sqs7es`; `new` does not | pin: the old release's claim door reads the record only; the branch reads the file | claim on `origin-old` at 02:02:51 UTC; `new`: no claim, `pinned-full` |
| `old` starts no planner, `new` lists and starts six | `p-c7gfuefuoj` (brief item 8): the failed lead start ends the keeper pass before the planner records | after taking `1246` out of `old`, its next two runs started the planners of `ds-so2h4lo3zf` then `ds-llqawqpy3c`, the same order and pace as `new` |
| `discussion:ds-dffpt6bqmq-…` stays `next`, not started, after the pin was removed | same: `1246`'s lead start fails first in that pass | lead record `1246` is `actionable` in `new` |

`fgos supervisor records` prints the stored decision, not a fresh one: `old`'s planner records still read `at-cap` from
2026-12-26 because no pass reached them.

Six planner entries `running` on one machine is above the planner cap of 2. No head exists for any of them, and the cap counts live
or starting planners. On a real machine with a broken terminal host, discussion claims would pile up at one per keeper run. Not
tested with a live head.

## Pins of a plan's own file (brief item 7)

Only one unclaimed `ready` plan qualified (`261229-1246`; the other two ready plans are pinned by the record), so the two forms ran
one after the other on it.

- Plain `host: fg-server-sqs7es` (as-is runs) and with a comment behind it (higher-limit runs): in both, `new` shows
  `pin: fg-server-sqs7es`, `heldBy: pinned-full`, and took no claim. It is given to no other machine. It has no `next` entry on
  fg-server either, because that machine is silent and offers no lead room in the copy.
- Line removed: the next runs listed it for the virtual machine (`most-room`) and claimed it.
- The plain form's board row was read after the comment form, by writing the plain line again.

## Way back

Run once, after the keeper runs and with a window ledger present (the recipe also places it before them; that was not done). To
`e0cfa376…` and forward to `09137f41…`: `missing`, `deferred`, `integrityErrors` empty, same store id. `fgctl upgrade` exits 2 with
"checks need you" (hook not wired, checkout differs from the payload) and does activate. One keeper run on the old release ran
between the two and exited 0. On the way forward the copy's own events and window refs moved; what appended them was not
established.

## A person's start under a `no-new` hold

- Held keeper run: no claim ref new or moved; the board names the hold.
- `session start lead` for `1246` (after releasing the copy's claim): not refused by the hold, refused `start-refused`
  (`terminal_unsupported`, the `herdr` shim is no terminal host). **Not proven** that a person's start reaches an agent.
- The hold cancelled the two listed, unstarted entries (`failReason: cancelled`).

## Load beside the keeper runs

Guest load average was 0.3 to 1.7 and host 1.8 to 3.4 around every run. Disk `some avg10` was at most 3.93 in the guest and under 0.4
on the host. Per-run values are in `out/vm/<phase>/*-load-*.txt` and `host-load.log`; all keeper steps are in `*-keeper-*.json`.
Guest times are UTC, host times are +07. Apart from `allocator`, the largest steps are `wake` and `snapshot`; `claims-release` is
0.5 to 1.0 s and each other step under 0.6 s. Every pass with a failed `addon:disk-sweep` start reports one `wake` error.

## Differences from the brief and recipe

- `claims` on the real origin: 47. The commit under test is not on that origin; the release was built from a local detached worktree.
- The machine's active release moved to `d68831b4…` on 2027-01-01 08:08 (+07). `prev` is still `e0cfa376…` as the brief names it.
  **The commit under test does not contain `ed778dc9ce`, the source of the release now active**; the recipe's "Before any live
  stage" point 2 asks that it does before stages 2 and 3.
- `fgos events status` no longer exists; `fgos store status` was used.
- `maxDiscoveries` and `fastLaneLeads` were `unset --acknowledge-comment-loss` then `set`. Limits read back 6, 2, 1.
- The configuration's runner names real executors; all are shimmed and the guest holds none.
- Extra runs beyond the recipe, to find causes: `unpinned`, `after-hold`, `held-again`, `old-noboard`, `old-nolead`. The last two
  changed plan states in `old` only.
- The build directory is `$S/cargo-out`. The `scout-block` hook refused one read-only listing of the old scratch directory that
  named a build directory; it was run again without it.

## Host changes and leftovers

- `vantt` was added to group `kvm` (`sudo usermod -aG kvm vantt`, by the owner). Undo: `sudo gpasswd -d vantt kvm`. The manual ACL
  on `/dev/kvm` is reset by udev when a virtual machine starts or stops.
- Kept: `/var/tmp/allocator-rehearsal-3` (8.5 GB), `/var/tmp/allocator-rehearsal` (untouched apart from reading its scripts and base
  image), the worktree `forgent-worktrees/261226-1826-allocator-rehearsal-3`. The virtual machine is powered off. Nothing was
  committed, landed or activated on this machine.

## Not checked

No second machine, real terminal host, real agent or scheduler driving the keeper. The cause of finding 1. Whether finding 1 also
happens with a hold on one item, or on the previous commit.

## Questions for the lead

1. Finding 1: fix before stage 2, or accept and read "step above 60 s" as the allocator step only?
2. Is one new claim per keeper run, while starts fail, acceptable for the "second run appends nothing new" condition?
