# Phase 9 — Model, config, doctrine, docs

**Re-plan 261217.** Plan 1 has landed (`verify:` config and doctrine on main); edit the current text.

Wave 2: after Plan 1 lands (Plan 1 edits `components.yaml`, `.fgos/config.yaml`, core skills and many specs).
Text and data only. One implementer.

## Context links
- `packages/component-authority/model/components.yaml` (`component-authority` :1-33, `coding-domain` :1557 on the
  harden tree; harden removed ~55 lines and edited 32 door files), `contracts.yaml`, `layers.yaml` (`domain-scope`,
  coverage roots); door rows that judge phases 2/6/8 code: `doors/parse-cli-arguments.yaml`,
  `doors/decide-the-lane-of-an-invocation.yaml`, `doors/render-cli-help-from-the-manifest.yaml` <!-- Updated: harden rebase 2026-12-15 -->
- `.fgos/config.yaml` (post-Plan-1: `verify.regenerate.run` contains `fgos authority render`; `release.checks` entry
  `[fgos, authority, check, --all, --record]` with its `@fgos:why`; `authority.modelDir`)
- `core/config-standard/authority.yaml`, `core/config-schema/authority.schema.yaml`
- Doctrine sources citing the verb (`rg -l "fgos authority|authority (check|render|locate|declare|model)" core domains`):
  `core/instructions/design-principles.md`, `core/skills/fgos-shaping/SKILL.md`, `core/skills/_shared/{coding-worker-contract,plan-contract}.md`,
  `core/skills/fgos-secretary/SKILL.md` (area rule), `core/instructions/ready-plan-runs-unattended.md` (also a Plan 1
  and Plan 3 file), `domains/coding/instructions/coding-verification-discipline.md`,
  `domains/coding/skills/fgos-coding-{implement,planning,shaping,validating}/SKILL.md` (rewritten off the Work verbs by
  harden `f9f14f5709`; edit the post-harden text; `fgos-coding-driving` no longer exists). The set of citing files is
  the same 35 on main and on the harden end state; re-run the `rg -l` at start.
- Specs: `docs/platform/component-authority/spec.md`, `docs/platform/supervision/spec.md` (:75 fast-lane refusal),
  `docs/platform/agent-context-engine/spec.md`, `docs/platform/host-invocation-routing/spec.md` and
  `contracts/command-route-descriptor.md`, `docs/platform/packaging-distribution/spec.md`, `docs/platform/work-item`
  area spec if it states the area rule (`rg -n "area-not-a-component" docs/platform`), `docs/platform/questions/spec.md`,
  `docs/platform/human-gate/spec.md`, `docs/platform/agent-start-context/spec.md`,
  `docs/platform/system-architecture/architecture/architecture-intent.md`, `docs/platform/git/spec.md`,
  `docs/platform/agent-coordination/{vision.md,contracts/assignment-run-runresult.md}`, `docs/reading-map.md`;
  `docs/platform/host-invocation-routing/contracts/command-route-descriptor.md` (harden rewrote it for hand-edited
  data: add the `domain-pack` kind and its `pack` field there). `docs/platform/proposals/*` are historical proposals:
  left as they are (AC4 excludes them).

## Requirements
1. Model (see plan.md "Model data and owners"): update `component-authority`; add `coding-pack` and `test-tooling`;
   `contracts.yaml`: contract paths unchanged (the files did not move); add contract row `domain-pack.v1`
   (provider `host-runtime`, consumer `coding-pack`). <!-- Updated: Red Team 2026-12-15 -->
   Through the door: `fgos coding authority declare --kind component --row <file> [--update]` run by the dev host
   (`npm run fgos:dev -- coding authority declare …`) once phases 2, 6, 8 are merged; if the door needs an
   `--approved-by` question for a new component, record the declaration by editing the YAML directly in this phase
   and let `check --all` judge it (Open question Q8 states the default).
2. `.fgos/config.yaml`: `verify.regenerate.run` `fgos authority render` → `fgos coding authority render`;
   `release.checks` entry → `[fgos, coding, authority, check, --all, --record]`, its `@fgos:why` gets one sentence
   naming this plan; `authority.modelDir` unchanged. `verify.regenerate.run` is the exact string confined write seats
   are allowed to run (`runner.confinement.regenerateChain: true` since `4745976c30`), and after Plan 1 `verify` is a
   `protectedConfigPaths` key: edit it here in the branch (it reaches main through the land), never by `config patch`
   from a head. `core/config-standard/authority.yaml` and the schema: `$comment`
   / doc say the key is read by the coding pack (owner `coding-domain`); key and default unchanged (install gate:
   config keys stay registered in `core/config-*`).
3. Doctrine sources: every `fgos authority …` → `fgos coding authority …`; secretary skill: "area is a free label;
   for code rows pick the component with `fgos coding authority locate "<sentence>"`"; remove any mention of
   `area-not-a-component` / `row-area-not-a-component`. `design-principles.md` line 2 "Checked by `fgos coding authority check`".
4. Specs: `component-authority/spec.md` — boundary now "a tool of the coding pack (T7, domain)", verb names, the three
   former core users and the retired codes; decision-history entry (2026-12-15, owner decision, this plan) with what
   moved and why; `host-invocation-routing` — route kind `domain-pack`, fail-closed refusals, why not ExternalProcess;
   `packaging-distribution` — `entries.packs`, payload carries `domains/<name>/pack.yaml` not `rust/`, the host-binary
   doctor row covers packs, and the Q10 note that a Node-free release (harden 5q) must keep `domains/` in its content payload;
   `agent-context-engine` — owner rule from directories; `supervision` — fast lane no longer checks area.
   Request admission through the documentation write door (`fgos doc locate`, write-door fragment) for each claim; no
   new document is created.
5. `changelog.d/<convention name>.md` (`fgos convention name --json` for the name): Added `fgos coding <verb>` (domain
   pack, binary `fgos-coding`), doctor row `rust-host-binary-present` also checks pack binaries; Changed `fgos authority …` → `fgos coding authority …`,
   backlog `area` is a free label; Removed `fgos authority`, refusals `area-not-a-component`, `area-model-unreadable`,
   `row-area-not-a-component`, score field `openRows`.
6. Regenerate (owned here): `npm run build:skills` (`.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`,
   `AGENTS.md`, `.fgos/instructions/effective/rules.json`) and the component views via
   `npm run fgos:dev -- coding authority render` (`docs/platform/component-boundary.md`, `docs/platform/README.md`,
   `docs/platform/governance.md`, `docs/platform/system-overview/spec.md`, `docs/platform/observe/spec.md`,
   `docs/platform/workflow/spec.md`, `docs/platform/architecture-map.md`). If phases 2/6/8 are not merged yet, the
   render runs in phase 10 instead (step listed there).

## Related code files (owned exclusively)
- Modify: `packages/component-authority/model/components.yaml`, `packages/component-authority/model/contracts.yaml`,
  `.fgos/config.yaml`, `core/config-standard/authority.yaml`, `core/config-schema/authority.schema.yaml`, the doctrine
  sources and specs listed above, `docs/reading-map.md`
- Create: `changelog.d/<name>.md`
- Regenerated: the outputs in item 6

## Tests
- No new test. Owners: `test/architecture.test.mjs`, `scripts/plan-contract-check.mjs` over plans, the config golden
  tests (unchanged keys), `npm run build:skills` drift checks, `fgos coding authority render --check`,
  `fgos coding authority check --all`.

## Verify
```bash
npm run build:skills
npm run fgos:dev -- coding authority render --check
npm run fgos:dev -- coding authority check --all
node scripts/run-tests.mjs test/architecture.test.mjs test/scripts/doc-health.test.mjs
git grep -nE 'fgos authority |area-not-a-component|row-area-not-a-component' -- core domains docs/platform docs/how-to .fgos/config.yaml AGENTS.md
```

## Done when
- The model places every moved and new file; config, doctrine and specs name `fgos coding authority`; views regenerated.
