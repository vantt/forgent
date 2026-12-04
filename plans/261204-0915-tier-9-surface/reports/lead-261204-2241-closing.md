# Tier 9 closing report (2026-12-04)

## Status

All 15 phases are on main and the plan is done. The full gate ran on the integrated tree, `tier-9-surface/p13i` at
fd4e938b6d (main 8e0f1b5f2d plus the closing commits): `fgos release check`, ticket c-76478-1796396513157, was green.
`npm test` passed 6643 tests with 0 failures, and `cargo test --workspace` passed in all 382 test binaries.

| Phase | Land |
|---|---|
| 1 agent hooks | e270e712b5, test follow-up e58a33ec67 |
| 2 timer | bc6f71cb09 |
| 3 fetch and fgctl refresh | b1f2a1e4ee |
| 4 init durable | 4665feb3dc |
| 5 doctor and shell integration | fe2d6f13e1; test follow-ups 2b631935a7 (registrations, #7, how-to) and ba91257339 (cli_tests) |
| 6 frontmatter reader | 00b8821478 |
| 7 host text and probe | 1125ee50a7 |
| 8 gateway deny | ee9b296be5 |
| 9 citation helpers | da5b22309d |
| 10 one confined arm, `land --catch-up` | 272db3fbae |
| 11 specs | f01a48ad09 |
| 12 model rows | fdf11b751a (views re-rendered in this land; identical to 0adcce7148) |
| 13 integrate, gate, close | this land |
| 14 worktree targets, dirty refusal | cb09b81e75 |
| 15 contract check sees acked | 6eae1b0a72 |

## Section 6 checks

- **Dispositions applied.** Every review finding was accepted and fixed, or deferred in an earlier report:
  `lead-261204-1648-wave-1-progress-and-park.md` and `lead-261204-1901-wave-2-lands.md`. In phase 10 the reviewer's two
  blocking findings were fixed and rechecked: the skill now routes a confined supervisor's `--catch-up`, and the race
  test now accepts exact outcomes only and proves that the catch-up waited. In phases 11 and 12, all five non-blocking
  findings were fixed: the retired `fgos setup` text, two overclaims, the claude-plugin portal now pointing at
  `host-surface`, and the exception wording.
- **No leaderless plan.** This plan had a live lead to close.
- **No unowned unmerged branch on T9 paths.** These worktrees hold only superseded work and go to the supervisor for
  removal: `261204-0915-tier-9-surface-p01`, `-p03`, `-p13` and `-p15`. Branch `tier-9-surface/p15` carries a sync
  merge that reverts `.fgos/config.yaml`; never land it. `release-check-chk-c-10105-1796381341328` was left by a release
  check whose removal exited 1.
- **Owning tests green.** Shown by the full gate above. The three `land --catch-up` tests and the
  `fgos-distribution` git-gate tests ran unconfined.
- **Doctor rows clean.** `registrations.test.mjs` and the doctor how-to agree with the 121-row registry.
- **Model gate clean.** `cargo test -p fgos --test authority` and `test/architecture.test.mjs` are green in the gate.

## Rows

- **Closed in this land:** the 18 remaining `source` rows, each note naming its commit, plus p-cgf7ssy6ua. That row's
  `fgos-distribution` git-probe tests are green and named in the unconfined gate.
- **Worked on, not closed, so moved out of `source`:**
  - p-k4tf5aerpc: owner answer q-hpop5mji6y, the gc-test clause is debt with no process-table port.
  - p-d3vxsgz6to: item 1 is still open; direct-leg probe rows can still carry a null reason (`account_probe.rs`
    473-481).
  - p-x2ta6ba5aj: criterion 5 (debt-ok) asks for 20 consecutive CI runs after merge.
  - p-5d2e1c9a: the gate ran its `umask 002` driver-directory cases, but nobody recorded a run of the whole
    rust-host fixture suite under `umask 002`, which its Done-when asks for.
- **Debt-ok criterion 16:** the first `fgos worktree targets --reap` on this machine runs after a release carries the
  verb.
- **New rows opened during the run:**
  - p-5l2evsjdew: a land gate with `--test` files tests a stale release binary.
  - p-vnqtytfaes: a resumed unit leaves earlier edits uncommitted (opened from the run notes).

## Left-out table

Unchanged from `plan.md`. Each row there still waits on its named owner pick or outside dependency.

## Owner list (RUL104: ideas, not done)

1. **Forward `--catch-up` through the confined request socket.**
   - Problem: a confined supervisor cannot move main itself and has to send it to `lead:SUPERVISOR`.
   - Benefit: one fewer hop.
   - Cost: widens what a confined head may run.
2. **A land gate that names a release-tree test should build the release binaries** (p-5l2evsjdew).
   - Problem: phase 3's own test had to be dropped from `--test`.
   - Benefit: a land proves what it names.
3. **The worker sandbox cannot run `fgos authority render`, `rustfmt` or `cargo fmt`.**
   - Problem: each one cost a second unit or a hand-made patch.
   - Benefit: generated views and formatting fixed in one unit.
4. **Run the full gate when a phase changes `packages/component-authority/model/`.**
   - Problem: phase 12's view drift showed up only in the full gate.
   - Benefit: model view drift is caught at the phase's own land.
5. **Remaining one-arm sites outside this plan:** `mailbox_identity.rs:380` and `session_rotation_hook.rs:81,766`
   read the head socket directly.
