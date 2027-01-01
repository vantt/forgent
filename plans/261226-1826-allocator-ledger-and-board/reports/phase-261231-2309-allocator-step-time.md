# The allocator step's time, measured by part (2026-12-31)

Release build of `a4cc901b24` with a clock around each part, run alone (no keeper) on copies of the rehearsal's host clone and
origin, in the lead's sandbox; load average 6 to 8. The bus link and the other projects were switched off in that build. The copy's
allocation ledger is nearly empty, so nothing here says how reading it grows.

| Part | Time, one of three runs (ms) | Note |
|---|---|---|
| whole step | 4915 (others 3881, 4824) | |
| claims origin holds | 2076 (others 1278, 1686) | one `ssh-keygen` process per claim the record does not hold, about 15 ms each, and one `fsync` each; 97 of them |
| the plans, read twice | 444 + 348 | in `plans_and_work` and again in `room_facts` |
| the queue's incidents, and the report | 239 + 165 | |
| work items | 252 | |
| each read of the allocation ledger | under 1 | the earlier suspect, `AllocationLedger::whole`, is refuted for a ledger this small |

- **What grows:** the claims. The rehearsal's origin held 146; origin holds 47 today (`git ls-remote`). By the copy's files 84 of the
  146 belong to plans that are done or withdrawn; no decision needs their signature checked.
- **Tried:** leaving out claims whose plan or discussion the record holds done or withdrawn, alternating with the unchanged build:
  4412, 3905, 3818 ms before; 3419, 3073, 2997 ms after.
- **The three runs over 15 s.** In two (`r2-higher` 3, `hold` extra 1) steps that do none of this were 3 to 6 times slower in the
  same run than in the quickest one: `moot` 2342 and 1326 ms against 338 to 353, `disk` 1541 and 972 against 272 to 303. The whole
  machine was slow. The third (`r2-as-is` 1, 16456 ms) is not explained: its `moot` was normal (338). It was the first keeper run
  after the upgrade.
- **Consequence:** the fix lowers what the machine's slowness multiplies. Whether 15 s then holds on the virtual machine is only
  shown by the next rehearsal, which records the load beside each run.

## Measured again on the fixed code (2c55bc43ca, 2026-12-31 22:43)

| Run | load | claims on origin (ms) | whole step (ms) |
|---|---|---|---|
| before, three runs | 8 to 9 | 1805, 1494, 2572 | not kept here |
| closed claims left out, three runs | 8 to 10 | 877, 737, **7346** | third run **13767**, of which about 2700 the process's own work |
| the same, four more runs | 23 to 31 | 624, 659, 792, 656 | 3231, 2921, 3141, 4736 |
| also no write for a key already pinned, same four rounds | 23 to 29 | 442, 251, 261, 318 | 2646, 2467, 2700, 4708 |

- **The slow run waited for the disk.** The claim check used 353 ms of processor in 7346 ms. `strace` shows why: 50 `ssh-keygen` checks and
  50 temporary files under `identity/pins/`, each flushed, for keys that are pinned already (`pins::record` installs first and reads
  after). It is the likely cause of the unexplained rehearsal run over 15 s; that run itself cannot be measured again.
- **Not shown:** the last variant under a disk as busy as in the slow run. The disk was quiet by then.
