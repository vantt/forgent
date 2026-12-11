# M0 close (phase 6)

Date: 2026-12-11. Written by lead `head:lead-forgent-261207-1719-speed-2c4b3` on fg-server2.

All code of phases 1-5 and 7-14 reached main in one land, `afffec011d` (2026-12-08), not in three milestones. The
three rc milestones therefore collapse into the first release built after that land; this report and `m1-close.md`
record the same gate and the same release.

## Gate

- `fgos release check --worktree /home/vantt/projects/forgent-worktrees/261207-1719-speed-stability-umbrella-p06`,
  ticket `c-1902-1796976639702`: **green**, tip `714094ac55` (contains `afffec011d`; it differs from main
  `6d1d210dcd` by two plan documents only). Checks: node affected tests (exit 0), rust affected tests (exit 0),
  `authority check --all` (exit 0).
- Limit of that proof: the gate runs `test-affected --base main`, and the tip is main minus two docs, so it ran the
  affected set, not the whole suites. The umbrella code itself passed the land gates at `afffec011d`, and the earlier
  full runs are in `closing.md` ("Full gate, run later off the release path").
- An earlier attempt, ticket `c-2033-1796974101863`, failed `gate-lane-busy`: the single gate seat was held for
  1800 s by the supervisor's ticket `c-694343-1796973321688`.

## CI (criterion 3)

Run `48735082244` on main (`ac528a8df1`, 2026-12-11 07:17Z): `shell-lint` success, `cargo (workspace)` success,
`cargo test --locked (herdr-dashboard)` success. Criterion 3 is met.

The same run is red elsewhere, outside criterion 3 and outside this plan's footprint: test shards 3-5,
`test (ubuntu-latest)`, the two cross-os jobs and the Windows addon assets job. Failing tests seen: "a staging whose
writer is a zombie is reported" and "P7: Local runtime tail failure leaves workspace in diagnosable state". Every
CI run on main since the umbrella land (from 2026-12-08 12:25Z onward, about 40 runs by other plans) is red.

## Release

- Active release on fg-server2: `sha256:d281481f82dec43e7e386553a94d7edf835461d11967895d91f408767c089d5f`,
  activated 2026-12-11 08:09Z by `fgctl` 0.2.0, status `ready` (`.fgos/installation/activation.json`).
- It carries the umbrella code: its `bin/fgos` contains the `untested-cli-version` refusal and the `2.1.337` pin of
  phase 4. The manifest records no source commit, so this is a content check, not a commit check.
- The same digest on fg-server is **not confirmed** (lead:SUPERVISOR, 2026-12-11 16:31). Phase 6 closes without it: with
  one release standing for rc1-rc3, the fg-server check is one check, carried into phase 15 and `closing.md`
  (criterion 13).

## Doctor (criterion 1)

- Installed release, no cap: `fgos doctor --json` exits 0, peak RSS 1.26 GB, wall 37.8 s.
- Capped, run by lead:SUPERVISOR on the installed release (the lead's sandbox has no user bus):
  `systemd-run --user --scope -p MemoryMax=4G fgos doctor --json` exits **0** in 29.6 s, peak RSS 1.27 GB.
  Criterion 1 is met.
- `fgctl upgrade` completed: the activation above is `ready`.

## Largest non-unit cause (phase 5)

`plan-time-split.md`: 69 % of the time is unexplained from records on this machine. Its order advice for wave 3 is
moot, since every wave already landed.
