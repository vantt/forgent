# Lead report: wave 1 landed (phases 1, 2, 3, 4, 5, 9, 10)

Seven of the eleven phases are done on main. Phases 6, 7 and 8 still hold on other plans, and phase 11 waits on all of them.

| Phase | Landed | Review outcome |
|---|---|---|
| 1 land leaves main clean | `c8d80c986f` | One review fix: the checkout warning now names the landed paths it left and is shown in the land output (`checkoutWarning`, text `warning:` line). |
| 2 chosen tests fresh release | `2937106e93` | One review fix: release-tree tests are found through relative imports (11 files marked, up from 4), and the word in a string no longer counts. |
| 3 contract check within reply limit | `b88dc5f0f8` | Accepted. Lead's live check (acceptance 3): from this confined head, a copy of plan `261204-1134` set to `ready` passes `node scripts/plan-contract-check.mjs` while `q-bazhsottln` is `acked` (`ok`, 12.6 s). |
| 4 questions read fast | `aa7cec6e25` | Accepted: every `questions` read goes through `read_checkpointed`; `receipt_fold`'s copy removed. Timing after the fix waits for activation (below). |
| 5 session write restores | `7b59b34641` | One review fix: the restore is decided from Git's real state (old bytes go back only when `HEAD` does not already hold the written bytes), not from a refusal-code list, so a refusal after the commit reached local main never reverts it. |
| 9 fgos-git clippy clean | `9a31b35103` | Accepted. |
| 10 renamed head's questions | `ee5ca6f699` | Step 2: no store records a head rename; options A/B/C in the phase report; secretary asked for the owner question (mail `499be8ffba6336ef`). Row `p-siwamt2owf` stays open; acceptance 10 is `debt-ok`. |

## Evidence still owed

- **Acceptance 1, incident checkout state.** The two incidents' land records (tier-0 p06-r3, tier-9 p08 `ee9b296be5`) sit in
  the git common dir. Both this head (a hook refuses `.git` paths) and the unit sandbox were refused the read. The cause is
  proven by the new stat-only land test, which fails without the refresh. The record read goes to the supervisor.
- **Acceptance 4, timing.** Before the fix, from this confined head at load 10-15: `fgos questions list --answered` 6.0-6.2 s,
  `fgos questions show <id>` 6.3 s, bare `fgos questions` 7.0-7.7 s. The 1.0-1.5 s gap on the bare list is the Node
  Work-section child (`NodeBridge::work_questions`), which phase 4's steps do not cover. Times after the fix are taken at
  phase 11 on the activated release. If the bare list stays over 1 s because of that child, the gap is an owner question
  then (move the Work section or narrow the criterion).
- **Acceptance 9, workspace clippy (`debt-ok`).** Still failing outside fgos-git: `fgos-mailbox-core` (1), `fgos-agent-context-engine`
  (3), `fgos-observe` (3). Rows are opened at close.

## Land door observation

Six lands queued at the same moment: one landed, five were refused `land-abandoned-writer-mismatch` ("run `fgos git recover`")
in `prepare`, while `fgos git status` showed the same four old pending operations as before. Landed one at a time, all five
passed `prepare`. Two then failed the `cargo fmt --all --check` gate and landed after a formatting unit. The concurrent
refusal is worth a backlog row if it repeats.

## Next

Phase 6 waits on `261204-1134` phase 17 (running); phase 8 on `261204-1306` phase 2 and phase 7 on its phase 3 (that plan is
`ready`, not started). Phase 11 runs after 6, 7 and 8.
