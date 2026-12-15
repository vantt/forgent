# Query bench (criterion 6)

Measured 2026-12-14 04:11 on the portfolio at measurement time: 10 warm runs each of `fgos backlog query <q> --json` end to end (process start included).

| query | median ms | max ms | timings ms |
|---|---|---|---|
| `ready` | 163 | 180 | 168, 180, 177, 156, 165, 156, 161, 153, 165, 158 |
| `order` | 158 | 163 | 156, 149, 163, 160, 158, 162, 158, 160, 158, 157 |
| `what-if p-09351985` | 162 | 180 | 156, 162, 161, 154, 163, 178, 164, 180, 147, 165 |
| `stale-blocked` | 158 | 172 | 168, 158, 162, 152, 157, 149, 172, 160, 154, 158 |

Verdict: FAIL (a median is over 100 ms)

## After landing stop-self-congestion phase 4 (release 64bd8556b2)

The trace of one query showed about 1,870 path resolutions over the release payload per run; phase 4 removed them.

| query | median ms | max ms | timings ms |
|---|---|---|---|
| `ready` | 122 | 134 | 118, 122, 129, 130, 122, 122, 120, 134, 119, 127 |
| `order` | 120 | 129 | 125, 118, 123, 122, 118, 121, 117, 116, 129, 117 |
| `what-if p-09351985` | 125 | 178 | 128, 130, 128, 178, 119, 118, 120, 124, 126, 124 |
| `stale-blocked` | 125 | 135 | 124, 130, 129, 118, 120, 135, 131, 127, 121, 123 |

Verdict: still FAIL (medians 118 to 143 ms against 100 ms). A run now starts 9 git processes, each inside its own bwrap, plus one bwrap probe: four config reads, a rev-parse, a for-each-ref, two cat-file and an ls-tree. The next cut is fewer contained git spawns on the read path.

## On activated release 293fa5dac01b (Git config memo), the closing measure

The supervisor's bench of 2026-12-14 08:48 on the activated release 293fa5dac01b, reused as the closing measure by the owner's decision of 2026-12-14 09:58: 10 warm runs each of `fgos backlog query <q> --json`, machine load average 6 to 7. Full note: `reports/supervisor-261214-0850-git-config-memo-bench.md`.

| query | median ms | max ms | timings ms |
|---|---|---|---|
| `ready` | 106 | 401 | 99, 99, 100, 103, 106, 111, 114, 115, 116, 401 |
| `order` | 112 | 159 | 103, 104, 105, 107, 112, 116, 125, 126, 152, 159 |
| `what-if p-09351985` | 114 | 135 | 105, 111, 112, 114, 114, 117, 118, 120, 133, 135 |
| `stale-blocked` | 114 | 193 | 108, 110, 111, 113, 114, 116, 119, 122, 124, 193 |

A query now starts 4 contained Git children (`for-each-ref`, two `cat-file`, `ls-tree`) instead of 9. What is left: a bwrap probe per process (about 9 ms), the bwrap wrapper around each of the 4 children, and the in-process read and fold of the store's events (an 11 MB `events.jsonl` plus 4 MB shards, about 10k `mprotect` calls).

Verdict: debt, owner decision. Criterion 6 (median at most 100 ms) is not met (106 to 114 ms) and is recorded as named debt by the owner's chat decision of 2026-12-14 09:58; the criterion's 100 ms text is unchanged. The speed work goes to a follow-up that the owner may take to a council discussion (closing report `reports/lead-261214-0958-closing-report.md`).

## After phase 18 landed (activated release a509fc7c0a)

Measured 2026-12-14 20:27 by the lead: 10 warm runs each of `fgos backlog query <q> --json`, after the 1-minute load average fell below 4 (3.5 during the run; the 15-minute average was still 8.6). Unlike the earlier runs, this one ran inside the lead's confined shell, where `fgos version` alone takes about 9 ms instead of about 4 ms, so part of the gap to the previous table is the measurement seat, not the read path.

| query | median ms | max ms | timings ms |
|---|---|---|---|
| `ready` | 153 | 200 | 158, 125, 148, 200, 189, 177, 133, 170, 124, 143 |
| `order` | 147 | 168 | 160, 148, 145, 137, 147, 146, 148, 145, 136, 168 |
| `what-if p-09351985` | 151 | 199 | 199, 168, 110, 157, 148, 154, 137, 137, 147, 180 |
| `stale-blocked` | 152 | 182 | 172, 182, 145, 131, 158, 159, 133, 137, 143, 168 |

Phase 18 removed a second fold of the stream from `backlog show`; the `query` path it measures here is unchanged by it. Verdict: criterion 6 (median at most 100 ms) is still not met and stays named debt by the owner's decision of 2026-12-14 09:58 (row p-razedv4um5); its 100 ms text is unchanged.
