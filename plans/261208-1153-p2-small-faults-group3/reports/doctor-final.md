# Doctor time after the plan: not re-measured, expected gain only

`fgos doctor --json` was **not** re-timed on the integrated tree. The only like-for-like figures are on the activated
release, and the activated release does not contain this plan's code until it is released. A dev build at the load
this host had during the run (load average 20 to 110, root disk 84 % to 99 %) would not be comparable with the
baseline in `doctor-baseline.md` (three runs on the activated release: 106 s cold, 60 s and 57 s warm). The owner
decides the 12 s target from a measurement taken after release on a quiet host.

## What changed, from the phase reports

| Cause (baseline, warm) | Change | Expected effect | Measured |
|---|---|---|---|
| `Wal::scan`, 8 runs of about 1.6 s each, about 13 s | the doctor's journal row counts ledger entries from directory metadata and opens none (`journal_counts`); two call sites keep the verifying scan on purpose (hook provenance, activation admission) | scans drop from 8 to about 5 and each counted scan opens no entry | no |
| `identity-shared-directory`, 10.8 to 18.7 s, 1 925 `ssh-keygen` runs | one `ssh-keygen -l` per distinct key per process | about 961 fewer spawns, about 2.5 s idle | no (a dev build row took 25.2 s at load 20, not comparable) |

## Verdict on the 12 s target

Not reached by this plan. By the baseline the two remaining causes outside this plan's footprint are
`event-store-machine-id` (8.5 to 10.7 s, the event-store status snapshot) and `delivered-not-on-trunk` (7.8 to 12.8 s,
about 2 600 `git` runs through `bwrap`), plus the 962 `ssh-keygen -Y verify` runs that are real signature checks. The
estimate after this plan is roughly 30 s, to be confirmed. Row p-eiwz6yypdg stays open.
