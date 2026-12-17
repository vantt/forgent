# Refresh facts: coach plan against origin/main a47fadb46f

Planner refresh of 2026-12-18. The plan was written on 2026-11-22 against `c4ce42b06d`. Every claim of the old six
phases was checked against `a47fadb46fd6acf506434e7136436da40b3a6404`. This report keeps what changed and why each
phase was rewritten. The plan itself carries only the current design.

## What was delivered or retired

Nothing of the coach was built. `git log -S` on `coach-due`, `private-detail`, `owner-reaction`, `detail_ref` and
`fgos.coach` finds only the discussion and planning commits (`8e66d4ec25`, `0415a2f356`). No phase is delivered and none
is obsolete. Every phase needed a rewrite because the files and doors it named moved.

## Facts that changed the plan

| Old claim | Current code (base a47fadb46f) | Effect on the plan |
|---|---|---|
| Head grants in `src/session-host/head-grants.mjs` and `head-request.mjs` | Deleted. The grant and verb table is `packages/session-host/contracts/head-permissions.v1.json`, compiled into `packages/session-host/rust/src/permissions.rs`; personas `head`, `lead`, `planner`, `shaper`, `supervisor`, `secretary`; a persona also needs `core/agents/<persona>.yaml` (`persona-not-found` otherwise) | Phase 2 adds a `coach` persona as data plus its owning test `packages/session-host/rust/tests/permissions.rs` |
| Coach records `fgos.coach.proposal` through `metrics record` | From a head, `metrics record` is a supervisor-only frame limited to `fgos.coordination.*` (`packages/run-supervisor/rust/src/head_relay.rs`, `COORDINATION_KIND_PREFIX`) | Dropped the new kind. The coach-outcomes view reads records that already exist: `fgos.question.asked` with `fgos.question.asker.persona` = `coach`, and `fgos.friction.resolved` with producer `coach` and reason `filed:<id>`. No head-relay change |
| `coach-due` settles friction with `without ... on fgos.friction.class` | `Without.on` is a subject kind (`exec.rs` `names.subject_kind`), not an attribute, and the legacy shard `.fgos/observe/friction/` is read only by `friction.rs`. Settle-by-signature cannot be expressed in a definition | Old risk 1 is confirmed. Phase 1 serves the existing projection (`UnsettledSource`, `packages/observe/rust/src/friction.rs:1309`, today private to `rank`) as a registered record source of a derived kind |
| View version in a `"version"` field | `Definition` is `deny_unknown_fields` (`packages/observe/rust/src/definition/mod.rs`) | The version goes in the name: `friction-hot.v1` |
| Coach views under `core/coach/definitions/` | Owner-local declarations and definitions live under `<area>/observe/` (`core/**/observe/kinds/*.json` is loaded from the release payload; `domains/coding/observe/definitions/`) | Views move to `core/coach/observe/definitions/` |
| U9 returns `unmeasured` until `fgos.question.*` exists | `packages/questions/rust/observe-kinds.json` declares and the question source serves `fgos.question.asked`, `answered`, `defaulted` | U9 and U11 are measurable now |
| Needles from `.fgos/instructions/effective/repo.json` | The file is `.fgos/instructions/effective/rules.json` (`rules[].id`) | Phase 5 reads `rules.json` |
| Private store needed because friction detail is tracked | `.fgos/observe/records/` is git-ignored in this repository since `bae4580199` (2026-12-03), and friction detail is redacted for declared secrets and credential words (`redact_detail`). No code adds that ignore line to another project's `.gitignore` | The store is still needed: for every other project (mission #1) and for the owner's own words, which redaction does not cover. Its reason is restated in phase 3 |
| Coach head reads transcripts and memory, writes drafts to `.fgos/observe/private/coach/` | Confinement masks `~/.fgos/private` and every other private home (where Claude transcripts and auto-memory live) and keeps the state root read-only (`docs/platform/agent-confinement/spec.md` §9.3 and the masked-roots list) | Old risk 2 is confirmed by the spec. Phase 5's text curation waits on owner question Q1 |
| Hook rows in `src/setup/agent-hooks.mjs`, a project gets them on `fgos setup` | Deleted 2026-11-24. One Rust hook table `packages/distribution/rust/src/agent_hooks.rs` plus `packages/distribution/contracts/agent-hooks.v1.json`; `fgos setup` is retired and rows are installed through `fgos doctor --fix` | Phase 6 rewritten. Model: the native `decision-question` hook kind (`febe22b011`) |
| Flag rows in `src/cli/command-registry.mjs`, drift test `test/cli/subcommand-flag-drift.test.mjs` | Both gone. Flags live in `packages/host-runtime/contracts/command-manifest.json` and `command-routes.json` | Phases 3 and 6 write those two |
| `CHANGELOG.md` `## [Unreleased]` | One fragment per change under `changelog.d/` | Phase 7 writes a fragment |
| New test file per phase (`cargo test --test coach_views`) | Crates use `autotests = false`, every test file is a module of `tests/all.rs`, and `test/scripts/rust-test-targets.test.mjs` fails a file that is in neither place | `tests/all.rs` is a hot file: one writer per wave. Phase 3 keeps its proofs inline in `private_detail.rs` |
| Hook table documented in `docs/platform/agent-mailbox/spec.md` | Hook rows are documented in `docs/platform/packaging-distribution/spec.md` (door `agent-hook-table`) | Phase 6 edits that spec |
| Supervisor skill starts heads for settled discussions | The keeper starts planners and leads from scheduling records (supervision spec §1.2, decisions of 2026-12-08 and 2026-12-17). The supervisor skill still starts heads on events (`question-answered` successors) | Kept the coach start as a supervisor event action, the smallest door that exists. A keeper source is listed under Ideas |
| Footprint overlaps with heads-stable and owner-communication | Both plans are `done` | `blockedBy` now names `261125-1125-orchestration-skeleton-players` (owner order: this plan runs after it; it shares the supervision spec, routing, the command contracts and the doctor registry) |

## Other findings

- Backlog row `p-kmavlfevvu` reads `status: done`, stage `execute`, although nothing of it was built. The supervisor
  or secretary should check the row before admission: a done row may hold this plan at the ceiling check.
- The row's note of 2026-11-26 (owner round 10 of `ds-jxoz3h2qgk-when-to-ask`) adds owner-answer precedents to the
  coach's inputs. `fgos questions --answered --json` already serves them, so phase 2 reads it with no new view.
- `core/skills/_shared/friction-capture.md` and `core/instructions/record-friction-and-metrics.md` say friction
  records "sit in a git-tracked path". That is no longer true in this repository and may be true elsewhere. Phase 7
  corrects both lines when it names the private flag.
- `coach-due` as first written would raise again right after a run, because the signatures a run raised stay
  unsettled until their rows are filed. Phase 1 adds `coach.minGapHours` to stop that loop.

## Phase disposition

| Old phase | New phase | Disposition |
|---|---|---|
| 1 Coach head, grant and start | 1 (trigger and unsettled source) and 2 (persona, grant, skill) | Rewritten and split: the trigger needs Observe code that conflicts with phase 3's files, the head needs only data and skill text |
| 2 Coach views | 4 | Rewritten (paths, version-in-name, U9/U11 sources) |
| 3 Private detail store | 3 | Rewritten (reason restated, boolean flag over the existing detail inputs, manifest files, inline proofs) |
| 4 Transcript and memory curation | 5 | Rewritten; text curation waits on Q1 |
| 5 Owner-reaction hook | 6 | Rewritten (Rust hook table, doctor fix, socket path inside a confined head) |
| 6 Integrate, docs and gate | 7 | Rewritten (changelog fragment, friction-capture correction, release check) |
