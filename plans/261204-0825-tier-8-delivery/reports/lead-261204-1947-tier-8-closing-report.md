# Tier 8 closing report

Lead: `head:lead-forgent-261204-0825-tier-8-3db8d`. Plan `261204-0825-tier-8-delivery`. Written 2026-12-04.

## Outcome

Phases 1-10 landed on main, each reviewed by an independent reviewer, every accepted finding fixed and rechecked.
Phase 11 (integrate, gate, close the rows) is the closing step this report belongs to.

| Phase | What it does now | Landed |
|---|---|---|
| 1 | Admission admits a ready plan with a parked phase (refuses `admission-plan-stale` only for a real `plan.md` edit), ranks plans at or after `supervisor.originFloor` (default `2611`) first whatever their priority, and a failed publication records the refused item and rule as structured data from the index builder through the land door | `8bd1f7f990`, `30d2e034c9` |
| 2 | The watcher fallback wakes only for kinds whose action is `wake-supervisor`; the `session-no-result` rule is written in `core/watcher/README.md` | `1910afc802` |
| 3 | A plan close honours `keepOpen` (validated per plan), and the land door deletes a fully merged phase branch through the Git door, reporting a kept one | `e41d9bdbbf`, `a15429a6cb` |
| 4 | The contract check flags a ready plan whose `source` cites a done row, reading rows through the YAML door | `9110cfe752` |
| 5 | `buildPrompt` refuses a step with no skill by name; the coding execute check reads the skill from the registry | `fe73f22126` |
| 6 | The supervisor skill fills a freed lane from the newest standing order (at most two plans, `--name ds-<id>`); the lead skill merges, never rebases | `dec307e3f5` |
| 7 | The keeper skips run references (by exact id shape) and capabilities with named reasons recorded on the decision; `supervisor queue` answers a bounded reply with `more`; a status commit makes the next idle tick full in production; land answers `branchDeleted`/`branchKept`; widens wait as pending footprint (owner q-neccnuzkdm B) and land with the phase, read by land, run door and admission through `fgos supervisor footprint` | `e19976867f`, `8f5fbf6671` |
| 8 | `cargo clippy -p fgos-supervision --all-targets --no-deps -- -D warnings` is clean | `038f4ab65e` |
| 9 | The T8 model rows match the code (supervision, work-state, documentation) | `a8efc25d23` |
| 10 | The T8 specs say what the code does | `56cc2ec18e` |

## Release check

`fgos release check --worktree <p11>` at tip `8db1cb6de6` (ticket `c-1311063-1796387128585`): red.

- `cargo test --workspace`: `apps/fgos/tests/authority.rs` fails because the model views were not regenerated after
  phase 9 (tier 8's miss; the render door could not be run from the lead's or a unit's sandbox). Raised for the
  supervisor as a chore with the exact argv (event `e44e37ebb644a5c1`).
- `npm test`: three `test/setup/registrations.test.mjs` cases fail on tier 9's new doctor row
  `shell-rc-source-lines-live` (108 registry rows vs 107; Data Dictionary #7 and the doctor how-to miss the row). Tier 9's.

Rerun at tip `2c4e1554b8` (main `b1d36f9511`, after the supervisor's view render `32ed34717a` and tier 9's
`ccb7972bed`; ticket `c-4887-1796389356055`, 25 minutes): still red, neither failure in tier 8's code paths.

- `cargo test --workspace`: `apps/fgos/tests/cli_tests.rs:3484`
  `doctor_without_node_fails_each_bridged_row_naming_node_once_and_the_host_rows_still_answer` expects only
  `fgos doctor --fix` beside the Node line in `next`, but tier 9's `0314d859ee` now (intentionally, per its
  `reports/lead-261204-1516-phase-05-doctor-notes.md`) names `fgctl init` for an unactivated project. The first run
  hid it because cargo stopped at the `authority` binary. Deterministic; tier 9's to fix.
- `npm test`: `test/scripts/test-select.test.mjs:700` `runShadow: an escalated (full) decision skips ...` got a null
  comparison (base unresolvable through the git addon). It passed in the first run, and nothing it reads changed
  between the two tips; treated as an environment flake and watched in the next rerun.

Second rerun at tip `034f016d76` (main with tier 9's assertion fix `3556e493fb`; ticket `c-14862-1796392349936`,
28 minutes): red, again outside tier 8's code. `runShadow` passed (the flake above is confirmed).

- `cargo test --workspace`: `apps/fgos/tests/authority.rs` again; views `component-boundary`, `readme-owner-table`
  and `architecture-map-contracts` differ from the model because tier 9 phase 12 (`23724dc059`, `5d56dcf01a`, landed
  `fdf11b751a`) changed `components.yaml`/`contracts.yaml` after the render `32ed34717a` without rendering. Needs
  `fgos authority render` by the supervisor once more.
- `npm test`: every case of `test/rust-host/fgctl-upgrade.test.mjs` failed in its shared fixture: `fgctl init` refused
  `git-predecessor-writer-live: process scan incomplete` on a process caught starting with an empty argv (pid 2854249).
  A machine-state race, not a code change; watched in the next rerun.

Third round, after the supervisor's second render `0adcce7148`. The supervisor reported two gated tests red in tier 9's
gate, `supervision_verbs.rs` `a_row_routed_to_notify_...` (:367) and `wake_with_no_live_supervisor_...` (:432). Both
still expected the fallback wake that phase 2 removed for kinds not routed to `wake-supervisor`, and both skip under
OS confinement, so no unit or reviewer ever ran them (the cargo binaries before them hid them in earlier checks). Fixed
in the tests (notify kind: `wakes == 0`; the wake scene routes `discussion-settled` to `wake-supervisor`), landed
`8e0f1b5f2d` (branch `tier-8-delivery/p11b`); both pass in the next check.

Two checks at tip `29404c5dcc` (main `8e0f1b5f2d`):

| Ticket | npm test | cargo test --workspace |
|---|---|---|
| `c-22634-1796397172317` | green | every unit and integration test green; `Doc-tests fgos_agent_start_context` E0463 |
| `c-26359-1796400543184` | 2 cases `git-addon-unavailable: digest mismatch` (p-lw2ozhscp5) | same: all green except the same doc-test |

The doc-test (`error[E0463]: can't find crate for fgos_agent_context_engine`, `ace.rs:7`) passes on the same tree in a
fresh target, alone and with feature unification (`cargo test -p fgos-agent-context-engine -p
fgos-agent-start-context --doc`), and passed in tier 9's gate the same afternoon; the failing runs logged `Blocking
waiting for file lock on build directory`. It is the shared gate target, not the code. `fgos backlog add` refused a
row for it as a near-duplicate of p-5l2evsjdew (which is about stale release artifacts, not this); the supervisor is
asked to place it. Earlier rounds' addon failures (`runShadow`, `loop.test.mjs:1905`) are the same p-lw2ozhscp5 class.

No single check has come back green, so criterion 14 is not claimed.

Final round. The `fgos_agent_start_context` doc-test kept failing E0463 after a targeted clean: the gate's exact
`rustdoc` command reproduced it by hand, and swapping engine artifacts moved the rejection to `fgos_yaml_doc`, while
`cargo test --workspace --doc` on the same tree in a fresh target passed all 37 units. The supervisor then cleaned every
workspace crate from `.fgos/runtime/land/cargo-target` (117817 files, 75.9 GiB, dependency cache kept). The next check
(`c-53406-1796409487348`) had npm green and failed cargo once on the process-scan race tracked as p-k4tf5aerpc
(`apps/fgctl/tests/git_wal_activation_gate.rs:125`, a process with unreadable `/proc`; the test passed in eight earlier
runs). **`c-55096-1796410819621` at tip `29404c5dcc` is green: npm exit 0, `cargo test --workspace` exit 0, the
doc-test included.** Criterion 14 is met.

Rows at the plan close: the land door closes every row in `source`. The nine closed by code stay there; the five kept
open (table above) were removed, because the active release predates phase 3's `keepOpen`; STR73, p-po4nkcyzfq,
p-pijh7txeft and p-qvgaqip4tj were added, closed with the evidence named under Rows (no head may write a backlog row
directly: `session write` is not in the lead's grant and the run door refuses `plans/backlog/` paths). The row for the
doc-test E0463 in the shared gate target was opened by the supervisor (`fgos backlog add` refused it as a near-duplicate
of p-5l2evsjdew). Worktrees for the supervisor at close: `-p11` (tip `29404c5dcc`, sync merges of main only), `-p11c`
(created for the row unit that the run door refused; no commits) and those listed under Debt and notes.

## Rows

Closed by this plan (in `source`, closed by the plan close): p-qo6dsjzbfu, p-24daj7rjgg, p-tr2u3bdlce, p-xpeg4jshiu,
p-eiach6wsc2, p-c34xgdfike, p-cufo443yoe, p-zhytdzq7x6, p-nyqgn6nfwl.

- p-zhytdzq7x6 closes on "paged or bounded reply": the reply is bounded with `more`, and a confined supervisor drains
  any size by marking events handled. A real cursor (read past events it leaves open) needs `routing.rs` and the
  head-request contract; not built (see owner list).
- p-nyqgn6nfwl closes for the supervision crate; CI's workspace clippy step runs the same command but is red on three
  fgos-git lints, opened as p-grigol6jzj (T2).
- p-cufo443yoe: a run reference has no session in the Identity directory, so the keeper skips it by name
  (`run-has-no-session`) instead of guessing its lead; resolving a run to its lead would need run records that name
  who started them.

Kept open, removed from `source` so the plan close does not mark them done, each with its reason:

| Row | Reason |
|---|---|
| p-du3gbevrs5 | criterion 3 (debt-ok): the 24-hour re-measure of `session-idle` wakes needs the release carrying phase 2 activated and a day of live wakes. Query: `core/watcher/README.md` |
| p-ogziciqtrb | criterion 3 (debt-ok): the `session-no-result` count is measured by the written rule after activation |
| p-x27xexadzk | criterion 8 (debt-ok): a live lane free that opens the next planner needs a real `plan-done` with an unplanned next step after activation |
| p-a5m3ezs4v4 | criterion 10 (debt-ok): the main-notes-hour measure runs on live traffic after activation. Under-traced footprints: 215 widen commits of 4748 on main since 2026-11-20 (4.5%), concentrated on large tier plans (tier 1: 20, tier 3: 19, tier 0: 13), so planners under-trace multi-component plans; this plan itself widened eight times, mostly for files a brief placed in the wrong crate |
| p-xdgjxoqluw | only F1 was in this plan; F2-F4 were never in scope and G7's fix is host-surface (T9) |
| p-hzs2roh4y3 | moved to tier 9 by owner q-jtbidjexpx A (removed from `source` at `eef5cd760e`) |
| p-g7yn3j7q4x | parts 1 and 3 are owner picks (as planned) |
| p-47dtc3qfi5 | no release ran from this plan |
| p-u4gmg3dqfx | `node scripts/plan-contract-check.mjs --all` still counts 4 legacy plans whose frontmatter is not valid YAML |

Closed with evidence, no code: STR73 (the skills it names are gone; superseded by p-eiach6wsc2), p-po4nkcyzfq (no twin
file left, `92a633d514`), p-pijh7txeft and p-qvgaqip4tj (phase 4: overlap and clash only warn since `2b6d62f18f`, stale).

Opened by this plan: p-vnqtytfaes (a unit resumed over an earlier attempt's edits commits only the files it changed
itself, silently; hit five times here), p-grigol6jzj (workspace clippy red on fgos-git).

## Debt and notes

- The gated `supervision_verbs` tests skip under OS confinement, so every unit and reviewer saw them skipped; only the
  unconfined release check runs them. `a_row_routed_to_notify_runs_the_mailbox_verb_and_is_counted_as_a_notify_or_an_error`
  failed in two unconfined worker runs and was never compared with main; the release rerun decides.
- The pending-widen store is per machine (`.fgos/runtime/pending-widens/`): a lead and the admitting supervisor are
  expected on one machine; recorded in `docs/platform/supervision/spec.md`.
- `src/state/work.mjs` (kernel) and `src/state/decision-question.mjs` (domain) read the file system; their tags keep
  their layering position with that gap named in the model reason. Moving the reads behind a port is a refactor.
- New row needed (secretary): `src/runner/operation-choice.mjs:196,198` read `run.json`/`result.json` uncapped.
- Worktrees to hand to the supervisor at close: `-p05`, `-p06`, `-p06b` (superseded), `-p01b` (unlanded parser
  attempt, rejected by review), `-p01c` (kept by its land: untracked report copy), `-p07c` (one uncommitted
  `Cargo.lock` line, superseded by `-p07d`), and any the final lands keep.

## For the owner (RUL104: ideas to add, each with reason and benefit; nothing here is built)

- p-sejldapfcy, D3: cargo test in the land gate and a configurable `CARGO_TARGET_DIR` (land gate config, protected).
  Today the land gate runs only node tests, so phase 9's stale views and a Rust regression reach main and are first
  seen by the release check. Benefit: red Rust never lands.
- A real cursor for `supervisor queue` (p-zhytdzq7x6 remainder): needs `routing.rs` and the head-request contract.
- p-nqftk5hypy, p-k264v7n6an, p-xnu3jnds2u (grants and confinement); p-5iq6tnsjdl, p-kvqp2ih4mf, p-u45wrvmnre,
  p-sdwybf7yre, p-r3qqgwtcai (new supervision mechanisms); D5 (one plan reader for Node and Rust); p-bmrmckasdn
  (rename); p-vxklimatrs (periodic review); p-rk25cfw4ct (`landRunnerItem` path); p-xzc4voe4zh (`loop.test.mjs`);
  p-c6au2dlxpt; p-g7yn3j7q4x parts 1 and 3; DF4's `DEFAULT_DOMAIN` with `work_source.rs:366`; STR70a's close;
  p-ixrbglli5o item 6; the owner of `core/skills/distill/` (DF6, p-4vjneux6wv). Reasons as in `plan.md` "Left out".
- Lead permissions met on the way: the lead cannot run `fgos git recover`, `fgos slots`, `fgos supervisor plans` or
  `fgos authority render`, and a confined unit cannot run the render door; each cost a supervisor round trip today.

## Unresolved

None for this plan. The shared gate target needed a full clean of workspace crates before its doc-tests loaded; that defect, p-lw2ozhscp5 and p-k4tf5aerpc stay open outside this plan.
