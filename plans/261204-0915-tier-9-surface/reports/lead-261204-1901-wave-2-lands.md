# Tier 9: the four parked phases landed (2026-12-04)

## Status

Phases 1, 3, 14 and 15 are on main, so eleven of fifteen phases are done. Phase 10 still holds on tier-8 phase 10, which
is `ready`, not landed. Phases 11, 12 and 13 follow phase 10, and phase 12 also waits on tier-8 phase 9.

| Phase | Land | Note |
|---|---|---|
| 1 agent hooks | e270e712b5 (`p01b`), follow-up e58a33ec67 (`p01c`) | the follow-up moves `test/setup/agent-hooks.test.mjs` to the guarded Codex form |
| 3 fetch and fgctl refresh | b1f2a1e4ee (`p03b`) | the mirror "latest follows the redirect" init test is retired; `fetch_download.rs::an_asset_base_with_no_version_is_refused_naming_fgctl_version` owns the refusal proof |
| 14 worktree targets | cb09b81e75 (`p14`) | fix: the `worktree targets` sub-verb gets `required: []` (manifest test) |
| 15 contract check sees acked | 6eae1b0a72 (`p15b`) | ported onto main from `p15`; the files are byte-identical to the reviewed `p15` merged with main |

## What went wrong and how it was handled

- After `fgos git recover` (q-darpvjfviw, A), `land-abandoned-writer-mismatch` no longer occurs.
- **The `p15` sync merge reverted `.fgos/config.yaml`.** `run --sync main` kept the branch's old config, which would have
  undone main's claude-first `code:implement` order (q-ndntnkx57f). That merge was never landed. The phase was redone on
  a fresh branch from main (`p15b`), and the old `tier-9-surface/p15` worktree and branch are superseded.
- **The land gate tests a stale release fgctl.** With `--test` files, `scripts/run-tests.mjs` runs `runChosenTests`,
  which never calls `ensureReleaseArtifacts`. Phase 3's `fgctl-upgrade.test.mjs` therefore ran against an older release
  `fgctl` and failed. `fgos release check` on the `p03b` tip rebuilt the binaries, and that test passed there ("A -> B
  upgrade then repair", ticket c-10105-1796381341328). Phase 3 landed without naming that test. The full gate also
  showed two real gaps, fixed above: the retired init test (phase 3) and the Codex hook test on main (phase 1).
- **Footprint widens:** phase 1 by `test/setup/agent-hooks.test.mjs` (criterion 1), phase 3 by
  `test/rust-host/fgctl-init-download-sources.test.mjs` (criterion 3), and phase 13 by
  `test/setup/checks-doctor-config.test.mjs` (criterion 6). The phase-13 widen turned out not to be needed: main's test
  already lists `shell-rc-source-lines-live`, and the failure came only from `p03b`'s older test tree.
- **Main-checkout contention.** Lands were refused `main-checkout-dirty-overlap` three times (tier-8 plan files, then
  the secretary's discussion rename), `land-target-changed` twice and `land-remote-diverged` once, all while main moved
  every few minutes. Each was raised or retried once its cause was known.

## Other failures in the p03b full gate (not from this plan's diff)

- `cargo test -p fgos --test supervision_verbs`: 4 failures (wake, notify, two clone-race tests), which are tier-8 territory.
- `Step 06 executing-stage scout-blast-radius`: `git-addon-unavailable: digest mismatch` (environment).
- `check-decision-citation-drift` against the real repo: `plans/backlog/p-np7smclwwk-*.md:13` cites the D-local id D5.

## Left for close

- Worktrees `261204-0915-tier-9-surface-p01`, `-p03` and `-p15` hold only superseded work. Branch `tier-9-surface/p15`
  carries the bad config merge and must not be landed.
- The `-p13` worktree, at main from 18:2x, is kept for phase 13.
- `release-check-chk-c-10105-1796381341328` was left by the release check (its removal exited 1).
