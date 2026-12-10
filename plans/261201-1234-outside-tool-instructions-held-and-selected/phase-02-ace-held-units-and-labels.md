# Phase 2: ACE holds outside units: store, label door, compile with origin

Parked: owner answer q-bymeisyqf3, this plan is run by fg-server, not fg-server2, so its lead here was stopped; lifts: secretary

Capability: `code:implement`. Wave 2, after phase 1.

## Inputs

- Phase 1's ACE spec section on outside units, `outside-unit.v1.json` and its vectors, and the `origin` field of
  `effective-rules.v1.json`.
- `packages/agent-context-engine/rust/src/` (`store.rs` reads the three roots and compiles, `set.rs` is the
  effective-set type and reader with `deny_unknown_fields`, `check.rs` holds the structural checks, `when_keys.rs`
  the registry, `refusal.rs` the codes).
- `apps/fgos/src/wiring/context_engine.rs` (ops `compile`, `check`; protocol 1), `apps/fgos/tests/context_engine.rs`.
- `packages/agent-start-context/rust/src/ace.rs` reads the set through ACE's reader. Phase 5 owns that file, and this
  phase keeps the reader API it calls source-compatible.
- `src/setup/instruction-projections.mjs` `readEffectiveRules` accepts unknown fields today. Leave it alone; phase 4
  owns that file.
- Impact first: `node .gitnexus/run.cjs impact "EffectiveSet" --direction upstream --repo .`, and the same for the
  compile function in `store.rs`. Cross-check with `rg` (capability gate).

## Files it may write

`packages/agent-context-engine/rust/**`, `apps/fgos/src/wiring/context_engine.rs`,
`apps/fgos/src/wiring/context_engine/**`, `apps/fgos/tests/context_engine.rs`.

## Steps

1. **Held store module** (`rust/src/outside.rs`): read `.fgos/instructions/outside/<tool>/held.json` and the unit files,
   verify each unit's bytes against its recorded digest (a mismatch is a refusal naming the file, never a silent
   re-hash), and write a held unit (`hold(tool, unit, bytes, version, sources)`). Writes go through the repository's
   existing durable-write helper used elsewhere in the crate or host (find it with `rg replace_durably`). Also read and
   write labels (`<unit>.label.json`).
2. **Label door**: op `label` on `fgos internal context-engine` (stdin: `{unit, label}`; `--prompt <tool>/<unit>`
   prints the label prompt). The prompt text lives in this crate. It gives the unit text as quoted data (rule
   `untrusted-input`), the registry keys and values, the top nearest in-force fgOS rules from the existing
   nearest-rule search (§6.1) as clash candidates, and the rule that an unsure answer is kind `reference` with load
   `skill`. The door validates with the existing `when:` refusals plus phase 1's label refusals. It refuses a label
   whose `forDigest` is not the unit's current digest, and keeps an owner label over an agent label for the same
   digest.
3. **Compile**: `compile_repository` adds held units to the effective set after the fgOS rules, in a fixed order
   (tool, then unit). Each carries `origin` (tool, version, digest, load, job, heldPath), `kind` mapped for ACE
   ordering (an outside unit is never `law`), `when:` from its label (empty for pending, which compiles with load
   `skill`), owner `agent-context-engine`, and sources = held path. A `clash` label compiles with load `off` and its
   `clashesWith` id. The digest rule of the set is unchanged.
4. **Checks**: the structural check runs over labels too (unknown key, invalid value, clash target not in force). The
   nearest-rule search does not refuse an outside unit. Its hits are reported as advisories only (discussion O5:
   report only).
5. **Reader**: `set.rs` accepts `origin`. Update every crate test and vector reader in the same change.
6. **Tests**: one owning test each, in the crate's existing test files (`store.rs`, `set.rs`, `check.rs` tests) or a new
   `tests/outside.rs` when no file owns held units. Cover: held bytes round-trip byte-exact; a tampered unit refused;
   a label for a stale digest refused; an owner label kept; a pending unit compiles as `skill`; a `clash` unit compiles
   as `off`; the vectors of `outside-unit.v1.json` pass. One wiring test in `apps/fgos/tests/context_engine.rs` for
   op `label`.

## Verify

`cargo test -p fgos-agent-context-engine && cargo test -p fgos --test context_engine` green. Then
`fgos internal context-engine compile` on this repository gives a byte-identical `rules.json`, since no unit is held
yet. Pass: all green and no diff in `.fgos/instructions/effective/rules.json`.

## Rollback

Revert the phase merge. No held store exists before phase 8, so nothing else to undo.
