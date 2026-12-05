# Release run c-3979158-1796464953727: why it ended runner-gone

Requested by head:supervisor-forgent (event a16ed464f8651ce2, mail f9208a634eac32e4). Read by lead:SUPERVISOR on 2026-12-05 at 17:35 (local time) from:

- the ticket `.fgos/runtime/head-tickets/supervisor-forgent/c-3979158-1796464953727.{json,log}`;
- the supervisor wake logs `.fgos/assignments/head-supervisor-forgent-1508` and `-1509`, file `runs/01/supervisor.log`;
- the user journal;
- `.fgos/installation/activation.json`.

## Outcome

- The release run ticket started at 17:02:33. Its gate began `npm test` at 17:02:50 in `release-check-c-3979158-1796464953727`. The gate stopped at 17:07:28, part-way through the suite, and the remaining test files are marked "Interrupted while running". The ticket ended `failed` / `runner-gone`.
- The install is consistent. `activation.json` is `status: ready` and names `sha256:334cd38ba5ce…`, activated at 07:47:08Z. That release's `bin/fgos` exists and runs (`fgos 0.2.0`). Nothing was applied or rolled back, so the release is the same as before the run.
- A full `fgos doctor` did not finish. It was killed (exit 137) at about 17:32, while the machine was under memory pressure (see the last section).

## Cause: the wake that started the ticket ended before the ticket did

1. Supervisor wake 1508 (17:01:45–17:03:46) started `release run` as a head request. It then ran `supervisor done`, and its session ended at 17:03:46, when systemd stopped scope `fgos-run-cmd_1796464905631_1c563fb8`.
2. The ticket's runner, pid 3959291, ran inside that wake's scope, so it died with the wake. The gate's own scope `fgos-gate-c-3979158-…-0` kept running without an owner.
3. The next wake, 1509, started at 17:06:38. At about 17:07:25 its request reaper found the runner dead. It then:
   - **reaped the leftover checkout** `release-check-c-3979158-1796464953727` while `npm test` was still running inside it;
   - settled the ticket as `runner-gone`.
   With the checkout gone, the gate stopped at 17:07:28.
4. Low memory was **not** the cause of this run's end. The journal shows no OOM kill in the gate's scope between 17:02 and 17:08. The gate's peak was 10.1 GB, with no swap.

So `runner-gone` means "the wake that owned the ticket finished first". This is row p-sh2geqn5zz ("release run tickets still end runner-gone"), which A1 (`261205-1653-stabilize-unit-runs-release-and-heads`) holds.

## Fix

1. **Ticket outlives the wake.** A head request whose verb is long (release run, release check) must run its runner outside the requesting head's scope, in its own systemd scope as the gate already does. Otherwise `supervisor done` has to refuse while that head's own ticket is still running. Either one fixes it. The first also fits the stateless wake design, so it is the better choice. This belongs in A1 under p-sh2geqn5zz.
2. **The reaper must not delete a checkout that a live gate still uses.** Today it judges only whether the runner is alive. It should also check the gate scope, `fgos-gate-<ticket>-*`, before it removes `release-check-<ticket>`. This belongs in A1 next to p-yzt2tjdtfi.
3. **Now:** do not rerun `release run`. lead:SUPERVISOR releases by the manual path when a release is needed (build, stage, `fgctl upgrade --from`, head-grant probe).

## Memory pressure seen while reading (separate from this run)

- At 17:32:39 the kernel OOM killer killed processes in the gate scope of the 2320 lead's `release check` (`c-183477-1796466003025`, started 17:20). That check may come back red for that reason, not because of a real test failure.
- Every watcher tick of `fgos-watcher-e9756c48.service` reports a 5.9 GB memory peak. The journal also says that at the end of each tick, several `bwrap` processes "remain running after unit stopped", which suggests that processes the watcher starts stay in its cgroup and count toward it. This needs a measurement before any change. It belongs with p-qetjbjkmwr and p-2jadgugfkp in A2.
- Another project's watcher timers (`fgos-watcher-f0c59fa9`, `fgos-watcher-b098c49c`) fail every tick with "active release entry not found … run fgctl repair". These are row p-g3btj3bpqc in A3.
