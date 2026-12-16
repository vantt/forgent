# Warm target pool: compile time against an empty target (2026-12-16)

Result: criterion 15 is not met. A warm target takes 72% of the cold time (medians 39 s and 54 s); the target was at most 60%.

Command, run from 09:35 to 09:42 on fg-server2 (24 cores, ext4):
`cargo test -p fgos-supervision -p fgos --no-run`, each run in a newly written checkout (`git archive | tar -x -m`, so every source
is newer than every output, as in a pool slot). The warm target was built once from main at e1da73d680 (56 s from empty), then
used for commit 876afb7360, the integration branch. Each cold run used its own empty target.

| Pair | Cold (s) | Warm (s) | Warm / cold | 1-minute load before cold, before warm |
|---|---|---|---|---|
| 1 | 67 | 35 | 52% | 14.7, 20.4 |
| 2 | 54 | 42 | 78% | 15.5, 15.8 |
| 3 | 53 | 39 | 74% | 17.7, 13.7 |

- The load was 2.7 before the first build. The later figures include this measure's own previous build. A confined session
  cannot list other sessions' processes, so overlap with other work is not ruled out.
- Why it saves no more: a cold build compiles 249 crates and a warm one 40. Those 40 are every workspace crate, rebuilt because a
  fresh checkout makes all their sources newer; they include the large `fgos` crate and its link.
- The cold time here is 53 to 67 s. Audit 2 reported 1 min 43 s to 4 min 29 s per attempt for the `fgos` crate, under load, so the
  saving per attempt under load may be larger. This measure does not show it.
