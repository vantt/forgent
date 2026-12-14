// iron-law-level.mjs — the `ironLaw.level` (ask/warn) read, the `warn`-level
// skip record and the Iron Law refusal and match wording, shared by every merge-cluster verb that gates on the Iron Law
// (docs/history/iron-law-gate-human-ux/CONTEXT.md D3/D7/D8).
//
// Lives at the use-case tier (not `runner/iron-law-gate.mjs`, which is infra)
// because it reads `IRON_LAW_LEVELS`/`DEFAULT_IRON_LAW_LEVEL` from
// `src/setup/registrations.mjs`, itself use-case tier — an infra file
// importing a use-case file would invert the layer this whole boundary
// refactor exists to keep one-directional (packages/component-authority/model/).
import { readConfig } from '../../config/facade.mjs';
import { IRON_LAW_LEVELS, DEFAULT_IRON_LAW_LEVEL } from '../../setup/registrations.mjs';
import { addDecision } from '../../state/store.mjs';

/** What tripped the law, as every refusal, warning and record words it. */
export function ironLawMatches({ matchedClasses, matchedPaths }) {
  return `Matched classes: [${matchedClasses.join(', ') || 'none'}]; matched paths: [${matchedPaths.join(', ') || 'none'}].`;
}

/** The refusal a verb reports when `ironLawForItem` says required and the
 * caller did not acknowledge. `verb` is the reporting verb's own name so the
 * message names the command the user actually ran. */
export function ironLawRefusal(verb, id, ironLaw) {
  return (
    `${verb}: "${id}" trips the Iron Law — a failing test must precede this self-modifying diff before it can land. `
    + `${ironLawMatches(ironLaw)} `
    + `Re-run with --acknowledge-iron-law to confirm failing-test-first proof and proceed.`
  );
}

// Anything that is not exactly the opt-in literal reads as `ask` — a missing
// key or a value outside the levels. A config file the door refuses is not
// swallowed here: the read throws its named refusal and the verb stops. That is the same fail-closed shape
// `--acknowledge-iron-law` already uses for its own bare-boolean check
// (review-20260718-self-improve-loop f02), and it matters more here: the
// permissive level is the one that lets a self-modifying diff land unreviewed.
export function readIronLawLevel(repoRoot) {
  const level = readConfig({ projectRoot: repoRoot, sections: ['ironLaw'] }).value.ironLaw?.level;
  return IRON_LAW_LEVELS.includes(level) ? level : DEFAULT_IRON_LAW_LEVEL;
}

// The `warn`-level skip record (CONTEXT.md D8). Written through `addDecision`
// directly rather than by shelling out to `fgos decision`, which has no
// `--kind` flag (src/cli/command-registry.mjs) and would fall back to
// addDecision's own `kind: 'design'` default — labelling a machine's gate skip
// as human design reflection, which is what the retrospective content gate
// reads to decide an item may reach `done`.
//
// Called BEFORE the merge it permits, never after: the log records "the gate
// was skipped", not "the merge succeeded", so a merge that then fails leaves
// this record standing correctly.
export function recordIronLawSkip(dir, { verb, id, ironLaw }) {
  return addDecision(dir, {
    text: `${verb}: Iron Law skipped for "${id}" at level warn — ${ironLawMatches(ironLaw)}`,
    rationale: `ironLaw.level = "warn" in .fgos/config.json — the gate warns and records instead of refusing (D3/D8)`,
    id,
    kind: 'engine',
  });
}

// The explicit-acknowledge record — the sibling `recordIronLawSkip` above
// was missing: written when a caller passed `--acknowledge-iron-law` on an
// item that actually tripped the gate, so a later audit can tell "never
// tripped" apart from "tripped, human acknowledged" instead of seeing a
// silence in both cases (tsk-sdr). `text` says "acknowledged", never
// "skipped" — the existing test grep (`/iron law/i`, no "skip" anchor)
// would otherwise conflate this record with a warn-level skip.
export function recordIronLawAcknowledge(dir, { verb, id, ironLaw }) {
  return addDecision(dir, {
    text: `${verb}: Iron Law acknowledged for "${id}" via --acknowledge-iron-law — ${ironLawMatches(ironLaw)}`,
    rationale: '--acknowledge-iron-law was passed and the gate required proof — the caller explicitly confirmed failing-test-first proof instead of the gate refusing or the warn-level auto-skip firing',
    id,
    kind: 'engine',
  });
}
