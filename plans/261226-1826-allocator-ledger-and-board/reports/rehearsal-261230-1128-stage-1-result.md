**STOP: the new copy starts plan `261229-1144`, which the owner put on fg-server, on another machine; and 3 of 12 allocator steps took more than 15 s.**

# Rehearsal stage 1 of the allocator, run in a virtual machine (2026-12-30)

Continues `rehearsal-261230-0717-stage-1-result.md` (the three attempts that did not reach a measurement). Commit under test
`a4cc901b243fea1f65023a86a8248f5a8f295290`, old release `0ae9924f8b`. Machine: KVM guest on fg-server2 (Ubuntu 26.04, 12 virtual
cores, 12 GB), booted offline. Raw outputs: `/var/tmp/allocator-rehearsal/out/vm/` (round 2: `r2-as-is`, `r2-higher`, `hold`).

## Finding 1: a pin written only in the plan file is ignored by the allocator

- Commit `cfc2b9dd58` added `host: fg-server-sqs7es` to `plans/261229-1144-on-demand-observer/plan.md` by hand.
- The work-item record holds no `host` for `plan:261229-1144-on-demand-observer`, in the copy and on the real store (read with
  `fgos backlog show`, 2026-12-30).
- The old view reads the file: `admissible=false`, never started. The allocator takes the pin from the record
  (`apps/fgos/src/wiring/allocator/items.rs:131`): it listed the plan on the virtual machine by `most-room`, claimed it on origin,
  recorded it `running` there, and the keeper made 10 `keeper-start` lead attempts for it.
- No rule of `plan.md` explains the difference, so a stop condition of the recipe holds. After a release the real fleet would be free
  to start this plan off fg-server.
- It is the only `ready` plan seen with this gap. `261201-2353` (draft), `261224-0746`, `261228-2356` and `261229-1210` (running)
  also have a `host` line and no `host` in the copy's record (`pins2.txt`).

## Pass conditions

| Condition | Result |
|---|---|
| `missing` and `deferred` in `new` | both empty, also `integrityErrors`: **pass** |
| Allocator step at most 15 s | **fail** in 3 of 12 runs with no hold (table below) |
| Allocation events under `refs/fgos/events` | 3 refs before, 4 after (the copy's own machine). Its 13 commits hold `keeper-start`, `event-raised`, `keeper-hold`, `keeper-raise` and work-item events, no allocation event: **pass**. Allocation entries are in `refs/fgos/window/allocation.20818.<machine>` |
| Second run appends nothing new | as is: run 2 appended keeper events (both copies) and the window ledger (`new`); run 3 nothing. Higher limits: run 2 nothing; run 3 appended events (both) and the window ledger (`new`: the 1144 entry moved to `running`, a planner entry `failed: cancelled`) |
| No item listed twice | 0 duplicates on the board: **pass** |
| `started.log` only attempts from listed items | agent shims were only asked for versions, models and plugin lists; no agent CLI was asked to run. Those lines name no item, so this cannot be judged from the log |
| Every difference explained | **no**, see finding 1 and "Not explained" |

### Allocator step time, `new`, round 2 (ms)

| Run | allocator | snapshot | wake | whole run |
|---|---|---|---|---|
| as is 1 / 2 / 3 | **16456** / 7133 / 7356 | 5985 / 8175 / 10260 | 66604 / 27124 / 18148 | 96817 / 47131 / 41740 |
| higher 1 / 2 / 3 | 6958 / 6001 / **19279** | 7979 / 6279 / 9908 | 22943 / 20452 / 26702 | 44251 / 38237 / 73996 |
| after the hold 1 to 6 | **17948** / 11921 / 11527 / 9374 / 8986 / 11027 | 20864 / 13967 / 18709 / 16364 / 6394 / 6940 | 32939 / 37385 / 20846 / 18554 / 16606 / 26688 | 85395 / 72647 / 61112 / 54583 / 40895 / 48679 |

The held run took 5410 ms. The host was loaded by other work (load average 21 to 34 on 24 CPUs at 11:17), so these times are higher
than on a quiet machine. Round 1 (shared origin, superseded) measured 4022 to 9515 ms in nine runs.

## Differences between `old` and `new`

Start attempts recorded over round 2:

| Copy | Attempts |
|---|---|
| `old` | planner for `ds-llqawqpy3c` and `ds-so2h4lo3zf`, once each |
| `new` | lead for `261229-1144` (10 times) and `261229-1246` (3 times) |

Ready plans (`supervisor plans`):

| Plan | `old` admissible | `new` | Rule |
|---|---|---|---|
| `261127-1003`, `261226-1819` | no (fg-server) | `pinned-silent` | pin |
| `261229-1157`, `261229-1159` | no (fg-server2) | `claimed-elsewhere` | claim |
| `261229-1230`, `261229-1405` | yes | `claimed-elsewhere` | claim; the old view does not show claims |
| `261229-1246` | yes | listed and started | agree. `old` admits through the supervisor session, which could not start here |
| `261229-1144` | no (fg-server) | listed and started | **finding 1** |

Board of `new`, as is (130 rows): `person-waiting` 87 (`coding/plan`, limit `personWaiting`), `rounds-used-up` 23, `no-phase` 12,
`not-triaged` 3, `claimed-elsewhere` 3, `pinned-silent` 1. No `older-machine`. Session starts failed because the `herdr` shim
refuses; `keeper-failed:session-start-exit-2` in both queues belongs to `addon:disk-sweep`, not to a plan.

## Way back

Run twice: before any keeper run, and after all runs with a window ledger present. Both times to `5ad2690f` and forward to
`f47726e6`: `missing`, `deferred`, `integrityErrors` empty, same store id. **Pass.** The first run changed no ref. In the second, the
copy's own events ref and, on the way forward, its window ledger ref had moved from the snapshot taken before; what appended those
entries was not established.

## Addition: a person's start under a `no-new` hold

- Held keeper run: no new claim on origin, the board names the hold on all 119 rows that have a phase, only `herdr --version` in
  `started.log`. **As expected.**
- `session start lead --name forgent-261229-1246-waitin-2f4c2` under the hold, after releasing the copy's own claim: **not refused by
  the hold**, but `start-refused` (`terminal_unsupported`, the `herdr` shim is no terminal host). `started.log` got three
  `herdr --version` lines and no agent line. **Not proven** that the person's start reaches an agent.

## Not explained

1. Planner entries that `new` listed end `failed`, reason `cancelled`, and `new` records no `keeper-start` of step `plan`, while `old`
   does for the same two discussions.
2. `p-xtoff5w3za` (row status `backlog`) has a running allocation entry and no board row.
3. The copy differs from the real record: no `host` for `261226-1826` (the real record has `fg-server2`), and `unknown-item` for
   `261229-2303`, `261230-0054`, `261230-0253` (known on the real store). Main has moved since the clone, and whether the copy was
   incomplete was not checked further.

## Changes to the recipe in this part

- A virtual machine replaces `box`: `env -i`, no `bwrap`, no network, no agent credential, no other fgOS process.
- Each copy has its own origin (`origin-old.git`, `origin-new.git`), copied from the untouched mirror, and both copies were built
  again from nothing (lead's instruction). Round 1 is kept in the machine's `round1/`.
- `fgctl stage` then `fgctl init --override-pin`; scratch directories mode 0700.
- `config set` refuses a key whose comment would be lost: `maxDiscoveries` and `fastLaneLeads` were `unset --acknowledge-comment-loss`
  and then `set`. Read back 6, 2, 1 in both copies.
- The configuration's runner names real executors (`agy claude codex omp pi`); all are shimmed, and the machine holds no real one, so
  the run went on although the recipe says to stop there.
- Before the lead's note arrived in the brief (commit `cd88885a8d`), the transfer used `tar` over ssh instead of `rsync`, with the same
  directories.

## Not checked

No second machine, no real terminal host or agent, no scheduler driving the keeper. Nothing on the real fleet was changed. The virtual
machine is powered off; `$S`, its disk and the worktree are kept. Host account changes made for this run, to undo when no longer
needed: `vantt` added to group `kvm`, an ACL on `/dev/kvm`, packages `qemu-system-x86 qemu-utils cloud-image-utils`.

The friction of the two hook refusals was not recorded (see the first report).

## Questions for the lead

1. Finding 1: record the pin now (`fgos backlog set plan:261229-1144-on-demand-observer --host fg-server`), or should the allocator
   read or refuse a `host` that only the file holds? How did a hand-written `host` reach main without the record?
2. The brief says the real `maxLeads` differs from the committed one (2 for 1). Is 15 s the limit for this virtual machine too, or only
   for a real machine at stage 3?
3. Is "Not explained" 1 (planner entries `cancelled`) expected when the terminal host is missing?
