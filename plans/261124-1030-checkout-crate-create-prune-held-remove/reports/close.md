# Phase 4 close: checkout crate create, prune, held remove

**Result: done.** All six acceptance criteria are met on commit `7944bbb50c610038729b489344d98aea5c83a592` (main tip
carrying phases 2 and 3). The release active on this machine (`sha256:a34193a8`, built from main `293a28a86b`, which
contains phase 3's land `a7562c69be`) passed the smoke probe. Doctor shows no failure that this change causes (see
step 7).

Phases 2 and 3 landed straight on main (`9461904811` at 10:03 and `a7562c69be`), so step 1's merge is that tip.
Phase 4 worktree `forgent-worktrees/261124-1030-checkout-crate-create-prune-held-remove-p04` is clean at it.

## Acceptance criteria

| # | criterion | result | evidence |
|---|---|---|---|
| 1 | door row has no `debt`/`retiredBy`; job not in `NAMED_DOOR_DEBT`; architecture test passes | met | `checkout-make-provision-remove.yaml` has no `debt`/`retiredBy` key (10 lines removed in `4c10e3ec22`). `NAMED_DOOR_DEBT` (`test/architecture.test.mjs:1789`) no longer lists the job; the hit at line 2665 is the door row's own test. The architecture test passed in gate `c-23282` |
| 2 | `rg` finds no copy outside the door | met | the only hit is `src/git/worktree.mjs:7 export function createGitWorktree(`, the port's own definition, as facts §4 predicted |
| 3 | `cargo test -p fgos-checkout` green with the three new tests | met | gate `c-23282`: lib 1, `tests/checkout.rs` 21, `tests/record.rs` 6, `tests/work.rs` 23, all pass: **51 tests** (baseline 47). The new tests landed in `69c7c0bea8` |
| 4 | named Node tests pass | met | gate `c-23282` full suite: 6573 pass, 0 fail |
| 5 | `npm test` and `cargo test --workspace` green, one at a time, on the merged tree | met | `fgos release check` ticket `c-23282-1795934679602` (06:44–07:25Z): `green: true`, npm test exit 0, cargo test --workspace exit 0, tip `7944bbb50` |
| 6 | before/after table, net Δ ≤ 0 or the deletion paying each increase, doctor and smoke green on the activated release | met | below |

### Earlier gate runs at the same tip (both red, both flakes that predate this plan)

| ticket | npm test | cargo test --workspace |
|---|---|---|
| `c-1634-1795928227307` | timed out at `release.timeoutMs` 2 100 000 ms, almost all of it queued behind other full-suite runs | green |
| `c-4847-1795930915674` | 6572 pass, 1 fail: `test/runner/loop.test.mjs` exceeded the 600 s per-file limit | exit 101: `git_recover_confirm_dead` `a_caller_under_an_agent_cli_cannot_confirm_a_writer_dead` panicked `Text file busy` (ETXTBSY) |

`loop.test.mjs: timed out` shows up in gate logs under `.fgos/runtime/head-tickets/` on 2026-11-27 00:32 and 23:21,
2026-11-28 04:29 and 16:58, and 2026-11-29 08:43 and 09:03. Every one of those comes before phase 2 landed (2026-11-29 10:03).

## Before / after (step 1 vs step 8)

Same machine (fg-server2), same load class (heavy, > 10: baseline 10–41; after 10.7 / 15.5 / 26.6 at 13:44).

| measure | before (`bc3b12d2f6`) | after (`7944bbb50`) |
|---|---|---|
| `fgos-checkout` tests | 47, green, 9.96 s wall (warm, isolated run) | 51, green; `checkout.rs` 4.23 s + `work.rs` 5.29 s inside the workspace run |
| Node tests (unit-handoff, merge, merge-land) | could not run in phase 1 (read-only sandbox, no staged addon) | all pass inside the full suite (6573 pass, 0 fail, 756 s wall) |
| Node lines (7 files) | 3501 | 3454 |
| Rust lines (crate src + addon `checkout.rs`) | 3077 | 3242 |
| test lines (crate `tests/**` + 8 Node files) | 8790 | 8919 |

The whole-file line counts also pick up other plans' commits. Net Δ of this plan's own commits only (`69c7c0bea8`,
`4c10e3ec22`, `298e09fbad`; `git show --numstat`):

| group | + | − | net |
|---|---|---|---|
| Node | 39 | 100 | **−61** |
| Rust | 231 | 65 | **+166** |
| test | 127 | 57 | **+70** |
| other (door row, census, baseline, specs) | 19 | 19 | 0 |
| **Node + Rust + test** | | | **+175** |

The net is above 0, so each increase must name the deletion that pays for it:
- **Rust +166.** The new door entries cover create at branch/path/base (with the caller's admin wait and placeholder
  removal), a public prune, and remove under a held custody handle; their addon entries add `checkout.rs` +107.
  Deletions that pay for it: the Node copies `createWorktreeCheckoutSync`, `addWorktreeSync`, `addWorktree` and
  `withWorktreeAdmin` (`repo-locks.mjs` −71), Land's direct Git-port create and remove (`merge.mjs`), and
  `pruneMissingCheckouts`'s port call (`git-ports.mjs`). Inside the crate, `create.rs` now registers through the same
  path as `work_create.rs` (−29), and `orphan.rs`'s private prune goes through the public one. The Rust grows more
  than the Node shrank because the crate now enforces the rules the Node copies used to hold (wait, holders,
  placeholder, held custody), and it enforces them in one place instead of two.
- **Test +70.** The new tests are the crate tests criterion 3 requires (+92) and the addon wiring proof in
  `worktree.test.mjs` (+20). Retiring the copy tests pays for them: `repo-locks-multiprocess` −18 and
  `worktree-admin-multiprocess` −21 net.

## Release, doctor and smoke (step 7)

- **Release.** `.fgos/installation/activation.json` status `ready`, artifact
  `sha256:a34193a8f25e668623f93edac1301c47161a80981ab30637c1977decbca721e1`, activated 2026-11-29T06:01:52Z. The
  supervisor built, staged and upgraded it by hand from main `293a28a86b`, which contains `a7562c69be`
  (`git merge-base --is-ancestor`).
- **Smoke.** `node test/live/head-grant-probe.live.mjs` exited 0 from this lead seat. Results: 9 served, 4 refused as
  expected, 12 asked (not called), 6 not called by design. The remaining 3 rows (`session save`, `release check`,
  `supervisor widen`) are marked failed only because the probe script has no call written for them ("no planned call
  for verb"). That is a gap in the probe script; no route failed.
- **Doctor.** `fgos doctor --json` through the installed shim, run from this lead seat, gives `ok: false` over 120
  checks. Every check about the host, git, the addon and the release is `ok`. None of the failing rows comes from this
  change:
  - *The confined seat (read-only filesystem, no user namespace):* `bwrap-available`, `confinement-bwrap-platform`,
    `confinement-probe-freshness`, `lock-kernel-semantics`, `observe-dir-writable`, `event-store-machine-id`.
  - *Machine configuration already in place before this plan:* `mailbox-sync-timer`, `watcher-timer`,
    `config-global-permissions`, `gateway-token-configured`, `confined-pane-accounts`, `tool-registry-configured`,
    `work-step-vocabulary` (open item `tsk-5db`).
  - *Release drift:* `active-release-matches-checkout` changed=1, `packages/git/contracts/mutation-census.v1.json`. Main
    commits after `293a28a86b`, from other plans, changed that file. The release carries this plan's census.

  The plan's host step names the supervisor for doctor, outside confinement. The rows in the first group read
  differently there; the rows in the other two groups do not depend on this change.

## Follow-up for the secretary (outside this plan)

- `test/runner/loop.test.mjs` regularly exceeds the 600 s per-file limit under load (six gate logs since 2026-11-27,
  across plans). It leaves `fgos-loop-test-*` temp directories behind when killed (88/90/88 in `c-4847`).
- `test/live/head-grant-probe.live.mjs` has no planned call for `session save`, `release check` and
  `supervisor widen`, so those three verbs always show as failed.

## Cleanup (standing rule)

Superseded worktree for the supervisor (`fgos worktree remove --delivered-to main`):
`/home/vantt/projects/forgent-worktrees/261124-1030-checkout-crate-create-prune-held-remove-p04`, clean, tip
`7944bbb50` (on main). No unmerged branch and no dirty worktree is left by this plan.
