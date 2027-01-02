# Verdict: rehearsal stage 3, run 1, 2027-01-01

**Stopped, rightly: two keeper steps went over 60 s on the real machine. Both causes are in the branch and are found. The machine is back on its release, and nothing was lost.**
Result: the stage 3 result report beside this one; raw files in `/var/tmp/allocator-rehearsal-5/out`. Commit `a4152cb4ed`. Times checked against `p2-keep-full.log`.

- **`park-lifted`, 72 to 88 s, every run but the first.** For each parked phase that waits on a backlog row the keeper asks whether the row is done through
  `DoorRecord::item_status`, which calls the `show` verb. On this branch `show` also says where the item is placed, and for an item that is listed or has an
  entry it builds the whole board for that (`allocator::words::placement`). Eight parked phases waited on a row that evening (seven on
  `p-ly3lpnt4xk`, one on `p-y4b2b4ghha`), so the board was built up to eight times, 9 to 11 s each. In the first run the allocator had listed
  nothing yet, so it took 1.2 s. The older release has no such words. The copies of stages 1 and 2 had no such waits, so they could not show it.
- **`claims-release`, 196 s, once.** The first run gave back 29 claims of closed work, one after the other at origin, about 7 s each. The next runs took 2 to
  3 s. fg-server holds such claims too and would meet the same on its first run.

The cause of `park-lifted` was found by reading the code; the count of calls fits the time, and no profile was taken. The allocator step took 10.6 to 17.0 s against the
real origin, under the limit of 60 s.

Still not shown: a real lead started by the allocator, the hold on a real machine, the time from `ready` to a live lead. Both fixes are phase 16, round 7. Then stage 3 runs
again with a new owner question: the answer to `q-5sobtwju4g` covers one run of `a4152cb4ed`.
