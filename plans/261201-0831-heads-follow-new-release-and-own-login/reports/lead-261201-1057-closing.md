# Closing report: heads follow a new release, and one Claude login renewal no longer logs out the other heads

Lead: `head:lead-forgent-261201-0831-heads-a33ea`, 2026-12-01 08:40-11:00 (Asia/Saigon).

## Outcome

All four delivery phases are on main, and the full gate is green on the integrated tip `9daab9f748`
(`fgos release check`, ticket `c-51265-1796096525587`: `npm test -- --test-concurrency=6` exit 0,
`cargo test --workspace` exit 0). Every `core` criterion is met. One `debt-ok` criterion (8, the live check after the
next real release) is open as named debt.

| Phase | Landed | Notes |
|---|---|---|
| 1 Heads record their release; release rotation starts from the active release | `7228681d09` | review: 3 blocking fixed (executor kept the old host binary, successors did not record `activationId`, a test fixture) |
| 2 One refresher per Claude login, pushed into live homes | `3592325880` | review: push rebuilt through the existing compare-before-write door inside `refresh_ahead`; recheck: homes read only through the agent-file door |
| 3 Keeper rotates stale heads and keeps logins fresh | `19c3f99631` | review: `session rotate --reason` added end to end; failures raised; tending also on every full watcher tick |
| 4 Specs and changelog | `9daab9f748` | session-host, supervision, agent-confinement specs; `changelog.d/261201-0831-heads-follow-release-and-own-login.md` |
| 5 Integrate and gate | this report | the full gate on main's tip |

## Acceptance criteria

1. [core] Met. A head records `activationId` at start and when a rotation places its successor
   (`src/session-host/head-start.mjs`, `src/session-rotation/rotate.mjs`). The keeper orders one `release` rotation
   for an idle stale head, none mid-turn, none for a current head, never twice for one head and activation
   (`packages/supervision/rust/tests/keeper.rs`; `test/session-host/head-start.test.mjs`). Both run in the green gate.
2. [core] Met. The rotation executor and its successor run from the active release's payload with that release's host
   binary, with inherited `FGOS_ACTIVE_*` dropped. An unreadable activation refuses as `activation-unreadable`
   (`test/session-rotation/rotate.test.mjs`, two-release fixture).
3. [core] Met. `refresh_ahead` renews the store once, then under the same account lock brings every live home older
   than the store up to it through `apply_renewed_credential`. Only `claudeAiOauth` is replaced; other keys such as
   `mcpOAuth` survive. A home with a later own login is untouched; a vanished home is skipped and never recreated. A
   symlinked, FIFO or oversized home file is skipped through the agent-file door. Proven in
   `packages/execution/engine/tests/credentials.rs`.
4. [core] Met. The keeper calls `refresh_ahead` once per account with a running head. It waits at most 2 s for the
   account lock, uses the runtime dir recorded in the head's selection, and runs on every full watcher tick that did
   not wake, plus once per wake (`keeper.rs` tests; `supervision.rs` host tests
   `a_full_tick_without_a_wake_tends_the_heads_and_no_other_tick_does`).
5. [core] Met. `reports/phase-02-claude-reread.md` (landed `7f6664c5a2`): in one 1.7 s process the CLI opened
   `.credentials.json` 37 times read-only and ran 31 `statx` after its first request, so it re-reads during a
   session. The `login` rotation is therefore not wired; the reason exists in `ROTATION_REASONS` but nothing orders it.
6. [debt-ok] Met. `fgos session list` rows carry `account` (provider/accountId from `provider-capacity-selection.json`)
   and `activationId` (`test/session-host/head-list.test.mjs`).
7. [debt-ok] Met as "cannot be found". No record names the pane that renewed `tetcu` at 2026-11-24 22:02 (15:02 UTC).
   The provider-capacity audit (`~/.fgos/runtime/provider-capacity/audit.jsonl`) has no `tetcu` row between 14:30
   and 15:30 UTC. `renewal-owner.json` keeps only the latest owner (2026-11-30). The copies staged at home removal
   under `account-locks/claude/tetcu/stores/claude/pending/` from that day are pruned. Four unit runs used `tetcu`
   that evening; the closest, `unit-run-1795531913842-d86ba423`, ran 21:51-22:00 local and ended `blocked`, and its
   finalization records a write-back target but no renewal. The 2026-11-29 repeat recorded in `p-5i2avek4we` supports
   the row's hypothesis; this plan removes the cause instead of naming the pane.
8. [debt-ok] **Not met yet: named debt.** It needs the next real `fgos release run`, then `fgos session list`
   showing every running head on the new `activationId` within one keeper tick plus one turn. No release ran before
   close. Caveat for that check: an idle-mode watcher tick does not tend; running heads normally keep the watcher
   active.
9. [debt-ok] Met. agent-confinement §13.1 point 4, session-host §8.3/§8.4/§8.7/§8.10, supervision keeper paragraph,
   and the changelog fragment.
10. [core] Met. Green gate on `9daab9f748` (above).

## Findings deferred, with reasons

- A keeper `release` order that fails after the ledger records it (spawn failure, non-zero exit, executor dying after
  `started:true`) is not retried until the next activation. The failure is raised once, except for a dead detached
  executor, which raises nothing. This is by design ("never twice"), and is the first thing to look at if criterion 8
  fails.
- Keeper event ids are deduplicated for life (`wake.rs`, outside this plan), so a login refresh that keeps failing
  for one account surfaces once.
- `refresh` treats every `skipped` outcome as success, so layout or read errors are not raised.
- The release-orders ledger never prunes old entries and has no lock against a manual wake beside a watcher wake (the
  worst case is a harmless `rotation-in-progress`).
- A symlinked `.claude` parent of a home is followed on write. The existing apply-into-seat path shares this, so it
  belongs to both paths, not to this plan.
- `npm run fgos:dev -- session rotate` in a checkout with an activation now runs the installed release's executor,
  not the working tree; with no activation it refuses, as the phase asked.
- `rotate.mjs`: the `activationField` helper sits between `existingIn` and its doc comment (cosmetic).

## Run frictions (for the supervisor and the backlog)

- The gemini executor fails every unit (`infra-exec-failed`: agy no longer knows `gemini-3.8-flash-high`), and a unit
  does not fail over to the next pool member. Both units of this plan ran on `claude` instead. Raised `41353ec44c0baa1f`;
  rows `p-vxklimatrs` and `p-ppvhyiiwsq`.
- A unit that ends `blocked` leaves its edits uncommitted, and no later unit in that worktree can commit them
  (`verdict-inconclusive`, pre-launch dirt credited to nobody). This was hit twice here (phases 2 and 3); each cost a
  fresh worktree and a redo round. This is a new instance of `p-x6xff73pgh` (P1). A unit's sandbox also cannot read a
  sibling worktree or run `git cherry-pick`/`apply`, so the only way to carry work over is `git show <commit>:<path>`
  of committed work, or redoing it.
- Main's land gate went red three times in two hours, each time from a backlog row written by a portfolio write
  outside the gate (`p-vxklimatrs` D4, `p-54zqhvv3rd` and `p-gfdhojihyf` bare RUL104). Each blocked every head's land
  until the supervisor fixed it (raised `88ffd4e6683b6459`, `923cf48bcb17151f`, `12649bf0782a581f`).
- `land-target-changed` twice and one `land-abandoned-writer-mismatch` while a sibling plan landed. The supervisor's
  `fgos git recover` found a live writer, not an abandoned one.

## Cleanup

- Removed by the land door: the p01, p02-r2, p03-r2 and p04 worktrees.
- Kept, for the supervisor:
  - `forgent-worktrees/261201-0831-heads-follow-new-release-and-own-login-p02`: dirty. Superseded by p02-r2 (on main).
    Its uncommitted edits are an earlier version of what landed. Branch tip `03a56bb87f` is on main.
  - `forgent-worktrees/261201-0831-heads-follow-new-release-and-own-login-p03`: dirty. Its branch tip `ecc3b1558b` is
    not on main, superseded by p03-r2 (`19c3f99631`, which carries that commit's content plus the review fixes).
  - `forgent-worktrees/261201-0831-heads-follow-new-release-and-own-login-p05`: clean, tip `9daab9f748` on main
    (gate only).
- Per the standing rule, dirty and unmerged worktrees are listed here and not deleted.

## Debt

- Criterion 8 (live check after the next real release). Backlog row requested from the secretary.

## Unresolved questions

None for the owner.
