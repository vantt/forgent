# Shaper refusals, reproduced (phase 2)

Date 2026-12-08, Asia/Saigon, base `3a0c45b5e7`. Read-only: no source, test or other plan changed.

## Method

- **Ran** the existing harness (no live session, no throwaway probe was needed):
  - `cargo test -p fgos-run-supervisor --test head_request -- head_save a_planner_mailing the_window_forwards a_forwarded_backlog a_ticket_read release_check_is_the_leads_alone` : 11 passed.
  - `cargo test -p fgos-session-host --test forwarder --test permissions` : 27 and 19 passed.
  - `cargo test -p fgos --test questions_head` : 13 passed.
  - `node --test --test-name-pattern=shaper test/session-host/head-request.test.mjs` : 3 passed.
- **Reasoned from code** (file:line cited) for each exact refusal text that no existing test asserts for the shaper persona. The
  harness builds a shaper (`head_request.rs` tests lines 618, 3841, 5589) but no test sends it the exact acts below, so those
  refusal strings come from the code path, not from an observed run. Each is marked "read".
- Table: `packages/session-host/contracts/head-permissions.v1.json` lines 67-79 (`shaper` inherits `head`; adds `mailbox send`,
  `session save` native, `land` node, `request result` node; cage `writes: [plans/discussions]`, `mailbox: true`). The `head`
  base row set is lines 1-35 (`questions ask|ack|cancel` allow node, `questions answer` deny node, `supervisor raise` allow
  only `--kind coordination-help`, `backlog add` allow, `friction record` allow). The shaper holds no `supervisor queue|plans`
  read row, no `session write`, no `session start`.
- Dispatch: `decide` `packages/run-supervisor/rust/src/head_request.rs:1680`; a policy (`node`/`native`) verb passes
  `policy_refusal` (`:1818`), an argv goes to `forward` (`:1948`) then `forwarder::plan`
  (`packages/session-host/rust/src/forwarder.rs:430`). The client builds a frame only for `routing::BUILT_FRAMES`
  (`apps/fgos/src/routing.rs:~697`); `questions *` and `session save|write` have their own client
  (`apps/fgos/src/wiring/questions.rs` `head_call`, the session client) and are listed in `OTHER_CLIENT_DOORS`
  (`routing.rs:~1556`).

## Per act

| Act | Argv (as the shaper types it) | Routed frame | Outcome | Verdict |
|---|---|---|---|---|
| a. record a question | `fgos questions ask --input -` (JSON on stdin; ref `discussion:<topic>#Q<n>`) | policy frame `questions ask` (row `head` line ~28, `node`) -> Node `runHeadRequest` case HEAD_QUESTIONS_ASK (`src/session-host/head-request.mjs:~775`) -> `fgos internal head-questions` (`apps/fgos/src/wiring/head_questions.rs`, asker from the envelope) | **Passes.** Done with `{id}`. The asker is `head:shaper-*`, persona `shaper`; a forged role or asker is ignored. Ref is checked against the shaper's own checkout (`run_verb` `head_request.rs:~4472`, `refcheck.rs:95`) so a discussion that exists only on its branch is found. Proofs: `apps/fgos/tests/questions_head.rs` `a_role_or_asker_forged_in_the_arguments_changes_nothing` (shaper ask), and the answer/ack test below; `head_request.rs` test ~3690 checks a branch-only ref reaches a forwarded `questions` verb from a worktree. | **delivered** |
| a2. answer its own question | `fgos questions answer <id> --option A` | policy frame `questions answer` | **Refused twice.** (1) Socket: `{result:"refused", code:"verb-not-granted", detail:"questions answer is not in the grant of head:shaper-x (shaper)"}` (read: `policy_refusal` `head_request.rs:1818-1834`, table row `head` `deny`, not overridden by `shaper`). (2) Even past the table, the use case refuses `answer-not-owner` (observed: `questions_head.rs` test `only_the_secretary_answers_...` asserts `shaper` -> exit 70, code `answer-not-owner`; rule `packages/questions/rust/src/usecase.rs:~381-405`: source `secretary` is honoured only for a caller holding `head:secretary-*`). Neither refusal names a missing grant the shaper could request. | **missing** |
| b. write its discussion file | file edit under `plans/discussions/<dir>/` inside its own linked worktree, then `fgos session save` | `session save` is `native` (row `shaper` line 74) -> `save_paths` `head_request.rs:1107` | **Passes.** `session save` commits exactly the named paths inside the grant `plans/discussions` (any depth), refuses a path outside it (`path-outside-grant`), the main checkout (`save-needs-linked-worktree`), a no-op (`save-nothing-to-commit`), a caller outside the gate tree (`caller-not-under-gate`). Proofs in `head_request.rs`: `head_save_commits_exactly_the_named_granted_paths_through_the_port_and_replies_the_commit`, `head_save_of_a_path_outside_the_grant_is_refused_and_commits_nothing`, `head_save_in_the_main_checkout_is_refused_...`, `head_save_that_changes_nothing_is_refused_...`, `head_save_from_a_process_outside_the_gate_tree_...`, `head_save_with_malformed_args_...` (all ran green). `session write` is not a shaper row: sent as a frame it is refused `verb-not-granted` / "session write is not in the grant of head:shaper-x (shaper)" (read, `:1818`); a shaper does not need it because the cage writes `plans/discussions` directly (read from the cage `writes`, not run live). | **delivered** (save); `session write` is not needed |
| c1. land its branch | `fgos land --branch discussion/<dir>` | frame `land` (row `shaper` line 75, `node`) -> `landVerb` (`src/session-host/head-request.mjs:320-365`); for a shaper: `discussionOfCaller` then `--branch <b> --footprint plans/discussions/<dir>` (`:339-345`) | **Passes.** The route sets the footprint itself (`--footprint` typed by the caller is `bad-args: --footprint is the host's to set`, `routing.rs:~955`); another branch is `land-branch-not-own`. Branch-only discussion is found at the branch tip (`src/session-host/head-plan.mjs:221` `branchTipDiscussionDirs`, `:260` `discussionOfHead`). Proofs: `test/session-host/head-request.test.mjs:708` (own branch + footprint), `:716` (other branch refused), `:725` (discussion only on its branch, and another shaper refused); `test/session-host/head-plan.test.mjs:162-190`. | **delivered** |
| c2. land from a worktree with untracked `.fgos/installation` | same | same, then host `land` | **Passes.** The land judges only what it writes, so an untracked main-checkout file no longer refuses (p-5nma4otpmf `done`, plan `261201-1240-land-judges-only-what-it-writes`: commit `9813649a03`, tests in `packages/supervision/rust/tests/land.rs`, `packages/git/rust/tests/land.rs`). The forwarded `supervisor raise` from a worktree carrying an untracked `.fgos/installation` is proved by `head_request.rs` `a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched` (line 3559). I did not run the full land (the gate runs the host); this is the existing owning proof, not a new reproduction. | **delivered** |
| d1. mail Miu | `fgos mailbox send --to head:secretary-<name> "<text>"` | forwarded argv, row `shaper` line 73 (`allow`, no `args` limit) -> `forward_exec` `head_request.rs:2006-2065` | **Passes at the table.** `--to head:secretary-*` and `head:supervisor-*` are allowed (the `lead`/`planner` rows are the ones limited, lines 46 and 62, `recipient-not-allowed` proved by `a_planner_mailing_a_head_outside_its_row_is_refused_recipient_not_allowed`). The mail runs as the head's bound CLI session; with none bound it is refused `caller-unknown: the envelope's head has no bound CLI session for its mailbox` (`head_request.rs:2051`, names the cause, not a missing grant). The 261130 live check proved the supervisor -> lead direction only; no live shaper -> Miu mail is recorded. | **delivered** (table and bind); live shaper mail **unproven** |
| d2. mail the supervisor | `fgos mailbox send --to head:supervisor-<name> "<text>"` | same | same as d1; `a_planner_mailing...` sends to `head:supervisor-x` and gets `done`, and the route depends on persona only through the row. | **delivered** (same caveat) |
| e. a refused door becomes visible | any of the above refused | none | **Missing.** Nothing raises an incident when a door refuses: `head_request.rs` has no call to `supervisor raise` (searched `raise`, `incident`, `coordination`). The refusal is returned to the shaper only. A shaper may raise by hand (`supervisor raise --kind coordination-help` is allowed, `forwarder.rs` test `a_planner_or_shaper_raises_only_a_help_event`), but nothing makes it do so, and it has no `supervisor queue` read. A question that cannot be recorded has no mail fallback to Miu. | **missing** |

## What is already delivered (subtract from phase 3)

- Own-branch land, footprint set by the route, `land-branch-not-own`, branch-only discussion (261130-0840 phase 4; closing report
  `plans/261130-0840-confined-heads-use-write-doors/reports/lead-261130-1410-closing.md`, criterion 5). Tests above (`head-request.test.mjs:708-740`).
- Shaper `session save` of `plans/discussions/**` (shaper row, `native`), with six `head_save_*` tests.
- Shaper `mailbox send` to any head, bound CLI caller, mailbox name bound through the socket (261130 phase 5; closing criterion 4;
  `apps/fgos/tests/mailbox_routes.rs`); `mailbox inbox` for every head.
- `questions ask|ack|cancel` for the shaper through the head-questions route, asker taken from the envelope (`questions_head.rs`, 13 tests).
- Untracked-main-file land refusal removed (p-5nma4otpmf done; 261201-1240).
- Row p-nnaksnxtwu (done): every head can `supervisor raise --kind coordination-help` and the refusal text names the verb.
- Row p-7voq66pfrn (done): not a shaper matter (planner/secretary creation of a discussion).

## Missing, in order, with the files each needs

1. **Shaper answers a question of its own discussion** (row p-6ock5utzfd, Done-when 2).
   - `packages/session-host/contracts/head-permissions.v1.json`: a `shaper` row `questions answer`, `allow`, `node` (replaces the inherited `deny`).
   - `packages/session-host/rust/tests/permissions.rs`, `packages/session-host/rust/tests/forwarder.rs`: the row.
   - `apps/fgos/tests/questions_head.rs`: shaper answers own, foreign ref refused (this test currently asserts the shaper is refused; it changes).
   - **Outside phase 3's footprint:** `packages/questions/rust/src/usecase.rs` (`answer`, line ~381: `source: secretary` is honoured only for a `head:secretary-*` role, so a shaper still gets `answer-not-owner`; it needs a rule for a shaper whose question's asker is itself, and its `ref` names its own discussion) and `apps/fgos/src/wiring/head_questions.rs` (`verb_of`, hard-codes `source: "secretary"` for every answer; the caller's persona must reach the use case). `refcheck.rs` (in footprint) only checks that a ref exists, it has no caller, so the own-discussion binding cannot live there as phase 3 writes it. Widen with `fgos supervisor widen 261208-1813-no-waiting-on-people --phase 3 --path packages/questions/rust/src/usecase.rs --path apps/fgos/src/wiring/head_questions.rs --criterion 3`.
2. **A refused door raises one visible incident** (`supervisor raise --kind coordination-help`, reason `<door>: <refusal>`), deduplicated by event id.
   - `packages/run-supervisor/rust/src/head_request.rs` (in the outcome of `forward`, `ask_owner`/`file_question`, `route_request`, and `save_paths`, one place after the outcome is `Refused`, run `supervisor raise` through `run_verb`) and `packages/run-supervisor/rust/tests/head_request.rs`. In footprint. Note the `head` base allows `supervisor raise` only with `--kind coordination-help`; the call runs from the supervisor as the host, so the head's own table does not constrain it, but the event subject must be the shaper's role (check `packages/supervision/rust/src/queue.rs:230` `raise` input shape; `packages/supervision` is outside phase 3's footprint but only read).
3. **Question fallback to Miu by mail**, recorded by her in the five-part form: a skill rule and a test.
   - `core/skills/fgos-shaping/SKILL.md` (and the generated `plugins/fgOS/skills/fgos-shaping/SKILL.md`); the mail transport already works (act d). No Rust file is needed if the fallback is a shaper procedure; if the supervisor must do it automatically, `head_request.rs` again.
4. **One end-to-end test from a confined shaper** walking record question, land own branch, mail Miu and the supervisor: `packages/run-supervisor/rust/tests/head_request.rs` (the helper `serve_config` with `persona = "shaper"` at lines 618, 3841 and 5589 exists; the `host` stand-in script already forwards `land` and `mailbox` argv). In footprint.
5. **Name the missing grant in a refusal.** `verb-not-granted` text is `<verb> is not in the grant of <role> (<persona>)` (`head_request.rs:1830`); it names the verb and persona, not the row to add. If criterion wording requires "the missing grant", extend `policy_refusal` text only. In footprint.

Acts a, b, c, d need no code change. If a stricter owner read says criterion 3 needs only the end-to-end test and the incident
(not item 1), phase 3 shrinks to items 2, 4 and the skill line; the answer row is Done-when 2 of p-6ock5utzfd, so it stays.

## Caveats

- The exact refusal strings for a2 and `session write` are read from `head_request.rs:1818-1834`; they were not captured from a run.
- A question asked from a linked worktree: `head-questions` opens the store of the clone `envelope.cwd` is in
  (`apps/fgos/src/wiring/identity_log.rs:58-95`); no existing shaper test asks from a linked worktree, so p-a6uqmeqbvs's
  "cause not yet measured" (a shaper whose ask fails live) is **not reproduced** by the harness: every shaper ask in it passes.
  The live failure the owner saw (2026-11-30, before the 261130 plan landed or before the shaper was rotated onto the
  activated release) may be the stale-release case named in the 261130 closing ("heads that started before activation ... mailbox
  name unbound, `unknown-name`"). This needs one live probe from a confined shaper after rotation; it is not run here (machine load ~25).
- The worktree carries other agents' uncommitted edits (phase 1 files and `.cargo/config.toml`); only this report is committed.
