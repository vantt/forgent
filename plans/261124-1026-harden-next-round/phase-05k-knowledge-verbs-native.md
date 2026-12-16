# Phase 5k: Knowledge verbs native; report verbs settled

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (knowledge). Size: 1.5 agent session(s). Depends on: 5i, 5j. Wave 31.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `knowledge`, `topic`, `doc` (rest), `decision-index`, `docs-index`, `context-render`.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §8 Q1
- reports/phase-00-inventory-t7-work-state.md §2 topic row
- the 5j crate module

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos/src/wiring/knowledge.rs`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/main.rs`
- `packages/documentation/rust/src/knowledge/`
- `src/state/knowledge-registry.mjs`
- `src/report/`
- `scripts/knowledge-bootstrap.mjs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/report/`
- `test/state/`
- `test/cli/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5k.md`
- `packages/host-runtime/contracts/command-manifest.json`

## Steps

1. Wire `knowledge`, `topic`, `doc reserve|register`, `docs-index` natively over the 5j module; `decision-index` reads committed decision-history rows only (D-R16); `context-render` follows Q-B; `report` and `rollup` were deleted in 5h/5i.
2. Delete `knowledge-registry.mjs`, `src/report/**` that is left and `scripts/knowledge-bootstrap.mjs` (`topic rename` has no other caller; confirm with `rg`).
3. Move tests to Rust; one `changelog.d/261214-2000-harden-<phase>.md` fragment.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-documentation -p fgos`
- `npm test`

## Done ahead on `plan/harden-next-round-side` (2026-12-15)

- The 5j writer writes through the Event Store: `apps/fgos/src/wiring/knowledge.rs` implements `KnowledgeLog` over the
  clone's `project` stream (legacy history, then the sequence; append after the cover it read, judged again from a
  fresh read when the stream moved) and `RequestItems` as the `work.add` ids of the same stream. The append door is
  `EventStoreClone::append_after` (`event_store_clone.rs`), which `append_after_read` now calls too.
- The path resolver is ported: `packages/documentation/rust/src/knowledge/resolve.rs` (`resolve_doc_path`), with
  `View::slot_doc` as the one slot rule the fold and `doc promote` share;
  `packages/documentation/contracts/knowledge-resolver-vectors.v1.json` records the 17 calls of the Node resolver test.
- Native: `topic register|rename`, `doc reserve|register|promote|supersede|retire`, `knowledge attest|handoff`
  (operation `knowledge.write`, catalog entry, `native_subcommands` and flag lists in `command-routes.json`; `topic` and
  `knowledge` are partial verbs in `PARTIAL_VERB_OPERATIONS`, the `doc` lifecycle subs are told from `locate|index` in
  `native_operation_id`). `packages/documentation/contracts/knowledge-verbs-vectors.v1.json` records 3 scenarios (70
  calls) from the Node CLI; `apps/fgos/tests/knowledge_verbs.rs` replays them as a process over a real repository and
  store. Two answers changed on purpose (changelog): a write answers the stored event and the knowledge view, and a
  non-JSON `--locate-file` names the host parser's error.
- Deleted the Node arms (`bin/fgos.mjs` keeps only the no-sub and unknown-sub refusals and `knowledge status`), its
  imports and `existsAtHead`; retired `test/cli/knowledge-verbs.test.mjs`, `test/cli/knowledge-attest-gate.test.mjs`
  (owned now by `apps/fgos/tests/knowledge_verbs.rs`), `scripts/knowledge-canary.mjs` and its test (the same flow:
  register, commit, attest, promote). `test/skills/fgos-coding-knowledge.test.mjs` calls the host through
  `spawnFgos` and is the wiring proof that the Node work view reads what the host wrote.
- Outside the footprint: `apps/fgos/src/{routing,cli_projector}.rs`, `wiring/{event_store_clone,doc_locate}.rs`,
  `packages/host-runtime/rust/src/catalog.rs`, the contract's owning-proof line in
  `docs/platform/work-state/contracts/knowledge-registry.md`, `test/skills/`, `scripts/knowledge-canary.mjs`.
- Verify: `cargo test -p fgos-documentation -p fgos-host-runtime` green; `cargo test -p fgos --test knowledge_verbs`
  1/1 (70 calls); `cargo test -p fgos --bin fgos` 777/779 (`mailbox_body` read-from-mirror passes alone, a load flake;
  `session_rotation_hook` hand-opened rules reads the checkout's own `.fgos`, red before this change too); clippy
  `-D warnings` clean; run-one of the skill, routes, manifest, architecture, knowledge registry/lint/resolver tests
  green except `test/rust-host/help-routes.test.mjs`, which needs a release host this worktree has not produced;
  census 0 undeclared; authority check 0 new; doc-health 0 findings.

**Remaining after 5i:** `knowledge status` (its lints read `view.outcomes`), `docs-index` (reads `view.outcomes`),
`decision-index` (Work decisions, D-R16) and `context-render` (Work items and decisions, Q-B) read the Work view, so they
move when 5h/5i retire it; then delete `src/state/knowledge-registry.mjs`, the rest of `src/report/` (with
`knowledge-resolver.mjs` and its test, which the Rust resolver vectors replace), `scripts/knowledge-bootstrap.mjs`, and
the knowledge writers in `src/state/store.mjs` (`registerTopicStore` … `handoffCaptureStore`, `appendKnowledgeEvent`;
their remaining callers are the bootstrap script and the registry/lint tests). After 5g, `knowledge handoff --request`
names a backlog row: switch `RequestItems` from `work.add` ids to row ids. Then mark 5k done.

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
