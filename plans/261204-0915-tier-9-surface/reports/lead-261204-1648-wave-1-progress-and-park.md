# Tier 9: wave 1 progress and park (2026-12-04)

## Status

Seven phases are on main and four more are reviewed and ready to land. Those four wait on an owner answer about a land-door
lock (q-darpvjfviw). Phases 10 and 12 still wait on tier 8, and 11 and 13 follow them.

| Phase | State | Evidence |
|---|---|---|
| 2 timer | landed | bc6f71cb09 |
| 4 init durable | landed | 4665feb3dc |
| 5 doctor and shell integration | landed | fe2d6f13e1 |
| 6 frontmatter reader | landed | 00b8821478 |
| 7 host text and probe | landed | 1125ee50a7 |
| 8 gateway deny | landed | ee9b296be5 |
| 9 citation helpers | landed | da5b22309d |
| 1 agent hooks | reviewed, land refused | branch `tier-9-surface/p01b` (703bd76085) |
| 3 fetch and fgctl refresh | reviewed, land refused | branch `tier-9-surface/p03b` (d4496534c8) |
| 14 worktree targets | reviewed and rechecked, not yet tried | branch `tier-9-surface/p14` (9e8e636b9f) |
| 15 contract check sees acked | reviewed, land refused | branch `tier-9-surface/p15` (d49bb91f61) |
| 10, 12 | held | tier-8 phases 6, 7, 10 are ready, not done; tier-8 phase 9 is draft |
| 11, 13 | wait | depend on 10 (and 12) |

## The land refusal

Phases 1, 3 and 15 are refused with `land-abandoned-writer-mismatch`. That happens only for branches whose worktrees this
lead created today; branches from the earlier lead's worktrees land. The supervisor traced it to old Land chains kept
for writer 711df800 and asked the owner to confirm that writer dead (q-darpvjfviw). Phase 14 is likely to hit the same
refusal. When the question is answered, land the four branches with the tests each phase names. Phase 3 also names
`test/rust-host/fgctl-upgrade.test.mjs`, which the worker sandbox could not run because it needs a built native addon.

## Owner decisions applied

- q-ndntnkx57f (A): `code:implement` runs on claude. Units ran with claude as a soft preference. The binding used sonnet.
- q-jtbidjexpx (A): criterion 17 was added; phase 15 delivers it.
- q-hpop5mji6y (A): phase 3 closes without its gc-test clause. That clause is debt, and p-k4tf5aerpc stays open: the git
  gate's scan reads the real /proc and has no fixture port.

## Review findings deferred (for phase 13 and the closing report)

- Phase 1: the generated extension imports `node:path` even with mailbox off; the extension test skips silently when node
  is absent; a comment in `agent_hooks.rs` (~317) describes the shell wrapper loosely. Extensions written by an earlier
  release now read as edited on uninstall. The extension blocks when the shim is missing, slow or moved; phase step 2
  asked for that asymmetry.
- Phase 2: the timer reads `releasePath` rather than the launcher's digest rule; backlog p-ah335xpqcj.
- Phase 4: an always-true assertion in the gate test, a comment misquoting RUL18, a narrow door pattern for the old
  `root.json` write, and a helper name (`settle_activation_install`) now shared with `root.json`.
- Phase 5: the relative-state-root refusal has no test; a blank state root is handled unlike the launcher; one unreadable
  rc file hides the other files' dead lines; the doc wording is broader than the code (only `--fix` rows switch to
  `fgctl init`). The 7 `wiring::doctor::confinement` test failures came from the PID-namespace sandbox. `fgos release check`
  confirms them.
- Phase 6: other Rust frontmatter cutters (`portfolio.rs` in apps/fgos and supervision) are outside the door row's patterns.
- Phase 7: direct-leg probe rows can still carry a null reason (`account_probe.rs` 473-481), so p-d3vxsgz6to keeps that
  remainder. The new probe test assumes `FGOS_ACTIVE_RELEASE_PATH` is unset. Non-recorded rows still name removed
  directories.
- Phase 9: two stale header comments in `scripts/check-decision-citation-drift.mjs`.
- Phase 14: `--reap` refuses when there are no linked worktrees, and it trusts a listing that failed partway
  (`head_request.rs` ~2557). A read-only listing is checked as `worktree.remove`. `cargo test -p fgos --test authority`
  fails on `component-boundary.md` render drift, which this diff does not touch.

## Process notes

- The runner never commits a path that was already dirty when a unit started. Phase 1's and phase 3's edits were left
  uncommitted after units that stopped `blocked`, and no later unit could commit them. They were redone in fresh
  worktrees (`-p01b`, `-p03b`). The stranded worktrees `261204-0915-tier-9-surface-p01` and `-p03` hold only superseded
  work; they go to the supervisor at close.
- `run --sync main` was refused at first because `plan-contract-check` could not see acked questions. Phase 15 fixes
  that (p-hzs2roh4y3; duplicate p-6haw7lnd3t closes with it).
- On fg-server2 the 4 lane seats are shared with tier 8, so this lead keeps at most 2 units in flight.
- After the phase-8 land, the main checkout kept the pre-land content of three paths staged (backlog p-afcct2wcum). The
  supervisor restored them.
- Reviewers' cargo builds filled the 16G `/tmp` once. Build directories are now removed after each review.
