# Phase 2 report: ACE holds outside units (store, label door, compile with origin)

Status: done, not committed. Date 2026-12-10.

## What changed

- `packages/agent-context-engine/rust/src/outside.rs` (new): the held store (`hold`, `read_held`, `read_label`), the label
  door (`validate_label`, `set_label`, `find_unit`), the structural `check`, the compile of held units into rules
  (`rules`), and `label_prompt`. Writes go through `fgos_durable_file::replace_durably_with_mode` (unit file first, then
  `held.json`, then a read-back verify); every read and write `lstat`-checks each component below `outside/` and
  refuses a symlink; names are slugs.
- `set.rs`: `EffectiveRule.origin: Option<Origin>` (skipped when none, so a set with no held unit is byte-identical);
  `sha256_hex` is now the one hash helper (`digest_of` uses it). `refusal.rs`: the four `outside-label-*` codes in
  `RefusalCode` and `ALL` (19 codes). `store.rs`: `check_repository` runs `outside::check`; `compile_repository` appends
  the held rules after the fgOS rules; `RuleIndex::nearest_to_text` and `label_candidates` (clash candidates for the
  prompt, asked by text). `Cargo.toml`: dependency on `fgos-durable-file` (lock entry added in `Cargo.lock`).
- Wiring: op `label` on `fgos internal context-engine` (`apps/fgos/src/wiring/context_engine/label.rs`, flags `--as`,
  `--prompt`); `judge` and `label` share the new `open_project`.
- Contracts: the four codes moved from `outside-unit.v1.json` into `refusals.v1.json`; the vectors moved to
  `vectors/refusals/outside-label-*.json` (the `rule-when-*` label vectors stay in `vectors/outside/`);
  `outside-unit.v1.json` keeps `labelRefusalOrder` (codes only, text lives once in `refusals.v1.json`); held entry gains
  `textDigest` (see deviation 1); `effective-set-with-origin.json` is adopted (test below).
- Tests: `tests/outside.rs` (new, 11 tests), `tests/vectors.rs` (label door over every label vector, and over the moved
  refusal vectors in the one-vector-per-code loop), `tests/store.rs` (compile order, clash target leaving force),
  `tests/set.rs` (field added), `apps/fgos/tests/context_engine.rs` (3 wiring tests: label channel, standing refusal,
  compile carries the unit, prompt).

## Callers evidence (rg; GitNexus absent, impact-analysis degraded, evidence weak)

- `EffectiveRule` literal constructors: `set.rs` `from_file` and `tests/set.rs` only. Both moved (`origin: None`).
  Other readers (`packages/agent-start-context/rust/src/ace.rs`, `apps/fgos/src/wiring/start_context.rs`) go through
  `EffectiveSet::read` and do not construct rules; ASC tests (`cargo test -p fgos-agent-start-context`,
  `-p fgos --test start_context`) stay green.
- `EffectiveSet::from_composed`, `from_file`: in-crate and `tests/vectors.rs` only; signature unchanged.
- `compile_repository` / `check_repository`: signature unchanged; callers `apps/fgos/src/wiring/context_engine.rs`,
  `tests/store.rs`, `tests/repository_units.rs`. The Node reader `instruction-projections.mjs` accepts unknown fields
  (phase 4 owns it; its digest check hashes `origin`).

## Verify

- `cargo test -p fgos-agent-context-engine -p fgos-agent-start-context`: green. `cargo test -p fgos --test context_engine`
  (7) and `--test start_context` (3): green.
- `fgos internal context-engine compile` on this worktree (built binary): ok, 35 rules, digest
  `8718227d...`, `git status` shows `.fgos/instructions/effective/rules.json` unchanged.
- `fgos authority render --check`: no drift. `node --test test/architecture.test.mjs` with `FGOS_HOST_BIN` set: 84 pass,
  2 fail, neither from this phase: one needs the Node native addon (not built here), one names
  `packages/distribution/rust/src/outside_text.rs:9` (phase 3's file, a YAML frontmatter read outside its door).
- Build target: `/var/tmp/fgos-work/target-p2` (not `/tmp`: that tmpfs hit "Disk quota exceeded" with three phases
  building). The old `/tmp/fgos-work/target-p2` was removed to free space.

## Deviations and decisions to carry forward

1. **`textDigest` added to the held entry (contract change inside `contracts/**`).** The plan's "verify each unit's bytes
   against its recorded digest" cannot use `digest`: that is the comparison-form digest (volatile lines removed, rewrites
   applied), which needs `outside-tools.v1.json` rules and a regex, and ACE is a lower layer than packaging-distribution.
   So `hold` takes `digest` from the caller (phase 4 capture computes it) and ACE records and checks `textDigest` (sha256
   of the held text) plus `bytes` on every read. A mismatch is `rule-set-digest-mismatch` naming the file; a malformed
   `held.json` is `rule-set-malformed`. Phase 3/4 must compute `digest` and pass it to `hold`.
2. **Spec text now stale (outside this phase's files):** ACE spec section 9 says the four codes "join `refusals.v1.json`
   in the phase that builds the door; until then the contract lists them", and its `held.json` row lacks `textDigest`.
   Needs a one-line edit in `docs/platform/agent-context-engine/spec.md`.
3. **Nearest-rule advisories for outside units are not emitted by `check`.** A text query is rescored by the language
   pack (best hit 1.0), so the 0.84 advisory threshold has no meaning for it and every unit would print noise. The
   search is used where rank is enough: `label --prompt` lists the top 5 in-force rules as clash candidates, and
   says "(the nearest-rule search cannot run: ...)" when the model is missing (never silent). Nothing refuses an outside
   unit on similarity.
4. **Pending unit `origin.job`** (the schema needs a string): the unit's first level-1 heading, else the unit name.
   `origin.kind`/`when` are absent/empty. `title` of an outside rule is also that heading (matches the vector).
5. **I/O failures in the store are `rule-unit-invalid` refusals** (the crate's existing precedent, `store_refusal`), so the
   `label` op reports them with exit 1, not exit 70. A hold with a non-slug name is also `rule-unit-invalid`; the
   digest-derived slug for such a name is the scan's job (phase 3/4).
6. **Plan line drift:** the plan cites `start_context.rs:44` and `context_engine.rs:61` as `EffectiveRule` consumers; neither
   constructs one, nothing to move there. `held.json` is canonical JSON (sorted keys), not pretty-printed.
7. **Outside the listed files:** `Cargo.lock` (one dependency line, generated).

Status: DONE_WITH_CONCERNS (concerns 1 and 2: phase 4 must pass the comparison digest; the ACE spec needs one edit)
