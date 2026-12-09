// rotate.mjs -- the rule steps and lineage files of a head rotation: what a stop may carry (`checkStopFacts`, `checkMeasure`),
// the rotation id the successor echoes, the one-rotation-per-lineage lock, the stop trace, the host's logged-out fact and
// the lineage files (`rotation.json`, `answered.json`, `incidents.jsonl`, `rotation.log`, `request-<id>.json`) under
// `.fgos/runtime/session-rotation/<persona>-<name>/`.
//
// The replace-and-restart executor (`rotateHeadSession`, the detached entry) lives in `src/session-host/head-start.mjs`; the request
// entry (`requestRotation`) and the successor's answer record (`markSuccessorAnswered`) live in `src/session-host/head-request.mjs`.
// This module imports nothing from the Session Host.

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { replaceDurably } from '../native/door.mjs';
import { judge } from '../native/process-identity.mjs';
import { acquireSync, createLockScope, probe } from '../holder-lock/index.mjs';
import { HANDOFF_REASONS } from './handoff-store.mjs';
import { resolveActiveHostBin, routeEnv } from '../native/host-bin-path.mjs';
import { fgosDirFromRoot } from '../convention/fgos-file-registry.mjs';

// Sleep writes a handoff but stops the head; it must never launch a rotation successor.
export const ROTATION_REASONS = Object.freeze(HANDOFF_REASONS.filter((reason) => reason !== 'sleep'));
/** The reason of a stop that measured below soft: nothing is rotated, the stop is only recorded. */
export const NO_ROTATION_REASON = 'none';
export const STOP_TRACE_FILE = 'stop-trace.jsonl';
const TRACE_MAX_BYTES = 256 * 1024;
const TRACE_KEEP_LINES = 500;
export const ROTATION_LOCK = 'session-rotation';
const FILE_MODE = 0o600;
export const MAX_TEXT = 8000;
export const MAX_LIST = 50;
const STOP_FACT_KEYS = ['sessionId', 'portfolio', 'delta', 'lastAssistantMessage', 'pendingQuestion', 'sessionCrons', 'backgroundTasks', 'quota'];
const CRON_FACT_KEYS = ['schedule', 'prompt', 'recurring'];
const TASK_FACT_KEYS = ['id', 'command', 'description'];

export class RotationError extends Error {
  constructor(code, message, extra = {}) {
    super(message);
    this.name = 'RotationError';
    this.code = code;
    Object.assign(this, extra);
  }
}

export const fail = (code, message) => { throw new RotationError(code, message); };

/** `{ sessionId?, portfolio?, delta?, lastAssistantMessage?, pendingQuestion?, sessionCrons?, backgroundTasks?, quota? }` checked and bounded; anything else is refused. */
export function checkStopFacts(facts) {
  if (facts === undefined || facts === null) return {};
  if (typeof facts !== 'object' || Array.isArray(facts)) fail('bad-stop-facts', 'stopFacts must be an object');
  const out = {};
  for (const [key, value] of Object.entries(facts)) {
    if (!STOP_FACT_KEYS.includes(key)) fail('bad-stop-facts', `unknown stop fact ${JSON.stringify(key)}`);
    if (key === 'portfolio') {
      if (!Array.isArray(value) || value.length > MAX_LIST || value.some((p) => typeof p !== 'string' || p === '' || p.length > 300)) fail('bad-stop-facts', `portfolio must be at most ${MAX_LIST} paths`);
    } else if (key === 'sessionCrons' || key === 'backgroundTasks') {
      if (!Array.isArray(value) || value.length > 20) fail('bad-stop-facts', `${key} must be an array of at most 20 entries`);
      const allowed = key === 'sessionCrons' ? CRON_FACT_KEYS : TASK_FACT_KEYS;
      for (const item of value) {
        if (!item || typeof item !== 'object' || Array.isArray(item)) fail('bad-stop-facts', `${key} entries must be objects`);
        for (const [field, val] of Object.entries(item)) {
          if (!allowed.includes(field)) fail('bad-stop-facts', `unknown ${key} entry field ${JSON.stringify(field)}`);
          if (field === 'recurring') {
            if (typeof val !== 'boolean') fail('bad-stop-facts', `${key} entry field recurring must be a boolean`);
          } else if (typeof val !== 'string' || val.length > MAX_TEXT) {
            fail('bad-stop-facts', `${key} entry field ${field} must be a string of at most ${MAX_TEXT} characters`);
          }
        }
      }
    } else if (key === 'quota') {
      if (!value || typeof value !== 'object' || Array.isArray(value)) fail('bad-stop-facts', 'quota must be an object');
      for (const [field, val] of Object.entries(value)) {
        if (!['weeklyUsed', 'resetsAt'].includes(field)) fail('bad-stop-facts', `unknown quota field ${JSON.stringify(field)}`);
        if (field === 'weeklyUsed') {
          if (typeof val !== 'number' || !Number.isFinite(val)) fail('bad-stop-facts', 'quota field weeklyUsed must be a number');
        } else if (field === 'resetsAt') {
          if (val !== null && (typeof val !== 'string' || val.length > MAX_TEXT)) {
            fail('bad-stop-facts', 'quota field resetsAt must be a string');
          }
        }
      }
      if (typeof value.weeklyUsed !== 'number' || !Number.isFinite(value.weeklyUsed)) {
        fail('bad-stop-facts', 'quota field weeklyUsed must be a number');
      }
    } else if (value !== null && (typeof value !== 'string' || value.length > MAX_TEXT)) {
      fail('bad-stop-facts', `${key} must be a string of at most ${MAX_TEXT} characters`);
    }
    out[key] = value;
  }
  return out;
}

const MEASURE_SOURCES = ['sidecar', 'transcript'];

/** What a stop measured and decided: `{ fraction, source, stale, decision }`, or null when it measured nothing. Anything else is refused. */
export function checkMeasure(measure) {
  if (measure === undefined) return undefined;
  if (measure === null || typeof measure !== 'object' || Array.isArray(measure)) fail('bad-measure', 'measure must be an object');
  const extra = Object.keys(measure).filter((k) => !['fraction', 'source', 'stale', 'decision'].includes(k));
  if (extra.length) fail('bad-measure', `unknown measure field ${JSON.stringify(extra[0])}`);
  const { fraction, source, stale, decision } = measure;
  if (fraction !== null && !(typeof fraction === 'number' && Number.isFinite(fraction) && fraction >= 0)) fail('bad-measure', 'fraction must be a number of at least 0, or null');
  if (source !== null && !MEASURE_SOURCES.includes(source)) fail('bad-measure', `source must be ${MEASURE_SOURCES.join(' or ')}, or null`);
  if (typeof stale !== 'boolean') fail('bad-measure', 'stale must be a boolean');
  if (typeof decision !== 'string' || decision === '' || decision.length > 60) fail('bad-measure', 'decision must be a string of 1 to 60 characters');
  return { fraction, source, stale, decision };
}

// ---- the token the answer must echo ---------------------------------------------------------------

const ROTATION_ID_PREFIX = 'Rotation id: ';
export const ROTATION_ID_PATTERN = /^[a-f0-9]{16}$/;

/** The line of a handoff that carries the rotation id; the successor reads its id from it and echoes it exactly. */
export const rotationIdLine = (id) => `${ROTATION_ID_PREFIX}${id}`;

/** The rotation id a handoff text carries, or null. */
export function rotationIdOf(handoffText) {
  const match = new RegExp(`^${ROTATION_ID_PREFIX}([a-f0-9]{16})$`, 'm').exec(String(handoffText));
  return match ? match[1] : null;
}

// ---- lineage files ---------------------------------------------------------------------------------

export const readJson = (file) => {
  try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch (err) {
    if (err.code === 'ENOENT' || err instanceof SyntaxError) return null;
    throw err;
  }
};
export const writeJson = (dir, file, value) => {
  fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
  replaceDurably(dir, file, `${JSON.stringify(value)}\n`, FILE_MODE);
};
export const incident = (dir, line) => {
  try {
    fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
    fs.appendFileSync(path.join(dir, 'incidents.jsonl'), `${JSON.stringify({ at: new Date().toISOString(), ...line })}\n`, { mode: FILE_MODE });
  } catch { /* the incident line is best effort; the returned reason is the record that matters */ }
};

/**
 * Appends one line for a stop to the lineage's `stop-trace.jsonl` (what the stop measured, decided and how the request
 * ended). Best effort like an incident line; the file is cut to its newest lines once it passes its byte bound.
 */
export function recordStopTrace(dir, line) {
  try {
    fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
    const file = path.join(dir, STOP_TRACE_FILE);
    fs.appendFileSync(file, `${JSON.stringify({ at: new Date().toISOString(), ...line })}\n`, { mode: FILE_MODE });
    if (fs.statSync(file).size > TRACE_MAX_BYTES) {
      const kept = fs.readFileSync(file, 'utf8').split('\n').filter(Boolean).slice(-TRACE_KEEP_LINES);
      replaceDurably(dir, STOP_TRACE_FILE, `${kept.join('\n')}\n`, FILE_MODE);
    }
  } catch { /* the trace is best effort; the rotation itself never depends on it */ }
}

/** The newest measured fraction in append order, ignoring unmeasured or torn trace lines. Reads only. */
export function latestContextFraction(dir) {
  let text;
  try { text = fs.readFileSync(path.join(dir, STOP_TRACE_FILE), 'utf8'); } catch (err) {
    if (err.code === 'ENOENT') return null;
    throw err;
  }
  for (const line of text.split('\n').reverse()) {
    let fraction;
    try { ({ fraction } = JSON.parse(line)); } catch { continue; }
    if (typeof fraction === 'number' && Number.isFinite(fraction) && fraction >= 0) return fraction;
  }
  return null;
}

// ---- default ports ---------------------------------------------------------------------------------

const lockParams = (projectRoot, persona, name) => ({ fgosDir: fgosDirFromRoot(projectRoot), id: `${persona}-${name}` });

/** Whether a rotation of this lineage holds its lock right now (a shared try on the lock file; nothing is taken). */
export function rotationHolds({ projectRoot, persona, name }) {
  return probe(ROTATION_LOCK, lockParams(projectRoot, persona, name)).result === 'held';
}

/** The lock of one lineage, taken without waiting: `{ release }` or null when a rotation already holds it. */
export function takeLock({ projectRoot, persona, name }) {
  const answer = acquireSync(createLockScope(ROTATION_LOCK), ROTATION_LOCK, lockParams(projectRoot, persona, name));
  return answer.result === 'acquired' ? { release: () => answer.handle.release() } : null;
}

/**
 * Whether the host's one activity classifier calls the head `role` logged out: `session read <role> --json` through the
 * active host binary, true only when its `activity` is `logged-out`. A missing host, a refusal, an unreadable answer or
 * any other activity is false. `run` and `resolveBin` are the test seams.
 */
export function hostSaysLoggedOut(role, projectRoot, { run = spawnSync, resolveBin = resolveActiveHostBin } = {}) {
  try {
    const { bin } = resolveBin({ cwd: projectRoot });
    if (!bin) return false;
    const out = run(bin, ['session', 'read', role, '--lines', '1', '--json'], { cwd: projectRoot, env: routeEnv(), encoding: 'utf8', timeout: 20_000 });
    if (out.error || out.status !== 0) return false;
    const answer = JSON.parse(out.stdout);
    return (answer?.data ?? answer)?.activity === 'logged-out';
  } catch { return false; }
}

/** Malformed and legacy records are not process identities and must never reach the native judge. */
export function executorVerdict(pending, ports) {
  const record = pending?.executor;
  if (!record || !Number.isInteger(record.pid) || record.pid <= 0 || typeof record.startTime !== 'string' || !record.startTime) return 'unknown';
  return (ports.judge ?? judge)(record);
}

