# Phase 5b: Gateway and herdr dashboard off the Work verbs

Parked: the gate door plan rewrites the same gateway endpoints (its phases 5, 11); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (Rust callers). Size: 1 agent session(s). Depends on: 0. Wave 3.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §4 T7A-2
- reports/phase-00-inventory-t7-runner.md §1 Rust callers
- apps/fgos-gateway/src/{mcp,gateway}.rs
- packages/herdr-fgos-common/rust/src/fgos.rs:417-443

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos-gateway/`
- `packages/herdr-fgos-common/rust/src/fgos.rs`
- `herdr-dashboard/`
- `changelog.d/261214-2000-harden-5b.md`
- `docs/platform/herdr-web-dashboard/spec.md`
- `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`
- `docs/platform/herdr-web-dashboard/contracts/gateway-readiness.md`

## Steps

1. Rebind the read endpoints whose job a native verb does (`list`/`show`/`ready`/`graph`/`triage`/`rollup` → `backlog show|query`) and delete the runner endpoints (`take`/`return`/`reject`, `runner/tick`) (D-R12).
2. Delete the MCP `ask_work`/`answer_work` bindings outright, never rebinding them to `questions` (an owner answer is consent; the gateway exposes `questions answer` only over REST with `--source`, `gateway.rs:1007-1010`); a test asserts the MCP tool list holds no question answer. The REST `answer` stays on the Work path until 5h, then moves to `questions` (REST only). `approve_work` goes in 5f.
3. Rebind the herdr merge list and dashboard calls the same way; update their tests; one `changelog.d/261214-2000-harden-<phase>.md` fragment naming each rebound or deleted endpoint and its new response shape.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test --manifest-path apps/fgos-gateway/Cargo.toml`
- `cargo test --manifest-path herdr-dashboard/Cargo.toml`
- `cargo test -p herdr-fgos-common`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.

## Close (2026-12-15)

Status: done. The blocked question (`reports/phase-05b-blocked.md`) was **decided A (owner, 2026-12-15, chat)**: retire
the Work panels and screens, keep the question screens.

- Session 1 (`3e784ff4b7`): runner endpoints and MCP question answer deleted; ready, rollup and graph read the item record.
- Decision A: gateway `GET /v1/work`, `GET /v1/work/{id}`, `GET /v1/work/{id}/docs`, `GET /v1/state/digest` and the
  MCP `list_work`/`get_work` functions deleted (with the now unused query extractor); the web taskboard and task-detail
  screens, `lib/status.ts`, `api/poll.ts` and the client's `listWork`, `getWork`, `getWorkDocs`, `stateDigest` deleted;
  the web app opens on "questions needing answer" and signs in with `GET /v1/questions`. The herdr TUI dashboard keeps
  one NEED ANSWER box fed by `fgos questions list --json` (`QuestionSource` port in herdr-fgos-common); its Work panels,
  tabs, detail modal, pane scanning and every launcher (pick, Discover, auto-discover, auto-merge, retrospective,
  cleanup) are deleted. `POST /work`, `PATCH /work/{id}`, move, ask, answer and approve stay for 5f–5h.
- Retired tests and their owners: gateway `get_work_docs_*` (5) and `a_malformed_query_string_*` (behaviour removed);
  `a_dash_prefixed_id_*` now runs on `/v1/rollup/--force`; MCP tests that called `get_work`/`list_work` call `rollup`
  and `ready_work` (same behaviours). Web: `Taskboard.test.tsx`, `TaskDetail.test.tsx`, the client's `GET /work`,
  `/state/digest` and `pollStateDigest` cases (behaviour removed); NeedsAnswer's "Open" navigation (removed); App sign-in
  tests wait for the questions screen. herdr: `parse_need_answer_reads_id_headline_and_state_of_each_store_question_in_order`
  owns the need-answer parse, `a_failed_poll_keeps_the_rows_and_records_the_error`, `need_answer_scroll_clamps_at_both_ends`,
  `need_answer_box_renders_each_question_with_its_state_tag` and `the_poll_tick_refreshes_the_question_source` own what
  their predecessors kept; every other triage/doing/after-deliver/merge-list, tab, filter, modal, launcher, pane-scan and
  pick test is behaviour removed.
- Verify: `cargo test` gateway 99, herdr-dashboard 9, herdr-fgos-common 16, all green; clippy adds no warning (gateway
  keeps its pre-existing `rmcp` deprecation and `unnecessary_map_or` warnings); web `tsc -b` and `vitest run` (22) green
  on a scratch copy with fresh dependencies; `authority check --diff b7c0fa4f77` 0 new; `authority render --check` no
  drift after the `herdr-transport` row was reworded.
- Outside the listed footprint: `packages/component-authority/model/components.yaml` (`herdr-transport` wording) and its
  renders (`docs/platform/architecture-map.md`, `component-boundary.md`, `system-overview/spec.md`), `docs/platform/README.md`
  line for `herdr-transport`, `packages/herdr-fgos-common/rust/src/ports.rs` (the port shrank), `herdr-dashboard/herdr-plugin.toml`
  (description), `herdr-dashboard/Cargo.lock` (an upstream dependency the build now needs).
- Left for a follow-up (not removed here, reported): `herdrOrchestrator` settings (`OrchestratorSettings`,
  `read_settings` in `packages/herdr-fgos-common/rust/src/settings.rs`, the key in `core/config-standard` and
  `core/config-schema`) have no reader now that the launchers are gone; prose that still describes the removed herdr
  panels: `docs/reading-map.md`, `docs/platform/{system-overview,terminal-control,config}/spec.md`,
  `docs/platform/architecture-map.md` (prose), `docs/explanation/herdr-orchestrator-terminology-boundary.md` and several
  `docs/knowledge/` units about the herdr panels.
