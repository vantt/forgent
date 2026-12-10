# Phase 1 report: specs, contracts and the reversed scope decision

Status: done, not committed. Date 2026-12-10.

## What changed

- ACE spec (`docs/platform/agent-context-engine/spec.md`): scope now fgOS rules plus held outside units; new section 9
  (store, label fields, label door order, compile with `origin`); history renumbered to section 10; new row "Outside
  text held and labelled by ACE" (2026-12-01, ds-2la64d7syu D1/D3/D4, `q-ih7l4xeldo`) plus a pointer row marking
  "fgOS-owned text only" superseded (the row itself lives in the ASC spec).
- ASC spec: scope reworded; new section 3.1 (inline, skill line, not placed; standing; clash gate by start kind;
  unselectable twin; setup `outsideBlocks[]`); `ToolPresence` port in section 4; answer fields in section 5; Observe
  attrs and the `table` op (section 8.1, tokens = bytes / 4); old row marked superseded; new decision row.
- packaging-distribution spec: new section 9.1 (what is outside text, marker grammar, names and paths, canonical form,
  units, route ops scan/capture/check, setup steps, between-setups check, doctor row `outside-instruction-text`);
  decision-history bullet dated 2026-12-01.
- Coexistence spec: orchestration paragraph and one-line outside-text rule; `.bee/` and the AGENTS.md block read dropped
  from detection; "never writes/deletes" narrowed to harness directories; `agentsMdReadError` and the merged-entry
  sentence removed from the manifest text; canary mentions and Pointer removed.
- Contracts: new `outside-unit.v1.json` (+ vectors `vectors/outside/`: held entry, valid label, owner standing label,
  one label per refusal, effective set with `origin`); `effective-rules.v1.json` gains optional `origin`;
  `start-context.v1.json` gains `outsideBlocks[]` and the `outside:<toolDir>/<unit>` source (+ vector
  `agent-start-context/contracts/vectors/outside/setup-outside-blocks.json`); new `instruction-readers.v1.json` and
  `outside-tools.v1.json` (rows gitnexus, agentkit, mdview).
- Authority: three `fgos authority declare --kind contract` rows (`agent-context-engine/outside-unit.v1`,
  `distribution/instruction-readers.v1`, `distribution/outside-tools.v1`). The meaning texts of
  `effective-rules.v1` and `start-context.v1` name no fgOS-only scope, so they are unchanged.

## Callers evidence

No existing symbol or code changed (docs, JSON contracts and one yaml). Contract readers to move in later phases
(rg, impact-analysis degraded, evidence weak): `effective-rules.v1.json` is read by `set.rs` (`deny_unknown_fields`)
in phase 2; `start-context.v1.json` by `packages/agent-start-context/rust` in phase 5.

## Verify

- `fgos authority locate "hold outside instruction units"` first match: `agent-context-engine/outside-unit.v1`. pass
- `authority render --check`: no drift. pass
- `node scripts/plan-contract-check.mjs --plan <this plan>`: ok. `--all` fails only 2 older plans (multica,
  harden-next-round), not touched here.
- `cargo test -p fgos-agent-context-engine -p fgos-agent-start-context`: all green.
- Every JSON file parses; held entry, labels, both effective-set vectors and the start-context sample validate
  against their schemas (python jsonschema); digests recomputed.
- `node --test test/docs/*.test.mjs`: 31 pass, 1 fail (`run-doors-doctrine`, "No fgos host binary found": needs
  `FGOS_HOST_BIN`, which this shell lacks; unrelated to these files). The full `npm test` was not run here.

## Deviations and decisions to carry forward

1. **Refusal codes stay in the contract.** `refusals.v1.json` has a crate test (`listed.len() == RefusalCode::ALL.len()`),
   so adding the four `outside-label-*` codes there would break phase 1. They are listed in `outside-unit.v1.json`
   (`labelRefusals`, with order); phase 2 moves them into `refusals.v1.json` + `RefusalCode` + `vectors/refusals/`.
   The label vectors sit in `vectors/outside/` for the same reason (the refusal vector loop reads `vectors/refusals/`).
2. **`effective-set.json` unchanged.** A single-rule vector is compared with the compiled set in the crate, and
   `deny_unknown_fields` would reject `origin` before phase 2. The outside rule is in
   `vectors/outside/effective-set-with-origin.json`; phase 2 adopts it. Likewise the start-context vector sits in
   `vectors/outside/` because the ASC golden loop reads only `vectors/` and `vectors/refusals/`.
3. **"Unsure" is `load: skill`.** The plan's kind list has four values and A3 speaks of "kind unsure"; the label has a
   `load` field (`inline|skill|off`) instead, matching A7 ("reference with load skill") and "capped at inline with a
   `when:` or skill". `origin` also carries optional `kind`, `clashesWith`, `requiresTool` (beyond the plan's six
   fields) because ASC needs them for the clash gate and `ToolPresence`.
4. **Slug pattern is `^[a-z0-9][a-z0-9._-]{0,63}$`**, stricter than the plan's `[a-z0-9._-]{1,64}` which would admit
   `..` and `.`. Unknown tools are `unknown:<slug>` in `held.json`/scan; the store directory is `unknown-<slug>`.
5. **Digest is over the comparison form** (canonical, volatile lines removed, equivalent rewrites applied), so the
   `/ak:` folder file and the `/ak-` block slice share one digest; held bytes are the canonical form of the first source.
6. **Unverified data:** claude global rows (`~/.claude/CLAUDE.md`, `~/.claude/rules`) are marked `claimed: true`
   (not in F1-F14); pi's global path `~/.pi/agent/AGENTS.md`, and GitNexus's version/presence probes
   (`gitnexus --version`, `.gitnexus/run.cjs`) were not measurable here (gitnexus is not installed). `ak --version` and
   `mdview --version` were run and match the patterns. GitNexus's stats-line regex was tested against the real line.
7. **Outside the listed footprint:** `docs/platform/architecture-map.md` was regenerated by `authority declare`
   (contract registry rows); it is a generated view and must be committed with the contracts.
8. **Line drift:** coexistence pointer lines are 146/156 not 146/157; the packaging spec has no existing outside text
   section, so 9.1 was added under section 9. The coexistence manifest text now matches the state after phase 9
   (no `agentsMdReadError`, no bee), so it is true only once phase 9 lands in the same release.
9. `fgos doc locate` answered "needs at least one non-empty draft part" for a sentence; the owning units were chosen by
   reading (ACE section 1, ASC section 1, packaging section 9, coexistence orchestration/detection sections).
