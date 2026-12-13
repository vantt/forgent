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
