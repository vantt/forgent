// outside-labels.mjs -- the setup step that labels the outside units a capture just held or found changed.
//
// It calls existing doors only: `fgos dispatch decide --for review`, `fgos run --capability review` (read-only, one
// unit per call) and the label door of the context engine (`fgos internal context-engine label`), written as the
// agent channel. The door takes the writer from the channel, so an agent label can never make a unit standing.
// Labelling is best effort: a unit left without a label for its digest loads as a skill line (the plan's D6), so
// setup never fails here.

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

import { resolveHostBin } from '../../src/native/host-bin.mjs';

const CONTEXT_ENGINE_PREFIX = '\u001eFGOS-CONTEXT-ENGINE ';
const CONTEXT_ENGINE_PROTOCOL = 1;
const STORE_DIR = path.join('.fgos', 'instructions', 'outside');
const MAX_BUFFER = 16 * 1024 * 1024;

/** The folder of a tool in the held store: `unknown:acme` is written `unknown-acme`. */
function toolDir(tool) {
  return tool.startsWith('unknown:') ? `unknown-${tool.slice('unknown:'.length)}` : tool;
}

function unitRef(unit) {
  return `${toolDir(unit.tool)}/${unit.unit}`;
}

function awaitsLine(ref) {
  return `outside unit ${ref} awaits a label: fgos internal context-engine label --prompt ${ref}`;
}

/**
 * True when the unit already has a label written for its current digest (by an agent or the owner). It reads the
 * label file straight from the held store, so the store layout (`<toolDir>/<unit>.label.json`, `forDigest`) is the
 * one `packages/agent-context-engine/contracts/outside-unit.v1.json` defines.
 */
function hasLabelForDigest(projectRoot, unit) {
  const file = path.join(projectRoot, STORE_DIR, toolDir(unit.tool), `${unit.unit}.label.json`);
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8')).forDigest === unit.digest;
  } catch {
    return false;
  }
}

/**
 * The units of a capture answer that need a label: the ones it held or found changed, minus the ones whose label
 * already matches the digest. A unit the capture left unchanged is not listed and so is never run again.
 */
function pendingUnits(projectRoot, captured) {
  const listed = [...(captured?.held ?? []), ...(captured?.changed ?? [])];
  return listed.filter((unit) => !hasLabelForDigest(projectRoot, unit));
}

function spawnHost(hostBin, args, projectRoot, input) {
  return spawnSync(hostBin, args, {
    cwd: projectRoot,
    input,
    encoding: 'utf8',
    maxBuffer: MAX_BUFFER,
    windowsHide: true,
  });
}

/** The framed answer of a context-engine route, or null when the host gave none. */
function framedResult(run) {
  const line = (run.stdout ?? '').split('\n').find((text) => text.startsWith(CONTEXT_ENGINE_PREFIX));
  if (!line) return null;
  try {
    return JSON.parse(line.slice(CONTEXT_ENGINE_PREFIX.length)).result ?? null;
  } catch {
    return null;
  }
}

function contextEngineCall(hostBin, projectRoot, flags, body) {
  const run = spawnHost(
    hostBin,
    ['internal', 'context-engine', 'label', ...flags, '--protocol', String(CONTEXT_ENGINE_PROTOCOL)],
    projectRoot,
    `${JSON.stringify({ root: path.resolve(projectRoot), ...body })}\n`,
  );
  return framedResult(run);
}

/** The `data` of a `--json` envelope (or the object itself), or null when the output is not JSON. */
function envelopeData(stdout) {
  try {
    const parsed = JSON.parse(stdout);
    return parsed?.data ?? parsed;
  } catch {
    return null;
  }
}

/** The label object in an agent's summary: the whole text, a fenced block, or the outermost braces. */
export function parseLabelJson(summary) {
  if (typeof summary !== 'string') return null;
  const text = summary.trim();
  const fenced = /```(?:json)?\s*([\s\S]*?)```/.exec(text);
  const candidates = [text];
  if (fenced) candidates.push(fenced[1].trim());
  const open = text.indexOf('{');
  const close = text.lastIndexOf('}');
  if (open !== -1 && close > open) candidates.push(text.slice(open, close + 1));
  for (const candidate of candidates) {
    try {
      const value = JSON.parse(candidate);
      if (value && typeof value === 'object' && !Array.isArray(value)) return value;
    } catch {
      // try the next shape
    }
  }
  return null;
}

/** Labels one unit through the run door; answers null when labelled, else the reason it stays pending. */
function labelOne(hostBin, projectRoot, unit, executorId) {
  const ref = unitRef(unit);
  const prompt = contextEngineCall(hostBin, projectRoot, ['--prompt', ref], {});
  if (!prompt || prompt.ok !== true || typeof prompt.prompt !== 'string') {
    const why = prompt?.refusals?.[0]?.message ?? 'the label door gave no prompt';
    return `no prompt: ${why}`;
  }
  const args = ['run', prompt.prompt, '--capability', 'review', '--json'];
  if (executorId) args.push('--provider', executorId);
  const run = spawnHost(hostBin, args, projectRoot, '');
  if (run.error || run.status !== 0) {
    return `the run failed${run.error ? `: ${run.error.message}` : ` (exit ${run.status})`}`;
  }
  const data = envelopeData(run.stdout ?? '');
  const summary = data?.results?.at(-1)?.runResult?.agentClaim?.summary;
  const label = parseLabelJson(summary);
  if (!label) return 'the answer is not a label object';
  // The writer is the channel (no --as flag: agent), never a field of the body.
  delete label.writer;
  const stored = contextEngineCall(hostBin, projectRoot, [], { unit: ref, label });
  if (!stored || stored.ok !== true) {
    const first = stored?.refusals?.[0];
    return `the label door refused it: ${first ? `${first.code}: ${first.message}` : 'no answer'}`;
  }
  return null;
}

/**
 * Relabels the pending units of one capture. `decide --for review` is asked once; only an `out-of-process` answer
 * runs anything (one read-only run per pending unit, sequential, each under the run door's own timeout). Any other
 * answer writes nothing and prints one line per pending unit saying how an agent session labels it inline.
 * A unit that cannot be labelled stays pending and is reported; setup still succeeds.
 *
 * @param {string} projectRoot
 * @param {object} captured the `result` of `fgos internal outside-text capture`
 * @param {{ write?: (line: string) => void }} [options] where the lines go (default: stdout)
 * @returns {{ labelled: string[], pending: string[], lines: string[] }}
 */
export function relabelPending(projectRoot, captured, { write = (line) => process.stdout.write(`${line}\n`) } = {}) {
  const pending = pendingUnits(projectRoot, captured);
  const result = { labelled: [], pending: [], lines: [] };
  if (pending.length === 0) return result;
  const emit = (line) => {
    result.lines.push(line);
    write(line);
  };
  const awaiting = (units) => {
    for (const unit of units) {
      result.pending.push(unitRef(unit));
      emit(awaitsLine(unitRef(unit)));
    }
  };

  const hostBin = resolveHostBin(projectRoot);
  const decided = hostBin
    ? envelopeData(spawnHost(hostBin, ['dispatch', 'decide', '--for', 'review', '--json'], projectRoot, '').stdout ?? '')
    : null;
  if (!hostBin || decided?.mechanism !== 'out-of-process') {
    awaiting(pending);
    return result;
  }
  for (const unit of pending) {
    const ref = unitRef(unit);
    const why = labelOne(hostBin, projectRoot, unit, decided.executorId);
    if (why === null) {
      result.labelled.push(ref);
      continue;
    }
    result.pending.push(ref);
    emit(`outside unit ${ref} stays pending (${why}); label it inline: fgos internal context-engine label --prompt ${ref}`);
  }
  return result;
}
