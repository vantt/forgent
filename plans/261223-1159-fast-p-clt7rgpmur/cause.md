# Cause of the two overruns (row p-clt7rgpmur)

Source of the suite times: the logs of six passes in three release runs of 2026-12-22 and 2026-12-23
(`c-2756091-1797942872510`, `c-4058410-1797996318629`, `c-1927898-1797998918565`), plus `c-2926065-1797910679495`.

## The fgos:dev help case

- Failing cases took 67.6 to 96.1 s in every pass read, reruns included; the spawn is killed at 60 s.
- No compile runs inside it: cargo is a stub. The stub is called twice (host and addon, then the domain pack) and copies
  the real host (346 MB) and addon (102 MB) each time. The launcher then publishes both and copies both into the run
  directory. That is four copies of 448 MB, about 1.8 GB.
- One copy of the host took 13.8 s on fg-server at 12:08 on 2026-12-23 (IO pressure `some avg60` 43 %), about 25 MB/s.
  At that rate 1.8 GB does not fit in 60 s.
- `test/rust-host/dev-host.test.mjs` already links the stub cargo's outputs (plan 261222-2218).

Measured with the real launcher and a host built from `ed59a4e1b3`, one variant after the other, 2026-12-23 12:14 to 12:16,
IO pressure `some avg10` 42 to 55 %. Every variant exited 0 and printed the committed manifest byte for byte.

| Stub cargo output | Spawn time | Written |
|---|---|---|
| copies (today) | 60.2 s | 1775 MB |
| links | 37.4 s | 888 MB |
| links, the host being a script that execs the real host | 3.4 s | 203 MB |

Links alone leave too little margin: the failing release cases took up to 96 s, and half of that is 48 s.

## The three-candidate case

`waitBriefTyped` is one 60 s wait. The brief it waits for belongs to the healthy candidate, so the wait covers every launch
before it: one launch in the ordinary cases, two in the two-candidate cases, three in the chain.

| Case | Whole-case time over the passes |
|---|---|
| one candidate | 7.5 to 46.7 s |
| two candidates | 34.6 to 73.4 s; one timeout in `c-2926065` |
| three candidates | 44.1 and 52.8 s when it passed; stopped at 60 s in the other passes |

The time grows with the number of launches and with the disk load. What inside one launch is slow was not measured: the
lead's cage allows no nested bwrap, so these cases skip there.
