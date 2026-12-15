# Phase 4: `fgos gate` verb wiring, the `work:` ref, `risk`, and the Node adapter

The door's ops become the native verb `fgos gate <check|ask|grant|require|show|risk>`, its ports are wired to the
Event Store and the questions door, and Node gets one adapter. After this phase every later caller has its door.

## Inputs (read first)

- `apps/fgos/src/wiring/questions.rs` (how the questions ports are wired: `StoreLogDoor` from
  `apps/fgos/src/wiring/identity_log.rs`, the caller from Identity, `Facts`) and `apps/fgos/src/wiring/human_gate.rs`
  (phase 2).
- `packages/questions/rust/src/refcheck.rs` (`parse`, `check`, the `case:` and head-window forms and their tests).
- `packages/write-scope` (its public matcher; `globsMeet`, `matchesIncludingStore` in the Node addon name the same
  functions) and `packages/config/rust` (`fgos_config::machine::project_snapshot`).
- `src/native/host-bin.mjs` `invokeHost` (the one Node transport to native verbs) and `src/holder-lock/hot-guard.mjs`
  (`exec-under-hot-lock`).
- `test/node-files-baseline.txt` header (a new line needs `# reason:`).

## Footprint

Create: `packages/human-gate/rust/src/risk.rs`, `packages/human-gate/rust/tests/risk.rs`,
`apps/fgos/tests/human_gate_verb.rs`, `src/native/human-gate-door.mjs`.
Modify: `packages/human-gate/rust/src/lib.rs`, `packages/human-gate/rust/Cargo.toml` (`fgos-write-scope`),
`packages/questions/rust/src/refcheck.rs`, `apps/fgos/Cargo.toml`, `apps/fgos/src/main.rs`,
`apps/fgos/src/wiring/human_gate.rs`, `src/cli/command-registry.mjs`, `command-routes.json` and
`command-manifest.json` (regenerated), `test/node-files-baseline.txt`, `Cargo.lock`.

## Requirements

1. **`work:` ref form** in `refcheck.rs`: `work:<id>[#<gate>]`, the id and gate each one path segment; accepted on
   form, existence checked by the door that asks (the gate wiring reads the Work view before asking). Inline tests.
2. **`risk`** (`risk.rs`): `risk_of(paths, classes) -> {riskClass: high|medium|low, matched: [{class, path}],
   ironLaw: bool}`; `classes` is the `riskPaths.classes` list of the effective config (empty when the section is
   absent: phase 7 adds it). Pattern matching through `fgos-write-scope` only; `frame.rs` switches to it too.
3. **Verb** `fgos gate`:
   - `check` (phase 2) unchanged in output; it now builds its subject through `subject.rs` and records
     `human-gate.auto` on `auto` (through `ops::decide`).
   - `ask --subject <file|-> --input <file|->`: the subject JSON and a questions `ask --input` JSON (the five
     parts); the wiring checks the `work:` item exists, then calls `ops::ask`; prints `askId` and a one-line
     instruction naming the three channels (dashboard URL from the gateway config when one is set).
   - `grant (--ask <q-id> | --subject <file|->) [--option <label>] [--source gateway:<caller>]`: `ops::grant`;
     refusals from the questions door pass through by name. `--source` accepts only a `gateway:` value (the
     dashboard's Work answer, through `fgos answer --approve --source`, phase 8) and is recorded as the answer's
     `via`; any other value is refused `source-not-allowed` before anything is written, because a `secretary` or
     `shaper` answer would be recorded but could never be a grant.
   - `require --subject <file|->`: `ops::require`; exit 0 with the grant, or the refusal (exit category `conflict`
     for `consent-*` and `grant-outside-frame`).
   - `show [--work <id> | --case <run>] [--pending] --json`: the projection; display only.
   - `risk --paths <file|->`: `risk_of` over the effective config.
   Registry entry `gate` gains the five subcommands and their flags; regenerate routes and manifest; the route
   marks `ask`, `grant` and the `check` auto record as store writes (`mutates_store`).
4. **Node adapter** `src/native/human-gate-door.mjs` (about 40 lines): `gateDecide`, `gateAsk`, `gateGrant`,
   `gateRequire`, `gateShow`, `gateRisk`, each one `invokeHost(['gate', sub, ...], { input, dir })` returning the
   envelope's `data` or throwing a `StoreError` carrying the door's refusal code. It is the only Node importer of
   `fgos gate`. Add it to `test/node-files-baseline.txt` with `# reason: the one Node adapter to the human-gate door until plan 261124-1026 moves its callers to Rust`.
   Every caller calls it before taking the Work state lock (the hot guard refuses a spawn under it).

## Steps

1. `refcheck.rs` form and tests.
2. `risk.rs` with `tests/risk.rs`; `frame.rs` onto the same matcher (`tests/frame.rs` stays green).
3. Wiring of the five subcommands with the real adapters; registry, annotation, regenerate.
4. `apps/fgos/tests/human_gate_verb.rs`: end to end on a temporary repository with a real store: `ask` then `show
   --pending`; `grant` from a caller whose ancestry has an agent CLI refuses `answer-not-owner` and writes nothing;
   from a plain process it grants and `require` passes; `risk` over a config with two classes. Callers are real processes, no
   test seam: the owner runs as an orphaned background subshell and the agent through a copy of `/bin/sh` named
   `claude` (`fgos_process::test_support::install_executable`), exactly as `recover_as_owner` and
   `recover_under_agent` do in `apps/fgos/tests/git_recover_confirm_dead.rs`.
5. The Node adapter and its baseline line.

## Tests

New owning proofs: `tests/risk.rs` (class precedence high over medium over low, `ironLaw` flag, empty table);
`apps/fgos/tests/human_gate_verb.rs` (the verb over the real store, the owner check passed through). The adapter
has no test of its own: its callers' tests in phases 6, 8 and 9 are its wiring proofs (one proof per boundary).

## Verify

```bash
cargo test -p fgos-human-gate
cargo test -p fgos-questions
cargo test -p fgos --test human_gate_verb --test questions_verb
cargo clippy -p fgos-human-gate -p fgos-questions -p fgos -- -D warnings
node scripts/export-command-selectors.mjs --check
node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs test/cli/command-registry.test.mjs test/architecture.test.mjs
npm run fgos:dev -- gate show --pending --json
```

Pass: green; the last command answers an empty pending list in this checkout.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| A `work:` question asked by hand names an item that does not exist | L x L | Only the gate wiring asks with `work:` refs, after its own existence check; the questions spec (phase 12) says so |
| Spawn cost of `invokeHost` on hot paths | L x M | Callers are the guarded steps (advance, materialize, admission, approve), not loops; measured in phase 13 |

## Rollback

`git revert` of the phase commit. Questions asked with `work:` refs stay in the store as ordinary questions.

## Deviations (implementation, 2026-12-14)

- The verb runs as two operations, `gate.read` (`show`, `require`, `risk`) and `gate.write` (`check`, `ask`,
  `grant`), replacing `gate.check`, as `questions.read`/`questions.write` do; the route keeps `gate.read` and the
  projector picks the operation by sub-command.
- `LevelPolicy` carries the `riskPaths` classes (`risk_of` over the subject's writes and deletes); the effective
  config already admits an unknown `riskPaths` section, so `risk` reads it before phase 7 adds the schema.
- `check` records `human-gate.auto` through `ops::decide`; when the clone has no store (or Identity names no caller)
  the answer stands, `recorded: false` is set, and a warning names why. A write whose caller Identity cannot name
  writes nothing (no placeholder writer).
- `grant --source` other than `gateway:<caller>` is refused `source-not-allowed` (added to `refusals.v1.json`).
- The Node adapter does not import the kernel modules `src/cli/exit-codes.mjs` and `src/util/store-error.mjs` (an
  `infra -> kernel` edge breaks order-downward): it throws an error carrying `code` and `category`, the category read
  from the door's own `refusals.v1.json` (listed in `package.json` `files`); `categoryOf` and the CLI read `category`.
- `refcheck.rs` accepts `work:<id>[#<gate>]` on form only; the gate wiring checks the item in the Work view before
  `ask` and `grant --subject` (`work-item-unknown`).
- Verify: `cargo test -p fgos-human-gate -p fgos-questions`, `-p fgos --test human_gate_verb --test questions_verb
  --test cli_tests`, `-p fgos-host-runtime --lib catalog`, clippy of the four crates with `-D warnings`,
  `export-command-selectors.mjs --check`, the three Node test files (109 pass after staging the adapter) all green;
  `npm run fgos:dev -- gate show --pending --json` answers `{"subjects": []}`. `fgos authority check --diff
  74d843425c` reports no new finding from this phase (the remaining ones are recorded in plan.md, Owner questions).
