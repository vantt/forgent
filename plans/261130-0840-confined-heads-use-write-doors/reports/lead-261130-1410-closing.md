# Closing: confined heads use write doors

Lead `head:lead-forgent-261130-0840-confin-501d8`, 2026-11-30 14:15 (Asia/Saigon). The plan is `done`. Criteria 1-8
are met. Criterion 9 (`[debt-ok]`) is named debt on p-fuys25q5fm, because plan 261124-1853 is still `draft`.

## Criteria and evidence

| # | Mark | State | Evidence |
|---|---|---|---|
| 1 | core | done | Phase 1 landed `192603ab1e`. Owning proof is the table-walk test in `apps/fgos/src/routing.rs`. Details are in `lead-261130-1313-progress-before-release.md`. |
| 2 | core | done | Phase 2 landed `78dba5ea40`. Proven live by criterion 8. |
| 3 | core | done | Phase 3 landed `9576d9431d`. |
| 4 | core | done | Phase 5 landed `b27137deca`. The round-trip test is in `apps/fgos/tests/mailbox_routes.rs`. Proven live by criterion 8. |
| 5 | core | done | Phase 4 landed `7323774c27` and `864efcfceb`. |
| 6 | core | done | Phase 3, Busy-publish test in `apps/fgos/tests/session_write_publish.rs`. |
| 7 | core | done | Phase 6 landed `6d72f37963`. |
| 8 | core | done | `lead-261130-1340-live-check.md`. The two-path widen from the confined lead returned ticket `c-388255-1796020040388`, one commit `3620b1e34f`. After the lead was rotated onto the active release, the supervisor's mail `12c5edec59c5164a` was listed by `fgos mailbox inbox` and drained by the hook at 14:12. |
| 9 | debt-ok | named debt | Phase 7 is withdrawn. Plan 261124-1853 (confinement to Rust) is still `draft`, and its rule R6 owns `src/runner/dispatch/confinement/**`. The remainder is to drop the writable `mailbox.lock` and `runtime/mailbox` binds from the cage once that plan is `done`. It goes on backlog row p-fuys25q5fm. |

Full gate: `fgos release check` ticket `c-382855-1796016511751` on tip `1064d98285` passed: `npm test` and
`cargo test --workspace` both exited 0. The release was activated by the supervisor from main `ac53353c1a`
(activation `act_000001a22b1c3004`).

## Named debt

- Criterion 9, as above, on p-fuys25q5fm.
- Heads that started before the activation (about 06:27 UTC, 13:27 Asia/Saigon) keep the old mail binding until
  they are rotated. They have no mailbox name, so mail to them is refused `unknown-name`. This is not a code defect;
  each needs a rotation.
- Carried from `lead-261130-1313-progress-before-release.md`:
  - The host claim of a confined head's mail is not cancelled when the hook gives up.
  - The `case:head-window-` prefix is minted in run-supervisor and accepted in fgos-questions, with no test across
    the two crates.
  - The Busy-write test narrows a race but does not remove it.
  - A bare `--path` beside a valued one is ignored by `supervisor widen`.
  - Three tests that fail under load: two `head_request` timing tests and `git_recover_confirm_dead`.

## Cleanup

- The landed branches `confined-heads-use-write-doors/p01` to `p06`, `p03-r2`, `p04-r2`, `p05-r2`, `p05-r3` and
  `p08` are delivered to main. They go to the supervisor for `fgos worktree remove --delivered-to main` and branch
  removal.
- Branch `confined-heads-use-write-doors/p08-mail` (`e47bbd5467`) and its worktree
  `forgent-worktrees/261130-0840-confined-heads-use-write-doors-p08-mail` are not merged. The change was rejected
  because the live mail check passed without it. It is listed here for the owner or supervisor to discard; nobody
  deletes it by rule.
