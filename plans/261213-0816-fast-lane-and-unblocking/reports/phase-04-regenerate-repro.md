# Phase 4 Regenerate Chain Reproduction and Root-Cause Report

Covers Step 1 and Step 2 of `plans/261213-0816-fast-lane-and-unblocking/phase-04-worker-regenerate-and-footprint.md` and row `p-yncm5wec4t`.

## Configured chain (`land.regenerate.run`)

From `/home/vantt/projects/forgent/.fgos/config.yaml:378`:

```text
cargo fmt --all && npm run build:skills && node scripts/export-command-selectors.mjs && node scripts/git-one-door-scan.mjs --root . --write-census && fgos authority render
```

## Before: Refusals reproduced on linked worktree (inside confined seat and in fresh temp linked worktree)

| # | Command | Observed refusal / exit | Line & code | Owning door |
|---|---|---|---|---|
| 1 | `cargo fmt --all` | Allowed by `Bash(cargo:*)` (`core/config-standard/runner.yaml:37`). `cargo fmt --all --check` runs cleanly in seat (exit 0 when formatted; exit 1 with diff when unformatted). | - | `core/config-standard/runner.yaml:37` |
| 2a | `npm run build:skills` (agent permission) | Refused in Claude Code write seat before execution: `--allowedTools` only lists `Bash(cargo:*),Bash(node:*),Bash(npm test:*)`, which does not match `npm run build:skills` (nor the compound `a && b && ...` chain). | `core/config-standard/runner.yaml:37`; `packages/execution/engine/src/confinement/policy/regenerate.rs` | Confinement policy (`allow_regenerate_chain_in_args`) |
| 2b | `npm run build:skills` (`rule-owner-unknown`, both inside seat and in fresh linked worktree `p-yncm5wec4t`) | Exits 1 at `src/setup/instruction-projections.mjs:198` (`compileRuleSet`) with `InstructionProjectionError`, `code: 'CONTEXT_ENGINE_REFUSED'`, 4 `rule-owner-unknown` refusals (`rules: 0`): `components/packaging-distribution`, `domains/coding`, `domains/council`, `domains/marketing` ("is not a component/domain of the authority model"). Same refusal blocks every `git commit` staging `core/instructions/*.md` from a linked worktree via `.githooks/pre-commit:678-730` (`contextEngineRefusal`). | `apps/fgos/src/wiring/authority_model_dir.rs:22` -> `apps/fgos/src/wiring/context_engine/owners.rs:19` -> `packages/agent-context-engine/rust/src/store.rs:196` & `check.rs:39` | `apps/fgos/src/wiring/authority_model_dir.rs` (**outside Phase 4 write scope**) |
| 3 | `node scripts/export-command-selectors.mjs` | Allowed by `Bash(node:*)`. `node scripts/export-command-selectors.mjs --check` exits 0 in confined seat. | - | `core/config-standard/runner.yaml:37` |
| 4 | `node scripts/git-one-door-scan.mjs --root . --write-census` | Allowed by `Bash(node:*)`. Note: script calls `ensureAddonForScript()` (`scripts/lib/git-addon-stage.mjs:255`), which creates `.fgos/runtime/git-addon/<hash>/` in the linked worktree (and runs `cargo build --locked -p fgos-node-addon` when sources differ from staged digest). When `seatTarget` is `false` or target is unwritable, `isTargetUnwritable` (`scripts/lib/git-addon-stage.mjs:263`) refuses with `The staged addon for this checkout is missing or stale`. | `scripts/lib/git-addon-stage.mjs:255-270` | Seat target / git-addon stager |
| 5a | `fgos authority render` (agent permission & host binary) | Refused in Claude Code write seat before execution: `fgos` is not in `Bash(cargo:*),Bash(node:*),Bash(npm test:*)`. When `runner.confinement.seatTarget` is `false`, `FGOS_HOST_BIN` (`seat-host-binary`) is also unbound unless `regenerateChain` binds it. | `core/config-standard/runner.yaml:37`; `packages/execution/engine/src/confinement/policy/resolver.rs` | Confinement policy (`regenerateChain`) |
| 5b | `fgos authority render --check` (missing model path in linked worktree) | Exits 1 with: `fgos: using project /home/vantt/projects/forgent` / `fgos: error: invocation failed: provider failed: model file missing: /home/vantt/projects/forgent/.fgos/authority/model/layers.yaml`. | `apps/fgos/src/wiring/authority_model_dir.rs:22` -> `apps/fgos/src/wiring/authority.rs:680` | `apps/fgos/src/wiring/authority_model_dir.rs` (**outside Phase 4 write scope**) |

### Exact observed outputs (before fix)

1. `npm run build:skills` in linked worktree `/home/vantt/projects/forgent-worktrees/261213-0816-fast-lane-and-unblocking-p04`:

```text
InstructionProjectionError: The rule units are refused: rule-owner-unknown in components/packaging-distribution: the component directory "packaging-distribution" is not a component of the authority model; rule-owner-unknown in domains/coding: the domain directory "coding" is not a domain of the authority model; rule-owner-unknown in domains/council: the domain directory "council" is not a domain of the authority model; rule-owner-unknown in domains/marketing: the domain directory "marketing" is not a domain of the authority model
    at contextEngineError (file:///.../src/setup/instruction-projections.mjs:139:24)
    at compileRuleSet (file:///.../src/setup/instruction-projections.mjs:198:11)
```

2. `.githooks/pre-commit` check command (`fgos internal context-engine check --protocol 1 --paths core/instructions/definition-of-done.md`):

```text
fgos: using project /home/vantt/projects/forgent
 FGOS-CONTEXT-ENGINE {"v":1,"protocol":1,"op":"check","result":{"ok":false,"refusals":[{"code":"rule-owner-unknown","category":"validation","phase":"write","ids":[],"source":"components/packaging-distribution","message":"the component directory \"packaging-distribution\" is not a component of the authority model"},{"code":"rule-owner-unknown","category":"validation","phase":"write","ids":[],"source":"domains/coding","message":"the domain directory \"coding\" is not a domain of the authority model"},{"code":"rule-owner-unknown","category":"validation","phase":"write","ids":[],"source":"domains/council","message":"the domain directory \"council\" is not a domain of the authority model"},{"code":"rule-owner-unknown","category":"validation","phase":"write","ids":[],"source":"domains/marketing","message":"the domain directory \"marketing\" is not a domain of the authority model"}],"rules":0}}
exit:1
```

3. `fgos authority render --check`:

```text
fgos: using project /home/vantt/projects/forgent
fgos: error: invocation failed: provider failed: model file missing: /home/vantt/projects/forgent/.fgos/authority/model/layers.yaml
exit:1
```

4. `fgos config show --json` inside the linked worktree:

```json
"authority": { "modelDir": ".fgos/authority/model" },
"provenance": [ ... { "path": "authority.modelDir", "layer": "standard", "role": "standard", "file": "authority.yaml", "line": 6, "column": 3 } ],
"revisions": {
  "global": "absent",
  "project": "absent",
  "project@trusted": "3db7259e74f42d4b12400b21d83f5763f5b87527f83844df3748ea5de4b72152"
}
```

### Root cause of `rule-owner-unknown` and `model file missing` in linked worktrees

In a fresh linked worktree (`git worktree add` with `.fgos/` sparse-excluded, as created by `fgos worktree`), `.fgos/config.yaml` is absent while gitignored runtime directories under `.fgos/runtime/` (such as `.fgos/runtime/git-addon/` created by `ensureAddonForScript()` at `scripts/build-skill-wrappers.mjs:20`, or `.fgos/runtime/context-engine/` created by `fgos internal context-engine`) are created at runtime:

- Verified in a fresh temp linked worktree (`/tmp/fgos-repro-*` with `.fgos/` stripped):
  - **Call 1** (`.fgos/` does not exist yet): `authority_model_dir::model_dir` (`apps/fgos/src/wiring/authority_model_dir.rs:22`) sees `root.join(".fgos").exists() == false`, sets `config_root = main.root`, reads `authority.modelDir = "packages/component-authority/model"` from `main/.fgos/config.yaml`, and resolves the tracked model in the worktree (`domains/coding` passes without `rule-owner-unknown`). That call creates `$WT/.fgos/runtime/context-engine/rules.db`.
  - **Call 2** (immediately after, now `.fgos/runtime/` exists while `.fgos/config.yaml` is still absent): `root.join(".fgos").exists()` is `true`, so `model_dir` passes `config_root = root` to `fgos_config::provider::effective_value(config_root, "authority.modelDir")`. Because `root/.fgos/config.yaml` is missing (`revisions.project = "absent"`) and `authority.modelDir` is not `x-fgos-sensitivity: command` (`packages/config/rust/src/scope.rs:115-149`, so `project@trusted` does not supply it), `effective_value` returns the standard default `".fgos/authority/model"` (`core/config-standard/authority.yaml:6`). `model_dir` then joins `"authority/model"` onto `main.fgos_dir`, returning `<main>/.fgos/authority/model`, which does not exist.
  - Consequently `ModelOwners::read` (`apps/fgos/src/wiring/context_engine/owners.rs:20-23`) gets `Ok(None)` from `Model::load_dir_if_present` and returns an empty `OwnerRegistry` (`BTreeSet::new()`), and `fgos authority render` fails with `model file missing: <main>/.fgos/authority/model/layers.yaml`.

Note why this cannot be fixed in `packages/agent-context-engine/rust`:
`packages/agent-context-engine/rust/src/store.rs:196` and `check.rs:39` enforce the `OwnerRegistry` port contract (`docs/platform/agent-context-engine/spec.md`), and `packages/agent-context-engine/rust/tests/store.rs:199-201` explicitly asserts that passing an empty `OwnerList(Default::default())` must refuse `components/*` and `domains/*` directories with `RefusalCode::OwnerUnknown`. The bug is in `apps/fgos/src/wiring/authority_model_dir.rs:22` (`root.join(".fgos").exists()` instead of checking for `.fgos/config.yaml` / `.fgos/config.json`), which is outside Phase 4's current write scope.

## After (within Phase 4 write scope)

- **Per-segment `--allowedTools` entries (`packages/execution/engine/src/confinement/policy/regenerate.rs`, `tests/confinement_policy.rs`):** `allow_regenerate_chain_in_args` splits `land.regenerate.run` on `&&` (outside quotes) and emits one `Bash(<segment>)` allow entry per segment, so Claude Code accepts each segment of a compound `a && b && ...` chain.
- **Write-seat-only gating (`apps/fgos/src/wiring/unit_run_host/execution.rs`, `host.rs`, `packages/execution/engine/src/confinement/policy/regenerate.rs`):** `apply_regenerate_chain_to_resolved_command` now takes `write_seat: bool` and leaves read-only seats (`HostExecution::new` default; `for_write_seat(!seat.read_only)` in `host.rs`) unchanged.
- **Pending widen request (`needsWrites`):** `apps/fgos/src/wiring/authority_model_dir.rs` (check `.fgos/config.yaml` / `.fgos/config.json` before choosing `root` over `main.root`, fixing both `rule-owner-unknown` for `npm run build:skills` / `.githooks/pre-commit` and `model file missing` for `fgos authority render` in linked worktrees) and `apps/fgos/src/wiring/authority.rs` (owning test for a linked worktree holding `.fgos/runtime` without `.fgos/config.yaml`).

## After (widened: B1, B2)

- **B2, `rule-owner-unknown` and `model file missing` in a linked worktree:** `apps/fgos/src/wiring/authority_model_dir.rs`
  now reads `authority.modelDir` from `root` only when `root/.fgos/config.yaml` or `config.json` is a file; a stripped
  worktree whose `.fgos/` holds only runtime directories reads the main checkout's config. Owning proof:
  `apps/fgos/tests/authority.rs`
  `a_linked_worktree_without_its_own_project_config_reads_the_model_its_main_checkout_configures` (fails before the
  fix with `model file missing: <main>/.fgos/authority/model/layers.yaml`, passes after). The context-engine owner
  registry (`context_engine/owners.rs`) reads the same door, so `npm run build:skills` and the pre-commit
  `contextEngineRefusal` get the tracked model once the host carrying this fix is activated.
- **B1:** `packages/config/contracts/fixtures/repo-differences.v1.json` records the two new standard-only keys
  `runner.confinement.regenerateChain` and `runner.confinement.planFootprintWrites`; `cargo test -p fgos-config` green.
- Not reproduced live here: `npm run build:skills` in a fresh linked worktree through the activated host (needs a
  release carrying this change; criterion 13 live follow-up).
