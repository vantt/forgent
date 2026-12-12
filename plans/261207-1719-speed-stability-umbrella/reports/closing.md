# Umbrella closing report (work done off the release path)

Date: 2026-12-07. Branch `speed-stability-umbrella`, built on `origin/main` 11398db701. Written by the session that did the
work; the land and the release are done by fg-server2. **Nothing here claims a land, an rc, a release check or a green
CI run: none of them ran in this session.**

## What was done, per phase

| phase | result | owning proof |
|---|---|---|
| 1 doctor identity row | row reads the state root like its siblings | `identity.rs` unit test (mutation-checked) |
| 1/14 doctor memory | culprit named and fixed: `order_retained` built a quadratic concurrent-pair list for a status read | `reader_review_regressions.rs` test; doctor exits 0 at 0.70 GB peak under `MemoryMax=4G` (hand-staged host, `reports/m0-doctor-memory.md`) |
| 2 git floor | an I/O error never stores a verdict | `driver.rs` floor tests incl. the ENOSPC wrapper cases |
| 3 CI | lock, shellcheck and clippy findings fixed locally; four files outside the footprint touched, see `m0-ci.md` | local only |
| 4 claude 2.1.337 | pin, recorded frame, named refusal `untested-cli-version`, vector run by the real adapter | `typed_wake.rs`, `vectors.json` |
| 5 time split | report written; 69 % unexplained (tickets live on fg-server2) | `plan-time-split.md` |
| 7 close-land and widen | a lead keeps its doors after its own plan is `done`; the widen half did not reproduce | `head-plan.test.mjs`, `portfolio_check.rs`, `m1-widen-repro.md` |
| 8 git recover waits | CLI loop waits up to `BUSY_CEILING_MS`; head calls wait 0 | `git_incidents.rs` unit tests, `tests/land.rs` driver proof |
| 9 release-check regenerate, config guard | regenerate runs before checks; committed config render is checked | `head_request.rs`, `test/config/committed-config-render.test.mjs` |
| 10 git journal | finished transfer chains drain; interrupted and unknown ones stay; a compacted id replays from the ledger | `tests/incidents.rs`, `tests/refs_remote.rs` |
| 12 tickets | a final write lost to a full disk is stored by the next result read | `tests/head_request.rs` |
| 13 dead-socket wakes | wake closes or replaces a head only when the host confirms the socket dead and the pane is not busy | `tests/wake.rs`, `HostStop::socket_confirmed_dead` |

Independent reviews were run on the diff; their findings (a stale-binary false failure, replay of a compacted transfer,
smaller nits) were fixed in later commits.

## Not done, and why

- **Phases 6, 11, 15 (rc builds, release checks, closing land, backlog row closes):** skipped by owner order; fg-server2
  builds the rc, runs the release check and lands. Criteria 3, 13, 14, 15 are therefore open.
- **Full gate, run later off the release path (2026-12-07/08, sequential, one branch at a time):** umbrella cargo
  failed 2 tests and npm 37; after clearing a full tmpfs `/tmp` (about 35 000 stale fixtures, user quota `-122`/EIO) and
  re-running the failing files, the only failure caused by this branch was the config test door
  (`committed-config-render.test.mjs`, fixed in `b23addd4e1`, `architecture` 87/87). The two remaining cargo failures were
  baselined on a clean checkout of the branch base `11398db701`: `dispatch_explain_…` (`pool-unusable`) fails there too;
  `release_run_answers_…` (`memory.max` not numeric) fails at the base and passes on current `origin/main`, where
  `bb77928f94` fixed its fixture, so the merge resolves it. `closing-block.test.mjs` failed in the full run and passes 8/8 when run alone. No release check or CI run happened. fg-server2 must still run `cargo test --workspace`, `npm test` and
  `fgos release check --worktree <path>` with a fresh `CARGO_TARGET_DIR` and a clean `/tmp`.
- **Doctor time (criterion 12, debt-ok):** 140 s on a dev build against a 12 s target. Named debt: `Wal::scan` over
  about 159 000 compacted ledger files (git group, 63 to 83 s), identity group 22 s. Measured in `m2-doctor-time.md`.
- **Doctor memory proof** used a hand-staged host binary, not `npm run fgos:dev`; its `ok:false` rows come from that
  harness. Re-run on fg-server2 with the installed release.
- **Time split (criterion 5):** needs the land and release tickets from fg-server2.
- **Backlog rows** were not closed here (closing land is fg-server2's).

## For the land

- `packages/git/contracts/mutation-census.v1.json` is regenerated per branch (`node scripts/git-one-door-scan.mjs
  --write-census`); it will conflict between branches. Regenerate after merging.
- `.fgos/config.yaml` changed one `@fgos:doc` line (phase 9).
- Files outside the plan footprint were touched: `holder-lock/route.rs`, `mailbox/delivery.rs`,
  `agent-context-engine/rule.rs` (phase 3), `event-store/{order,read,diagnostics}.rs` (doctor memory),
  `git/remote.rs`, `command-registry.mjs`, `command-manifest.json` (hand-edited help line: regenerate to confirm).
  A widen may be needed.
- Same-file overlap with the other two branches: `packages/git/rust/src/land.rs` (phase 8 here, `gate_candidate` in
  1357), `apps/fgos/src/wiring/supervision.rs` and `src/session-host/head-request.mjs` (phase 7 here, 1726 phase 6).
- Stale binary trap: the environment sets `CARGO_TARGET_DIR` to one shared directory; builds there once linked old
  code. Use a fresh target (or `cargo clean -p <crate>`) for the gate.

## M2 close (phase 15), fg-server2, 2026-12-12

Written by lead `head:lead-forgent-261207-1719-speed-2c4b3`.

- Gate (criterion 15): lead:SUPERVISOR's release run `c-2708249-1796999838015` on main `a3c6726463`
  (2026-12-11 14:37Z to 15:26Z) ran the full release checks (`npm test`, `cargo test --workspace`) and answered
  `released`. Main at that tip holds every phase of this plan (code landed in `afffec011d`).
- rc3 on fg-server2 (criterion 13): active release
  `sha256:ea63f9d947ab20a8b4396334732e287a61e9429b218fb968ffbeee51822d943e` (activation status `ready`; the previous
  release, `sha256:d281481f82dec43e7e386553a94d7edf835461d11967895d91f408767c089d5f`, stood for rc1 and rc2).
- rc3 on fg-server (criterion 13): met by supersession. The owner confirmed on 2026-12-12 09:35 (relayed by
  lead:SUPERVISOR) that fg-server has long run a release newer than rc3, rc.22 with digest
  `sha256:4724a34c4c973f7b3822208e02ceaeb6df058cf53fdae61532219dc93644a5bb`, and that criterion 13 counts as met
  because the newer release replaces rc3. The two machines therefore run different digests: fg-server2
  `sha256:ea63f9d947ab20a8b4396334732e287a61e9429b218fb968ffbeee51822d943e`, fg-server `sha256:4724a34c…`. No restaging
  to fg-server was asked for. Owner question `q-vqk6vzcq5n` is no longer needed.
- Criterion 10 is met at 13.8 s, with the remainder as named debt (owner answer `q-mnivqg6lfd` A). The backlog row was
  asked of the secretary.
- Criterion 12 (debt-ok): the named debt written above stands (doctor 140 s against 12 s, `Wal::scan`).
- p-du3gbevrs5's 24 h false-wake count (debt-ok): not counted. Named debt, row asked of the secretary.
- Criterion 12's doctor time (debt-ok): named debt, row asked of the secretary.
- Plan closed in the land that sets the 17 rows `done` (criterion 14), which is also the live proof of criterion 6.
