# Phase 1: Specs, contracts and the reversed scope decision

Parked: owner answer q-bymeisyqf3, this plan is run by fg-server, not fg-server2, so its lead here was stopped; lifts: secretary

Capability: `docs:write`. Wave 1.

## Inputs

- `plans/discussions/ds-2la64d7syu-outside-tool-instructions-held-and-loaded-by-context/DISCUSSION.md` (D1-D11, facts
  F1-F14, brief B1-B4, §6 design, §7 criteria).
- `plan.md` of this plan: Outcome 1-7, the three pinned assumptions, the Authority map.
- `docs/platform/agent-context-engine/spec.md`, `docs/platform/agent-start-context/spec.md`,
  `docs/platform/packaging-distribution/spec.md`, `docs/platform/coexistence/spec.md`.
- Existing contracts: `packages/agent-context-engine/contracts/*.json`, `packages/agent-start-context/contracts/*.json`,
  `packages/distribution/contracts/agent-hooks.v1.json` (shape of a distribution contract file),
  `packages/component-authority/model/contracts.yaml` (rows `agent-context-engine/*`, `agent-start-context/*`,
  `distribution/*`).
- Documentation write door: `fgos doc locate "<claim>"` before adding text (rule `documentation-door`).

## Files it may write

`docs/platform/agent-context-engine/spec.md`, `docs/platform/agent-start-context/spec.md`,
`docs/platform/packaging-distribution/spec.md`, `docs/platform/coexistence/spec.md`,
`packages/agent-context-engine/contracts/**`, `packages/agent-start-context/contracts/**`,
`packages/distribution/contracts/instruction-readers.v1.json`, `packages/distribution/contracts/outside-tools.v1.json`,
`packages/component-authority/model/contracts.yaml`.

## Steps

1. **ACE spec.** Change §1 scope from fgOS-owned text only to fgOS rule units plus held outside units. Add a section
   on outside units: store layout (`.fgos/instructions/outside/<tool>/<unit>.md` byte-exact, `held.json`,
   `<unit>.label.json`), label fields (a `writer` the door takes from the channel, never from the JSON; job, kind `always-on|how-to|reference|clash`, `clashesWith` rule id, `requiresTool`,
   `when:`, `forDigest`, `writer: agent|owner`), pending state, the label door and its refusals (reuse
   `rule-when-key-unknown`, `rule-when-value-invalid`; add `outside-label-digest-stale` and
   `outside-label-clash-target-unknown` only if no existing code fits), and how compile adds `origin`. Add a
   decision-history row: "Outside text held and labelled by ACE", 2026-12-01, source ds-2la64d7syu D1, D3, D4 and
   `q-ih7l4xeldo`. It supersedes the row "fgOS-owned text only" of 2026-11-22; keep that row and mark it superseded.
2. **ASC spec.** Change §1 scope the same way. Add placement modes (inline, skill line, not placed) with the exact
   rule of Outcome 4, the clash rule of assumption 3, the standing rule of assumption 2, the `ToolPresence` port in §4,
   the unselectable-twin rule for A5 (a held unit is not placed for a CLI that already reads a twin from an ancestor
   or global source; a twin is the same tool and unit name for a known tool, else the same digest after the tool's
   equivalent rewrites), the outside summary in the per-start record (§8), and the op `table` (inputs, before/after
   definition, tokens = bytes / 4). Add the same decision-history row.
3. **packaging-distribution spec.** Add the outside-text scan and capture (detection rule of assumption 1, the
   generic marker grammar: HTML comment lines `<!-- NAME:start -->`/`<!-- NAME:end -->`, `BEGIN NAME`/`END NAME`,
   case-insensitive, with an optional `:label` after START or END (AgentKit's real marker is `<!-- AGENTKIT-OMP:START:engineer -->`, `AGENTS.md:571`), NAME not fgOS's (a NAME that starts with `fgos:` is never outside text); nearest-start pairing, and a duplicate start marker byte-identical to a paired start of the same NAME (`AGENTS.md:17-18`) is removed by capture; tool and unit names are slugs `[a-z0-9._-]{1,64}` (anything else gets a digest-derived slug, raw text stays data); the canonical unit form (trailing blank lines trimmed, one final newline) for digest and held bytes; a symlink or a path resolving outside the root is a problem, never read or written; unreadable file recorded as data), the
   `internal outside-text` route ops `scan`, `capture`, `check`, the setup steps (`fgos init`, `npm run build:skills`)
   and the doctor pointer row `outside-instruction-text` (warn only).
4. **Coexistence spec.** One line under "Một-nhạc-trưởng-mỗi-phiên": for instruction text, fgOS moves other tools' blocks out of the files a CLI reads whole and holds them unchanged (ds-2la64d7syu D1). It still never injects orchestration into another harness's session. Also rewrite what capture makes false, all written for the retired bee: line 58 (fgOS inserts no orchestration block, and it moves other tools' marker blocks out and holds them byte-exact), the detection paragraph at lines 64-70 (drop the `.bee/` example; block detection of any tool is now the outside-text scan, not this section), line 76 (fgOS never touches another harness's own directories; marker blocks in instruction files are captured, not deleted), and every mention of the bee canary at lines 146, 157 and the Pointers (phase 9 deletes it). The init-detection and manifest text still hold for the directory rows `.claude/`, `.codex/`, `.cursor/`.
5. **Contracts.**
   - `packages/agent-context-engine/contracts/outside-unit.v1.json`: the `held.json` entry and the label schema, with
     vectors under `contracts/vectors/outside/` (one held entry, one valid label, one label per refusal).
   - `effective-rules.v1.json`: add the optional `origin` object (`tool`, `version`, `digest`, `load`:
     `inline|skill|off`, `job`, `heldPath`) to the rule item. Update `vectors/effective-set.json` and its digest only
     if the vector gains an outside rule. Add one.
   - `packages/agent-start-context/contracts/start-context.v1.json`: block `source` may be `outside:<tool>/<unit>`;
     a setup start's answer gains `outsideBlocks[]` (rendered text and source: the one place the skill-line format lives). The per-start summary (tool, inlineBytes, skillBytes, skippedBytes, unselectableBytes) is not a field of this contract: the start record is an Observe record (`apps/fgos/src/wiring/start_context.rs:236-290`), so phase 5 declares those as Observe attrs and measures in `packages/agent-start-context/rust/observe-kinds.json`. Name that in the ASC spec. Add one vector.
   - `packages/distribution/contracts/instruction-readers.v1.json`: per CLI (`claude`, `codex`, `pi`, `agy`, `omp`),
     the files read whole, with `scope` (`project`, `ancestor`, `global`), `walk` (`cwd-up`, `root-only`), `followSymlinks: false`, and `maxBytes` (codex 32768, agy 24000). Facts: F3, F8, F9, F12, F14.
   - `packages/distribution/contracts/outside-tools.v1.json`: rows `gitnexus`, `agentkit`, `mdview`, each with
     `writes` (paths), `markers`, `subBoundaries` (AgentKit: its own `#` file headings, the eight files), `volatileLines`
     (GitNexus stats line pattern), `equivalentRewrites` (AgentKit `/ak:` to `/ak-`), `version` probe, `presence`
     probe, and `writeLessSwitch` text (GitNexus `--skip-agents-md`, AgentKit `--target`; MDView none). Facts: F4,
     F10-F13.
6. **Authority model.** Declare the three new contracts in `contracts.yaml` with
   `fgos authority declare --kind contract` (provider and consumer as in the Authority map). Edit the
   `agent-context-engine/effective-rules.v1` and `agent-start-context/start-context.v1` rows only if their meaning
   text names fgOS-owned rules only.

## Verify

- `node scripts/plan-contract-check.mjs --all` and `npm test -- test/docs` pass, along with whatever docs and contract
  checks `npm test` runs on these paths.
- `fgos authority locate "hold outside instruction units"` returns `agent-context-engine/outside-unit.v1`.
- Pass: every contract parses as JSON, every vector validates against its schema (the crate vector tests in
  phases 2, 3 and 5 read them), and both specs carry the new decision row.

## Rollback

Revert the phase merge. Nothing outside these files changes.

<!-- Updated: Validation Session 1 - grammar, slug rule, canonical form and Observe home from the red-team -->
