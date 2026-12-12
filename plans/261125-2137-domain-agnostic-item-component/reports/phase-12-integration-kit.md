# Phase 12 report: integration kit

Status: schema, guide and the two schema wiring proofs complete. The host help manifest lists all six verbs and their flags. Full instruction regeneration/sync remains unverified: the requested inspection fails with `git-addon-not-shipped`, and effective rules are outside this unit's write scope. No merge or sync was run.

## Per step

1. **Unit declaration.** A unit is a frontmatter-bearing file under `core/instructions/`; no `index.yaml` is needed. `core/instructions/work-item-door.md` declares this unit.
2. **Schema.** `packages/work-item/contracts/backlog-door.v1.json` describes `add`, `set`, `link`, `show`, `query`, `import`. The help holder is `packages/host-runtime/contracts/command-manifest.json`, entry `backlog.subcommands`. The second unit checks descriptions and complete parameter definitions against it, not merely the verb list.
3. **Guide.** `core/instructions/work-item-door.md` describes reads, writes, version/replay flags, multi-relation links and explicit import, without claiming phase 9's land integration exists on main.
4. **Projection.** `AGENTS.md` contains the guide. The guide's changed body is mirrored there; this is not a certification of the managed block's order or complete render. Regeneration requires the runtime described under item 5 below.
5. **Proof.** `apps/fgos/tests/backlog_door_schema.rs` owns schema/help verb-set equality, per-verb help/schema equality and registered, implementation-used refusal checks. `routing.rs::a_native_verb_serves_exactly_the_sub_commands_its_route_lists` checks routed verbs against help; the schema's coverage is checked within the existing flags test (third unit), not by another test.

## First unit

The first unit added the schema and guide, declared the instruction unit and inserted its block. Its schema had inaccurate answers and refusal lists. The earlier report's claim that help did not list the verbs was stale: the current host manifest lists the six subcommands and their flags. The earlier two passing tests covered only the verb list and model-registry membership; the second unit replaces/extends those proofs below.

## Second unit

Applied `reports/phase-12-review-fixes-2.md` against the already integrated branch; no merge or synchronization was attempted.

1. **One description/flag authority.** Reused the host's existing manifest (no new generator or registry). Each schema verb now has the manifest's description and individual flag definitions, including types and descriptions, plus required flags. `commonFlags` holds only `--json`. The top description names exactly what the tests check and distinguishes documented business refusals from infrastructure failures. Proof: `schema_flags_and_descriptions_equal_the_manifest_used_by_help` compares each verb's description, full arguments map and required flags to the host help holder. It replaces `schema_verbs_equal_the_verbs_the_backlog_door_routes`; routing's existing named test retains ownership of verb-list parity.
2. **Real answers.** Read `backlog_door.rs`, `backlog_host.rs`, `portfolio.rs` and query result types. Corrected `add` to `{id,path,version,pending,warnings}`; `set` and `link` to `{target,versions}` (link answers the last relation processed); `show` to top-level facts plus version and item-specific claimed/pendingFile; query to the seven actual payload variants; import to `{id,fields:[{field,verdict}]}`. `both-sides` is a field verdict, not a refusal. `newlyUnblocks` is a count and goal-list `active` is a boolean. Evidence: `Door::{add,append_all,show,query,import}`, `backlog_host::run_call`, `portfolio::add_backlog_row`, `query::{Pick,GoalRow}`. Existing behavior proofs remain in `apps/fgos/tests/backlog_door.rs` and `backlog_add.rs`; no duplicate answer-behavior test added.
3. **Implementation-used refusals.** Removed the requested unavailable codes and added the host-side codes. Also removed set's hand-written-stage (the public request has no stage write), changed writer-unresolved to the host's actual caller-unresolved, and removed import classification errors from the door-refusal list because they are returned as per-field verdicts. Proof: extended `every_refusal_code_the_schema_names_is_registered` accepts model-registry entries or host literal refusal definitions, then requires a literal refusal constructor or a defined model code constant used in a constructor on that verb's explicit implementation/helper path. It no longer accepts mere registration as proof. This is a source wiring check, not dynamic execution of every refusal branch.
4. **Version flags and relation calls.** Only `set`, `link` and `import` declare `--base`/`--key`. The canonical guide and its existing AGENTS body say so, and say `link` takes several relation flags in one call. Automated proof: per-verb manifest equality test. Manual inspection: direct comparison of the guide and projected guide body; that comparison is not a test.
5. **Managed instruction regeneration: not certified in this sandbox.** Ran the exact requested command:

   ```bash
   node --input-type=module -e "import('./src/setup/instruction-projections.mjs').then(m=>console.log(JSON.stringify(m.inspectInstructionProjection(process.cwd()),null,1)))"
   ```

   It exits 1 with `git-addon-unavailable: addon not shipped on this channel: onboard this project with fgctl init` (`code: git-addon-not-shipped`). Stack: `readEffectiveRules` → native `canonicalJson` → `loadNativeAddon`. Inspection needs a shipped compatible combined addon, not only a host binary. Also, despite inspection's read-only comment, `computeInstructionProjection` calls `compileRuleSet`, which materializes effective rules before comparison. No retry, runtime bypass, setup or further compile was attempted; no direct effective-rules edit was made and it has no tracked diff. Only the guide's two corrected sentences were mirrored in AGENTS; managed-block order remains unverified, not manually rearranged. **`.fgos/instructions/effective/rules.json` needs regeneration** from the updated canonical guide by the lead in a shipped-addon environment. The existing renderer/materializer should update AGENTS and its projection ledger together; full sync must be checked there. This exception is explicitly permitted by the assignment; no sync success is claimed.
6. **Report corrected.** Replaced the stale top-level partial/no-help/no-tests claims with the actual schema/guide/proof end state and the precise projection limitation. Historical first-unit shortcomings are identified above rather than presented as current facts.
7. **Spacing.** Removed the stray space inside the `fgos backlog set` example's backticks in both the canonical guide and AGENTS body.
8. **Import versus land.** Replaced the unsupported automatic-land claim with the real `fgos backlog import <path>` behavior and explicitly identified automatic reverse load as phase 9 work not yet available on main.

## Third unit

Applied the third review fixes only; no merge, sync, staging or commit was run.

1. **Add refusals.** Added `area-not-a-component`, `area-model-unreadable`, `key-missing` and `priority-unknown`. Extended the existing refusal proof's add path with `area_refusal`, `format_backlog_item` and its delegated `render_backlog_item`. The latter owns priority validation. The constructor extractor now also recognizes constructed `PortfolioRefusal` variants using their declared `thiserror` code prefixes, rather than treating registration alone as proof.
2. **Set artifact refusal.** Restored `claim-not-held`; added `set_artifact` and `check_artifact_status` to the set path. The model refuses a plan's `running` status without a claim fact.
3. **Schema verb coverage.** Extended `schema_flags_and_descriptions_equal_the_manifest_used_by_help` to compare the schema verb set with the manifest's backlog subcommand keys. A manifest verb omitted from the schema now fails the existing proof. No additional test was introduced.
4. **Guide and report wording.** Removed the phase number from the automatic reverse-load limitation in both the canonical guide and its AGENTS copy: it is not available yet. Corrected second-unit item 4 to distinguish the automated manifest proof from manual guide comparison. Guide mirroring is a manual inspection, not a test; full managed regeneration remains unverified and was not attempted.
5. **Checks on this unit.** `ORT_LIB_LOCATION="$HOME/.cache/fgos/ort-static/1.31.1" cargo test -p fgos --test backlog_door_schema`: **2 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out**. `cargo fmt --all -- --check`: **exit 0**, one workspace formatting check (no test count). Three pre-existing vendored `arraydeque` lifetime warnings; no test failures. `git diff --check`: **exit 0**. Full suites were not run.
6. **Impact-analysis:** degraded; capability probe reports GitNexus configured but unavailable (`tool.missing`). Source paths and the manifest were inspected directly; blast radius is not independently confirmed.

## Verification (second unit)

- `ORT_LIB_LOCATION="$HOME/.cache/fgos/ort-static/1.31.1" cargo test -p fgos --test backlog_door_schema`: **2 passed, 0 failed, 0 ignored, 0 filtered out**. Only pre-existing vendored `arraydeque` lifetime warnings were emitted.
- `cargo fmt --all -- --check`: **exit 0**, no formatting differences (one workspace-wide formatting check; no test count).
- `git diff --check`: **exit 0**.
- Full `npm test` / `cargo test --workspace` were not run; this unit ran the requested narrow checks, not a full release gate.
- Impact-analysis: degraded. `fgos dispatch decide --for impact-analysis --json` reported configured GitNexus unavailable (`tool.missing`); blast radius is not independently confirmed. Read and searched the owning source and manifest directly.

## Friction

- The requested projection inspector cannot load a shipped addon in this channel; see item 5. No bypass or replacement canonicalizer was introduced.
- GitNexus is configured but missing; source/manifest checks were used instead and impact proof remains degraded.
- `mdview open <absolute-report-path>` was attempted once and failed with `database error: attempt to write a readonly database` (SQLite error 8). The report remains readable at this repository path; no preview URL was produced.

## Remaining writes outside scope

- `.fgos/instructions/effective/rules.json`: regenerate from canonical rules; this unit deliberately did not edit it.
- `.fgos/installation/projections/ledger.json`: normal projection materialization records the new content/effective-set digest; the inspection failed before ledger comparison, so its current sync state is unknown. Leave this to the lead's scoped regeneration, not a hand-edited digest.
