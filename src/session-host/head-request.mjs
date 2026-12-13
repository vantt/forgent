// head-request.mjs -- a head session asks the host for a verb through its one request socket.
//
// A confined head cannot reach herdr, so it cannot start another session itself, and it cannot write the rotation
// files either. Its own run supervisor listens on one socket that the sandbox gets read-only
// (`packages/run-supervisor/contracts/head-request.v1.json`), checks who asks and what the role may ask for, and runs
// the verb outside the sandbox through `fgos internal head-request`, which execs `runHeadRequest` below. Both ends of
// the transport live here: the client the head calls lives in `head-request-client.mjs`; here are the one branch a caller
// uses per verb (`startHead`, `rotateHead`: through the socket when confined, otherwise straight into the use case)
// and the payload entry the supervisor's route child runs. `startHeadSession` stays the one place a head is started
// and `requestRotation` the one entry that asks for a rotation; the socket is only a way to reach them.

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { CONFINED_MARKER_ENV, readConfig } from '../config/facade.mjs';
import { HEAD_REQUEST_SOCKET_ENV } from './head-grants.mjs';
import { headPersonas } from './head-grants.mjs';
import { HEAD_ANSWERED_VERB, HEAD_LAND_VERB, HEAD_METRICS_RECORD_VERB, HEAD_QUESTIONS_ACK_VERB, HEAD_QUESTIONS_ANSWER_VERB, HEAD_QUESTIONS_ASK_VERB, HEAD_QUESTIONS_CANCEL_VERB, HEAD_REQUEST_RESULT_VERB, HEAD_RESTORE_VERB, HEAD_ROTATE_VERB, HEAD_RUN_VERB, HEAD_START_VERB, HEAD_STOP_VERB, HEAD_SUPERVISOR_DONE_VERB, HEAD_WORKTREE_CREATE_VERB, HEAD_FGOS_VERB, MAX_REQUEST_BYTES, PROTOCOL, requestHead, requestHeadRotate, requestHeadStart } from './head-request-client.mjs';
import { assertHeadArgs, checkRequest, headRoleOf, lineageDirOf, resolveOrphan, startHeadSession } from './head-start.mjs';
import { HeadPlanError, discussionBranchOf, discussionOfHead, isPlanHeadName, planOfHead, taskOfHead } from './head-plan.mjs';
import { listHeads } from './head-list.mjs';
import { stopHeadSession } from './head-stop.mjs';
import { activeReleaseEntry, envForRelease, spawnDetachedCli } from '../native/spawn-detached-fgos.mjs';
import { identityDoor, launcherEnv } from '../identity/session-identity.mjs';
import { judge, observe, selfRecord } from '../native/process-identity.mjs';
import { fgosDirFromRoot } from '../convention/fgos-file-registry.mjs';
import { assignmentDir, readStoredUnitSummary, unitRunFacts } from '../native/execution-door.mjs';
import { installOnce, nativeDoor, replaceDurably } from '../native/door.mjs';
import { MAX_TEXT, NO_ROTATION_REASON, ROTATION_ID_PATTERN, fail, incident, readJson, recordStopTrace, rotationHolds, writeJson } from '../session-rotation/rotate.mjs';
import { redactText } from '../session-rotation/handoff-store.mjs';
import { formatLockDurationMs } from '../holder-lock/format-lock-duration.mjs';

export const HEAD_SUPERVISOR_WIDEN_VERB = 'supervisor widen';

const canonicalizeWriteEntry = (raw) => nativeDoor().writeScope('canonicalize', { raw });
const matchesWriteScope = (candidate, scope) => nativeDoor().writeScope('matches', { path: candidate, scope });
// The run-state store is never inside a plain scope; a literally listed tracked `.fgos` file is, through this matcher.
const matchesWriteScopeIncludingStore = (candidate, scope) => nativeDoor().writeScope('matchesIncludingStore', { path: candidate, scope });

const confined = (env) => env[CONFINED_MARKER_ENV] === '1';
// `projectRoot` is a path or a function that finds it; only the unconfined branch resolves it, because the lookup probes
// git and writes under the state root, which a sandbox keeps read-only.
const rootOf = (projectRoot) => (typeof projectRoot === 'function' ? projectRoot() : projectRoot);

/**
 * The one door to start a head, whoever asks. A confined session (`FGOS_CONFINED=1`, which the launch door sets in
 * every sandboxed agent) sends the request through its socket; anyone else calls `startHeadSession` directly. The
 * confinement fact is that marker alone, never the socket variable or a masked path: a confined worker has no socket
 * and is refused `no-request-socket`. `args` is `{ persona, name, beside?, forQuestion?, projectRoot? }`; `projectRoot` (a path or a resolver function) is used only
 * outside the sandbox (the supervisor starts a confined caller's head in its own project).
 */
export async function startHead({ persona, name, beside = null, forQuestion = null, projectRoot } = {}, { env = process.env, ports = {}, request = requestHeadStart } = {}) {
  if (confined(env)) {
    return request({ persona, name, ...(beside ? { beside } : {}), ...(forQuestion ? { forQuestion } : {}) }, { socketPath: env[HEAD_REQUEST_SOCKET_ENV] });
  }
  return startHeadSession({ persona, name, beside, forQuestion, projectRoot: rootOf(projectRoot) }, ports);
}

/**
 * The one door to ask for a rotation, whoever asks: a confined head sends `session rotate` through its socket, anyone else
 * calls `requestRotation` directly (`projectRoot` is then required). Returns `{ started, ... }` as `requestRotation` does.
 */
export async function rotateHead({ persona, name, reason, stopFacts, projectRoot } = {}, { env = process.env, ports = {}, request = requestHeadRotate } = {}) {
  if (confined(env)) {
    return request({ persona, name, reason, ...(stopFacts ? { stopFacts } : {}) }, { socketPath: env[HEAD_REQUEST_SOCKET_ENV] });
  }
  return requestRotation({ persona, name, reason, stopFacts, projectRoot: rootOf(projectRoot) }, ports);
}

/** A confined read uses the existing argv request window; its permission stays the host's decision. */
export async function listHeadSessions({ projectRoot } = {}, { env = process.env, ports = {}, request = requestHead } = {}) {
  if (confined(env)) return request(HEAD_FGOS_VERB, { argv: ['session', 'list', '--json'] }, { socketPath: env[HEAD_REQUEST_SOCKET_ENV] });
  return listHeads({ projectRoot: rootOf(projectRoot) }, ports);
}

// ---- the payload entry the supervisor's route child runs ------------------------------------------

const emit = (line) => process.stdout.write(`${JSON.stringify({ v: 1, protocol: PROTOCOL, ...line })}\n`);

function readEnvelope(runDir) {
  const envelope = JSON.parse(fs.readFileSync(path.join(runDir, 'envelope.json'), 'utf8'));
  if (envelope?.v !== 3 || typeof envelope.cwd !== 'string' || envelope.session == null) throw Object.assign(new Error('the envelope is not a session attempt'), { code: 'envelope-invalid' });
  return envelope;
}

const badArgs = (message) => Object.assign(new Error(message), { code: 'bad-args' });

function exactKeys(args, allowed) {
  for (const key of Object.keys(args)) if (!allowed.includes(key)) throw badArgs(`unknown argument ${JSON.stringify(key)}`);
}

/** A lineage verb names `persona` and `name`; they must spell the envelope's own role, so a head acts on its lineage only. */
function ownLineage(args, envelope) {
  if (headRoleOf(args.persona, args.name) !== envelope.session.role) {
    throw Object.assign(new Error(`persona and name do not name this session's role ${envelope.session.role}`), { code: 'role-mismatch' });
  }
}

/** Slightly under the supervisor's 60 s verb bound, so this error, not a kill, is what the head reads. */
const QUESTIONS_TIMEOUT_MS = 55_000;

/**
 * The `questions *` verbs are served by the host: `fgos internal head-questions --run-dir <dir>` reads the envelope
 * itself, takes the asker from it and runs the question use case, so this payload carries the request and nothing
 * else. Returns the route's `data`; a refusal throws with the route's own code.
 */
function callHeadQuestions({ hostBin, runDir, cwd, request }) {
  const run = spawnSync(hostBin, ['internal', 'head-questions', '--run-dir', runDir], {
    input: JSON.stringify({ v: 1, verb: request.verb, args: request.args }), cwd, encoding: 'utf8', timeout: QUESTIONS_TIMEOUT_MS, maxBuffer: MAX_REQUEST_BYTES,
  });
  const lastLine = (run.stdout ?? '').trim().split('\n').filter(Boolean).pop() ?? '';
  let line;
  try { line = JSON.parse(lastLine); } catch { line = null; }
  if (line?.result === 'done') return line.data ?? {};
  if (line?.result === 'error') throw Object.assign(new Error(String(line.message ?? 'refused')), { code: String(line.code ?? 'internal') });
  throw Object.assign(new Error(run.error ? String(run.error.message) : `the questions route ended with exit ${run.status}`), { code: 'internal' });
}

// ---- ticket verbs, `request result`, and the host verbs ---------------------------------------------

const ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;
const REF_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._/-]{0,199}$/;
const SELF_PATH = fileURLToPath(import.meta.url);
const HOST_VERB_TIMEOUT_MS = 55_000;
/** A reply frame holds 65536 bytes with its own envelope; a host answer over this is refused rather than lost. */
const HOST_ANSWER_MAX_BYTES = 60_000;
const RESULT_WAIT_MAX_S = 110;
/** Under the 60 s route child bound: the socket route's own wait cap. */
const ROUTE_RESULT_WAIT_MAX_S = 50;
const RESULT_POLL_MS = 200;
const RESULT_STATUS_INTERVAL_MS = 10_000;
const RESULT_MAX_CHARS = 20_000;
const LIST_MAX = 50;
const RUNNER_TIMEOUT_MS = 2 * 60 * 60 * 1000;
const STOP_WAIT_MS = 15_000;
const STOP_GRACE_MS = 1_000;

/** A value that becomes one argv token of a host verb must not read as an option: refused `bad-args` when it starts with `-`. */
const noDash = (key, value) => {
  if (typeof value === 'string' && value.startsWith('-')) throw badArgs(`${key} must not start with "-"`);
};
const isStringArray = (v) => Array.isArray(v) && v.every((x) => typeof x === 'string' && x !== '');
const roleErr = (message) => Object.assign(new Error(message), { code: 'role-mismatch' });
const personaOf = (envelope) => envelope.session.persona ?? null;

/** A plain project-relative path: no empty, `.` or `..` segment, not absolute. */
const plainEntry = (p) => typeof p === 'string' && p !== '' && !path.isAbsolute(p) && !p.includes('\\') && !p.includes(',') && !p.split('/').some((seg) => seg === '..');
const plainRelative = (p) => typeof p === 'string' && p !== '' && !path.isAbsolute(p) && !p.includes('\\') && !p.includes(',') && !p.split('/').some((seg) => seg === '' || seg === '.' || seg === '..');
const inGrant = (p, writes) => plainRelative(p) && writes.some((w) => p === w || p.startsWith(`${w.replace(/\/+$/, '')}/`));
const hasGlob = (segment) => segment.includes('*');

/**
 * Whether the footprint entry `f` contains every path the requested write entry `e` can name. A literal `e` is asked of the
 * repo's write-scope matcher itself. A glob `e` is contained when `f` is a plain path above its first glob, when `f` is a
 * plain prefix followed by one trailing `**`, or when `f` is the same entry; a glob that only looks alike (`src/*` against
 * `src/**`) never covers it.
 */
function entryWithin(e, f) {
  const es = canonicalizeWriteEntry(e).split('/');
  const fs_ = canonicalizeWriteEntry(f).split('/');
  if (!es.some(hasGlob)) return matchesWriteScope(es.join('/'), [f]);
  if (es.join('/') === fs_.join('/')) return true;
  const firstGlob = fs_.findIndex(hasGlob);
  const prefix = firstGlob === -1 ? fs_ : fs_.slice(0, firstGlob);
  const openEnded = firstGlob === -1 || (firstGlob === fs_.length - 1 && fs_[firstGlob] === '**');
  return openEnded && prefix.length <= es.length && prefix.every((seg, k) => seg === es[k]);
}

/**
 * The write scope to forward for a requested entry, or null when the footprint does not cover it. Every write-scope consumer
 * reads a literal entry as its whole subtree, so a literal the footprint covers only as a path (not as a subtree) is replaced
 * by the covering footprint entry itself: the run's scope never reaches past the footprint.
 */
const scopeFor = (p, footprint) => {
  if (!plainEntry(p)) return null;
  try {
    if (p.includes('*')) return footprint.some((f) => entryWithin(p, f)) ? p : null;
    const literal = canonicalizeWriteEntry(p);
    if (literal === '.fgos' || literal.startsWith('.fgos/')) return footprint.some((f) => matchesWriteScopeIncludingStore(literal, [f])) ? p : null;
    if (footprint.some((f) => matchesWriteScope(literal, [f]) && matchesWriteScope(`${literal}/x`, [f]))) return p;
    return footprint.find((f) => matchesWriteScope(literal, [f])) ?? null;
  } catch (err) {
    // A missing addon is an install fault, not a refused entry: let it name itself.
    if (String(err?.code ?? '').startsWith('git-addon-')) throw err;
    return null;
  }
};

/**
 * The caller's plan: `{ dir, footprint }`. The footprint a land or a run is held to is the plan's effective one, which the
 * Rust host answers (`supervisor footprint`: `plan.md` at the trunk tip plus the widens waiting for their phase's land); it
 * is never joined here. `ports.planOf` replaces the whole read in a test.
 */
const planOfCaller = async (envelope, projectRoot, ports) => {
  if (ports.planOf) return ports.planOf(projectRoot, personaOf(envelope), envelope.session.name);
  const plan = await planOfHead(projectRoot, personaOf(envelope), envelope.session.name, ports.plan ?? {});
  const answer = hostCall({ envelope, projectRoot, argv: ['supervisor', 'footprint', plan.dir, '--json'] }, ports);
  if (!Array.isArray(answer?.footprint) || !answer.footprint.every((entry) => typeof entry === 'string')) {
    throw Object.assign(new Error(`the host answered no footprint for plan ${plan.dir}`), { code: 'host-output-unreadable' });
  }
  return { ...plan, footprint: answer.footprint };
};
const discussionOfCaller = (envelope, projectRoot, ports, branch) => (ports.discussionOf ?? ((root, persona, name, onBranch) => discussionOfHead(root, persona, name, { ...(ports.discussion ?? ports.plan ?? {}), ...(onBranch === undefined ? {} : { branch: onBranch }) })))(projectRoot, personaOf(envelope), envelope.session.name, branch);

function hostBinOf(envelope) {
  const hostBin = envelope.requestHostBin ?? envelope.hostBin;
  if (typeof hostBin !== 'string' || hostBin === '') throw Object.assign(new Error('the request names no host binary'), { code: 'envelope-invalid' });
  return hostBin;
}

const lastJsonLine = (text) => {
  const whole = String(text ?? '').trim();
  // A host verb's `--json` answer is one pretty-printed document; the route lines (questions, tests) are one line each.
  try { const v = JSON.parse(whole); if (v !== null && typeof v === 'object') return v; } catch { /* more than one document: read it line by line */ }
  for (const line of whole.split('\n').reverse()) {
    try { const v = JSON.parse(line); if (v !== null && typeof v === 'object') return v; } catch { /* not the JSON line */ }
  }
  return null;
};

/**
 * Runs one host verb inside the verb limit and returns its JSON `data` (or the whole line). A non-zero exit throws with the
 * line's own `code` (or `host-failed`); `input` is the verb's stdin; `ports.hostCall({ hostBin, cwd, argv, input? })` replaces the process in a test.
 */
function hostCall({ envelope, projectRoot, argv, input }, ports) {
  const call = { hostBin: hostBinOf(envelope), cwd: projectRoot, argv, ...(input === undefined ? {} : { input }) };
  const run = ports.hostCall ? ports.hostCall(call) : spawnSync(call.hostBin, argv, { cwd: projectRoot, encoding: 'utf8', timeout: HOST_VERB_TIMEOUT_MS, maxBuffer: MAX_REQUEST_BYTES, ...(input === undefined ? {} : { input }) });
  const line = lastJsonLine(run.stdout);
  if (run.status === 0) {
    if (line === null) throw Object.assign(new Error('the host verb printed no JSON document'), { code: 'host-output-unreadable' });
    const data = line.data ?? line;
    const size = Buffer.byteLength(JSON.stringify(data));
    if (size > HOST_ANSWER_MAX_BYTES) throw Object.assign(new Error(`the host verb answered ${size} bytes, over the ${HOST_ANSWER_MAX_BYTES} one reply carries`), { code: 'reply-too-large' });
    return data;
  }
  const { code, message } = refusalOf(run, line);
  throw Object.assign(new Error((message ?? run.error?.message ?? `the host verb ended with exit ${run.status}`).slice(0, 500)), { code: code ?? 'host-failed' });
}

/**
 * The host's refusal of a failed run: its JSON line's `code`/`message` (also under `error`), else the last stderr line
 * `fgos: <message> [<code>]` or `fgos: <code>: <message>` or `fgos: <message>` the host prints with nothing on stdout
 * (the "invocation fault recorded" note after it is not the refusal). A field the host did not give is undefined.
 */
function refusalOf(run, line) {
  const printed = String(run.stderr ?? '').split('\n').filter((l) => l.startsWith('fgos: ') && !l.startsWith('fgos: invocation fault recorded')).pop()?.slice(6).trim();
  const bracketed = printed === undefined ? null : /^(.*) \[([a-z][a-z0-9-]*)\]$/.exec(printed);
  const prefixed = printed === undefined || bracketed ? null : /^([a-z][a-z0-9-]*): (.*)$/.exec(printed);
  const code = line?.code ?? line?.error?.code ?? bracketed?.[2] ?? prefixed?.[1];
  const message = line?.message ?? line?.error?.message ?? bracketed?.[1] ?? prefixed?.[2] ?? printed;
  return { code: /^[a-z][a-z0-9-]*$/.test(code ?? '') ? code : undefined, message: typeof message === 'string' && message !== '' ? message : undefined };
}

// -- tickets

/** A failed ticket keeps the host's reason, bounded: the message at most this many characters, the stderr tail this many lines and characters. */
const FAILURE_MESSAGE_MAX_CHARS = 1024;
const STDERR_TAIL_LINES = 12;

const HEAD_ROLE_PATTERN = /^head:[a-z][a-z0-9-]*$/;
const ticketDirOf = (projectRoot, role) => {
  if (typeof role !== 'string' || !HEAD_ROLE_PATTERN.test(role)) throw Object.assign(new Error(`${JSON.stringify(role)} is not a head role`), { code: 'bad-role' });
  return path.join(fgosDirFromRoot(projectRoot), 'runtime', 'head-tickets', role.replace(/^head:/, ''));
};

function writeTicket(file, ticket, { exclusive = false } = {}) {
  const dir = path.dirname(file);
  fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
  const bytes = `${JSON.stringify(ticket)}\n`;
  if (!exclusive) {
    replaceDurably(dir, path.basename(file), bytes, 0o600);
  } else if (installOnce(dir, path.basename(file), bytes, 0o600) === 'already-exists') {
    throw Object.assign(new Error(`ticket ${ticket.id} already exists`), { code: 'ticket-used' });
  }
}

const readTicketFile = (file) => {
  try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch (err) {
    if (err.code === 'ENOENT' || err instanceof SyntaxError) return null;
    throw err;
  }
};

function spawnRunner({ ticketFile, cwd }) {
  const env = { ...process.env };
  delete env.FGOS_DISPATCH_DEPTH;
  return spawnDetachedCli({ args: ['--ticket', ticketFile], cliPath: SELF_PATH, cwd, env });
}

function spawnStopSelf({ persona, name, projectRoot }) {
  return spawnDetachedCli({ args: ['--stop-self', '--persona', persona, '--name', name, '--project-root', projectRoot, '--wait-pid', String(process.pid)], cliPath: SELF_PATH, cwd: projectRoot });
}

/**
 * Writes the ticket of a long verb and starts its detached runner; answers at once. The request id is the ticket id; a
 * second ticket with the same id is `ticket-used`. The runner (`runTicket`) is the file's only writer after this.
 */
function startTicket({ id, verb, argv, envelope, projectRoot, ports }) {
  if (typeof id !== 'string' || !ID_PATTERN.test(id)) throw badArgs('the request id is not a ticket id');
  const file = path.join(ticketDirOf(projectRoot, envelope.session.role), `${id}.json`);
  const ticket = { id, verb, state: 'running', runner: null, startedAt: new Date().toISOString(), hostBin: hostBinOf(envelope), argv, cwd: projectRoot };
  writeTicket(file, ticket, { exclusive: true });
  const started = (ports.spawnRunner ?? spawnRunner)({ ticketFile: file, cwd: projectRoot });
  if (!started?.pid) {
    writeTicket(file, { ...ticket, state: 'failed', code: 'spawn-failed', endedAt: new Date().toISOString() });
    throw Object.assign(new Error(`the runner of ticket ${id} did not start: ${started?.error ?? 'no pid'}`), { code: 'spawn-failed' });
  }
  // The runner's identity is on the ticket before the reply, so a runner that dies at once still reads `failed`/`runner-gone`.
  const identity = (ports.observe ?? observe)(started.pid);
  const current = readTicketFile(file);
  if (identity && current?.state === 'running' && !current.runner) writeTicket(file, { ...current, runner: identity });
  return { ticket: id, state: 'running' };
}

/** Whether a `session start` is a planner that claims a discussion or a backlog row before launch (a draft plan, a shaper and every other persona claim nothing). A task that does not resolve is the inline start's refusal to give. */
async function claimsItem({ persona, name, beside, projectRoot, ports }) {
  if (persona !== 'planner' || typeof name !== 'string' || beside) return false;
  try {
    const task = await (ports.taskOfHead ?? ((root, p, n) => taskOfHead(root, p, n, { planOfHead: ports.planOfHead })))(projectRoot, persona, name);
    return task?.kind === 'discussion' || task?.kind === 'backlog';
  } catch { return false; }
}

async function landVerb({ args, envelope, projectRoot, id, ports }) {
  exactKeys(args, ['branch', 'paths', 'tests', 'message']);
  const { branch, paths, tests, message } = args;
  if ((branch === undefined) === (paths === undefined)) throw badArgs('exactly one of branch and paths');
  if (tests !== undefined && !isStringArray(tests)) throw badArgs('tests must be an array of strings');
  if (message !== undefined && (typeof message !== 'string' || message === '')) throw badArgs('message must be a non-empty string');
  noDash('branch', branch);
  noDash('message', message);
  for (const t of tests ?? []) noDash('tests', t);
  for (const p of Array.isArray(paths) ? paths : []) noDash('paths', p);
  const argv = ['land', '--json'];
  const writes = envelope.session.writes ?? [];
  const persona = personaOf(envelope);
  const lead = persona === 'lead';
  const shaper = persona === 'shaper';
  if (branch !== undefined) {
    if (typeof branch !== 'string' || !REF_PATTERN.test(branch)) throw badArgs('branch must be a branch name');
    if (!lead && !shaper) throw Object.assign(new Error('only a lead lands a branch'), { code: 'land-branch-lead-only' });
    if (shaper) {
      const discussion = await discussionOfCaller(envelope, projectRoot, ports, branch);
      const ownBranch = discussionBranchOf(discussion.dir);
      if (branch !== ownBranch) {
        throw Object.assign(new Error(`branch ${JSON.stringify(branch)} is not this shaper's own discussion branch (${ownBranch})`), { code: 'land-branch-not-own' });
      }
      argv.push('--branch', branch, '--footprint', `plans/discussions/${discussion.dir}`);
    } else {
      const plan = await planOfCaller(envelope, projectRoot, ports);
      if (plan.footprint.length === 0) throw Object.assign(new Error(`plan ${plan.dir} has no footprint, so a branch has nothing to be held to`), { code: 'write-outside-footprint' });
      argv.push('--branch', branch, '--footprint', plan.footprint.join(','));
    }
  } else {
    if (!isStringArray(paths) || paths.length === 0) throw badArgs('paths must be a non-empty array of strings');
    if (message === undefined) throw badArgs('message is required with paths');
    for (const p of paths) {
      if (!inGrant(p, writes)) throw Object.assign(new Error(`${JSON.stringify(p)} lies outside the paths this role may write`), { code: 'path-outside-grant' });
    }
    argv.push('--paths', paths.join(','), '--message', message);
    if (lead) {
      // The land compares the plan files of its own commit with the trunk tip's footprint; the bound has to reach it.
      const plan = await planOfCaller(envelope, projectRoot, ports);
      if (plan.footprint.length === 0) throw Object.assign(new Error(`plan ${plan.dir} has no footprint, so a land has nothing to be held to`), { code: 'write-outside-footprint' });
      argv.push('--footprint', plan.footprint.join(','));
    }
  }
  for (const t of tests ?? []) argv.push('--test', t);
  return startTicket({ id, verb: HEAD_LAND_VERB, argv, envelope, projectRoot, ports });
}

async function widenVerb({ args, envelope, projectRoot, id, ports }) {
  const persona = personaOf(envelope);
  if (persona !== 'lead' && persona !== 'supervisor') throw roleErr('only a lead or the supervisor widens a plan footprint');

  exactKeys(args, ['plan', 'phase', 'path', 'paths', 'criterion']);

  const { plan: planArg, phase: phaseArg, criterion: criterionArg } = args;
  const paths = [];
  if (args.path !== undefined) {
    if (typeof args.path !== 'string') throw badArgs('path must be a string');
    paths.push(args.path);
  }
  if (args.paths !== undefined) {
    if (!Array.isArray(args.paths)) throw badArgs('paths must be an array of strings');
    paths.push(...args.paths);
  }

  if (planArg === undefined || planArg === null || planArg === '') throw badArgs('plan is required');
  if (typeof planArg !== 'string') throw badArgs('plan must be a string');
  noDash('plan', planArg);

  // A lead widens only its own plan; the supervisor widens any plan.
  const normalizedPlanArg = planArg.replace(/^plans\//, '').replace(/\/+$/, '');
  let planDir = normalizedPlanArg;
  if (persona === 'lead') {
    const callerPlan = await planOfCaller(envelope, projectRoot, ports);
    if (normalizedPlanArg !== callerPlan.dir) {
      throw Object.assign(new Error(`plan ${JSON.stringify(planArg)} is not this lead's own plan (${callerPlan.dir})`), { code: 'plan-not-own' });
    }
    planDir = callerPlan.dir;
  }

  if (phaseArg === undefined || phaseArg === null || phaseArg === '') throw badArgs('phase is required');
  if (typeof phaseArg !== 'string' && typeof phaseArg !== 'number') throw badArgs('phase must be a string or number');
  const phaseStr = String(phaseArg);
  if (phaseStr === '') throw badArgs('phase must be non-empty');
  noDash('phase', phaseStr);

  if (paths.length === 0) throw badArgs('at least one path is required');
  for (const p of paths) {
    if (!plainEntry(p)) throw badArgs(`invalid path entry ${JSON.stringify(p)}`);
    noDash('path', p);
  }

  if (criterionArg === undefined || criterionArg === null || criterionArg === '') throw badArgs('criterion is required');
  if (typeof criterionArg === 'string' && criterionArg.startsWith('-')) throw badArgs('criterion must not start with "-"');
  const criterionNum = typeof criterionArg === 'number' ? criterionArg : Number(criterionArg);
  if (!Number.isInteger(criterionNum) || criterionNum < 1) throw badArgs('criterion must be a positive integer at least 1');

  const hostArgv = ['supervisor', 'widen', planDir, '--phase', phaseStr];
  for (const p of paths) {
    hostArgv.push('--path', p);
  }
  hostArgv.push('--criterion', String(criterionNum), '--json');

  return startTicket({ id, verb: HEAD_SUPERVISOR_WIDEN_VERB, argv: hostArgv, envelope, projectRoot, ports });
}

/** The two coordinators; they share the stop rule and the `secretary.run.*` ceilings of their own run. */
const COORDINATORS = new Set(['secretary', 'supervisor']);
const TIERS = Object.freeze(['nano', 'mini', 'standard', 'advanced', 'flagship', 'frontier']);
const SECRETARY_RUN_DEFAULTS = Object.freeze({ maxMinutes: 15, tier: 'standard' });
const ceilingErr = (message) => Object.assign(new Error(message), { code: 'run-ceiling-exceeded' });

/** The ceilings of a secretary run: `secretary.run.maxMinutes` and `secretary.run.tier` of the project's effective config. */
function secretaryCeilings(projectRoot, ports) {
  if (ports.secretaryRun) return ports.secretaryRun(projectRoot);
  const run = readConfig({ projectRoot, sections: ['secretary'] }).value.secretary?.run ?? {};
  return { maxMinutes: run.maxMinutes ?? SECRETARY_RUN_DEFAULTS.maxMinutes, tier: run.tier ?? SECRETARY_RUN_DEFAULTS.tier };
}

/** Whether `dir` is a linked worktree of this project: absolute, not the project checkout, and its `.git` is the file a linked worktree has. */
function linkedWorktree(dir, projectRoot, ports) {
  if (ports.linkedWorktree) return ports.linkedWorktree(dir);
  if (!path.isAbsolute(dir) || path.resolve(dir) === path.resolve(projectRoot)) return false;
  try { return fs.statSync(path.join(path.resolve(dir), '.git')).isFile(); } catch { return false; }
}

/** The run flags a head's frame carries through to the host verb as they are: key, then its `--flag`. */
const RUN_PASSTHROUGH_KEYS = ['sync', 'plan', 'phase', 'timeout', 'effort'];

function pushPassthrough(argv, args, skip = []) {
  for (const key of RUN_PASSTHROUGH_KEYS) {
    if (skip.includes(key) || args[key] === undefined) continue;
    if (typeof args[key] !== 'string' || args[key] === '') throw badArgs(`${key} must be a non-empty string`);
    noDash(key, args[key]);
    argv.push(`--${key}`, args[key]);
  }
}

/**
 * The secretary's own run: one unit built from a prompt, read-only unless it writes into a linked worktree, held to the
 * ceilings of `secretary.run.*` (time and tier; a request may ask for less, never more). Its provider and capability
 * are the runner's choice, not hers, and a unit file or several units are not hers to run.
 */
function secretaryRunArgv({ args, projectRoot, ports }) {
  if (args.unit !== undefined || args.units !== undefined) throw Object.assign(new Error('a secretary run is one unit built from a prompt'), { code: 'run-one-unit' });
  exactKeys(args, ['prompt', 'writes', 'worktree', 'maxMinutes', 'tier', ...RUN_PASSTHROUGH_KEYS]);
  if (typeof args.prompt !== 'string' || args.prompt === '') throw badArgs('prompt must be a non-empty string');
  noDash('prompt', args.prompt);
  const ceilings = secretaryCeilings(projectRoot, ports);
  // `--timeout <N>m` from the command line is the same ask as maxMinutes, held to the same ceiling.
  let askedMinutes = args.maxMinutes;
  if (args.timeout !== undefined) {
    const m = typeof args.timeout === 'string' ? /^(\d+)m$/.exec(args.timeout) : null;
    if (!m) throw badArgs('timeout must be whole minutes such as 30m');
    if (askedMinutes !== undefined) throw badArgs('timeout and maxMinutes name the same limit; send one');
    askedMinutes = Number(m[1]);
  }
  const minutes = askedMinutes ?? ceilings.maxMinutes;
  if (!Number.isInteger(minutes) || minutes < 1) throw badArgs('maxMinutes must be a whole number of minutes, at least 1');
  if (minutes > ceilings.maxMinutes) throw ceilingErr(`${minutes} minutes is over secretary.run.maxMinutes (${ceilings.maxMinutes})`);
  const tier = args.tier ?? ceilings.tier;
  if (!TIERS.includes(tier)) throw badArgs(`tier must be one of ${TIERS.join(', ')}`);
  if (TIERS.indexOf(tier) > TIERS.indexOf(ceilings.tier)) throw ceilingErr(`tier ${tier} is above secretary.run.tier (${ceilings.tier})`);
  if (args.writes !== undefined && !(isStringArray(args.writes) && args.writes.length > 0)) throw badArgs('writes must be a non-empty array of strings');
  if (args.worktree !== undefined && (typeof args.worktree !== 'string' || args.worktree === '')) throw badArgs('worktree must be a non-empty string');
  noDash('worktree', args.worktree);
  for (const p of args.writes ?? []) {
    noDash('writes', p);
    if (!plainEntry(p)) throw badArgs(`${JSON.stringify(p)} is not a plain project-relative path`);
  }
  if ((args.writes !== undefined || args.worktree !== undefined) && !(typeof args.worktree === 'string' && linkedWorktree(args.worktree, projectRoot, ports))) {
    throw Object.assign(new Error('a secretary run that writes, or names a worktree, needs worktree to be a linked worktree of this project'), { code: 'writes-need-linked-worktree' });
  }
  const argv = ['run', args.prompt, '--timeout', `${minutes}m`, '--override', JSON.stringify({ tier })];
  if (args.writes) argv.push('--writes', args.writes.join(','));
  if (args.worktree !== undefined) argv.push('--worktree', args.worktree);
  pushPassthrough(argv, args, ['timeout']);
  argv.push('--json');
  return argv;
}

async function runVerb({ args, envelope, projectRoot, id, ports }) {
  if (COORDINATORS.has(personaOf(envelope))) {
    return startTicket({ id, verb: HEAD_RUN_VERB, argv: secretaryRunArgv({ args, projectRoot, ports }), envelope, projectRoot, ports });
  }
  exactKeys(args, ['prompt', 'provider', 'capability', 'writes', 'worktree', ...RUN_PASSTHROUGH_KEYS]);
  if (personaOf(envelope) !== 'lead') throw roleErr('only a lead, the secretary or the supervisor runs');
  if (args.prompt === undefined) throw badArgs('prompt is required');
  for (const key of ['prompt', 'provider', 'capability', 'worktree']) {
    if (args[key] !== undefined && (typeof args[key] !== 'string' || args[key] === '')) throw badArgs(`${key} must be a non-empty string`);
    noDash(key, args[key]);
  }
  if (args.writes !== undefined && !isStringArray(args.writes)) throw badArgs('writes must be an array of strings');
  for (const p of args.writes ?? []) noDash('writes', p);
  // The prompt leads: the CLI parser reads a value after `--flag` as that flag's value, so `--json` goes last.
  const argv = ['run', args.prompt];
  let callerPlanDir;
  if (args.writes?.length) {
    const plan = await planOfCaller(envelope, projectRoot, ports);
    callerPlanDir = `plans/${plan.dir}`;
    const scopes = new Set();
    for (const p of args.writes) {
      const scope = scopeFor(p, plan.footprint);
      if (scope === null) throw Object.assign(new Error(`${JSON.stringify(p)} is outside the footprint of plan ${plan.dir}`), { code: 'write-outside-footprint' });
      scopes.add(scope);
    }
    argv.push('--writes', [...scopes].join(','));
  }
  if (args.provider !== undefined) argv.push('--provider', args.provider);
  if (args.capability !== undefined) argv.push('--capability', args.capability);
  if (args.worktree !== undefined) argv.push('--worktree', args.worktree);
  // A run that writes serves the caller's own plan: tag it so metrics group the run by plan without the lead
  // having to remember the flag. An explicit `plan` stays as given.
  pushPassthrough(argv, args);
  if (args.plan === undefined && callerPlanDir !== undefined) argv.push('--plan', callerPlanDir);
  argv.push('--json');
  return startTicket({ id, verb: HEAD_RUN_VERB, argv, envelope, projectRoot, ports });
}

const UNIT_RUN_ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/;

const unitRunIdOf = (json, depth = 0) => {
  if (json === null || typeof json !== 'object' || depth > 6) return null;
  let found = typeof json.unitRunId === 'string' && UNIT_RUN_ID_PATTERN.test(json.unitRunId) ? json.unitRunId : null;
  for (const value of Object.values(json)) found = unitRunIdOf(value, depth + 1) ?? found;
  return found;
};

const nonEmptyString = (v) => (typeof v === 'string' && v.trim() !== '' ? v.trim() : null);
const errorTextOf = (err) => nonEmptyString(typeof err === 'string' ? err : err?.message);

function runOutcomeReason(data) {
  const direct = nonEmptyString(data.infrastructureReason) ?? nonEmptyString(data.reason);
  if (direct) return direct;
  if (Array.isArray(data.results)) {
    for (const r of data.results) {
      if (r?.commit?.status === 'failed') {
        const commitReason = nonEmptyString(r.commit.reason);
        if (commitReason) return commitReason.startsWith('commit-failed:') ? commitReason : `commit-failed:${commitReason}`;
      }
      if (r?.seat === 'verify') {
        const vr = nonEmptyString(r.infrastructureReason);
        if (vr) return vr.startsWith('verify-') ? vr : `verify-${vr}`;
      }
      const outcomeReason = nonEmptyString(r?.runResult?.classification?.outcome?.reason)
        ?? nonEmptyString(r?.runResult?.classification?.failure?.code)
        ?? nonEmptyString(r?.refused?.reason);
      if (outcomeReason) return outcomeReason;
    }
  }
  if (data.started?.value === false) {
    const startedReason = nonEmptyString(data.started.reason);
    if (startedReason) return startedReason;
  }
  return null;
}

function runOutcomeMessage(data) {
  const direct = nonEmptyString(data.message)
    ?? errorTextOf(data.error)
    ?? nonEmptyString(data.infrastructureDetail);
  if (direct) return direct;
  if (Array.isArray(data.results)) {
    for (const r of data.results) {
      const msg = errorTextOf(r?.commit?.error)
        ?? nonEmptyString(r?.commit?.stderr)
        ?? errorTextOf(r?.error)
        ?? nonEmptyString(r?.refused?.detail)
        ?? nonEmptyString(r?.refused?.message)
        ?? nonEmptyString(r?.runResult?.classification?.failure?.message)
        ?? nonEmptyString(r?.runResult?.classification?.outcome?.detail)
        ?? nonEmptyString(r?.runResult?.agentClaim?.blocker)
        ?? errorTextOf(r?.runResult?.agentClaim?.error)
        ?? nonEmptyString(r?.runResult?.agentClaim?.summary);
      if (msg) return msg;
    }
  }
  if (Array.isArray(data.findings) && data.findings.length > 0) {
    const first = data.findings[0];
    return nonEmptyString(typeof first === 'string' ? first : first?.summary ?? first?.message ?? first?.detail ?? first?.title)
      ?? `${data.findings.length} finding(s)`;
  }
  return null;
}

/**
 * Extracts failure code and message when a failed run exits non-zero printing an outcome JSON document
 * (wrapped in `{ data }` or bare). A refusal JSON line keeps `refusalOf`'s own handling.
 */
function runOutcomeFailure(line) {
  if (!line || typeof line !== 'object' || line.result === 'error' || line.code || line.error?.code) return null;
  const data = typeof line.outcome === 'string'
    ? line
    : (line.data && typeof line.data === 'object' && !Array.isArray(line.data) && typeof line.data.outcome === 'string' ? line.data : null);
  if (!data || data.outcome === '') return null;
  const reason = runOutcomeReason(data);
  const code = reason ? `${data.outcome}:${reason}` : data.outcome;
  return { code, message: runOutcomeMessage(data) };
}

const WAKE_TIMEOUT_MS = 10_000;
/**
 * Session-identity variables a wake must not carry: the mailbox refuses a send to the caller's own session. The names
 * come from the identity door (the sender rule's env order plus the launcher scrub list), both decided by the Rust
 * crate; with no native door nothing extra is stripped.
 */
function sessionIdentityNames() {
  try {
    return [...new Set([...identityDoor().envOrder(), ...launcherEnv('wake').unset])];
  } catch {
    return [];
  }
}

/** Mails the owning head once that its ticket settled; a refused wake only adds `wake` to the ticket, never changing state or result. */
function wakeOwner(file, done, ports) {
  const line = `ticket ${done.id} (${done.verb}) ${done.state}${done.state === 'failed' && done.code ? `: ${done.code}` : ''}; read it with fgos request result ${done.id}`;
  const argv = ['mailbox', 'send', '--wake', '--to', `head:${path.basename(path.dirname(file))}`, '--', line];
  let refused = null;
  const env = { ...process.env, ...(ports.env ?? {}) };
  for (const name of ports.identityNames ?? sessionIdentityNames()) delete env[name];
  try {
    const sent = (ports.exec ?? spawnSync)(done.hostBin, argv, { cwd: done.cwd, env, encoding: 'utf8', timeout: WAKE_TIMEOUT_MS, maxBuffer: MAX_REQUEST_BYTES });
    if (sent?.error || sent?.status !== 0) refused = `refused:${sent?.error?.code ?? sent?.status ?? 'signal'}`;
  } catch (error) {
    refused = `refused:${error?.code ?? 'spawn-error'}`;
  }
  if (refused === null) return done;
  const withWake = { ...done, wake: refused };
  writeTicket(file, withWake);
  return withWake;
}

/**
 * The detached runner of one ticket (`head-request.mjs --ticket <file>`): records its own process identity, runs the host
 * verb to its end and rewrites the ticket `done` or `failed`. A `land` keeps the host's JSON, a `run` only its unitRunId.
 */
export function runTicket(file, ports = {}) {
  const ticket = readTicketFile(file);
  if (!ticket || ticket.state !== 'running') return null;
  writeTicket(file, { ...ticket, runner: (ports.selfRecord ?? selfRecord)() });
  const env = { ...process.env, ...(ports.env ?? {}) };
  delete env.FGOS_DISPATCH_DEPTH;
  // Names the ticket to the host verb (`<head folder>/<id>`, HEAD_TICKET_ENV in head_request_names.rs), so a refused land is recorded against it.
  env.FGOS_HEAD_TICKET = `${path.basename(path.dirname(file))}/${ticket.id}`;
  const progressFile = path.join(path.dirname(file), `${ticket.id}.progress`);
  env.FGOS_HEAD_TICKET_PROGRESS = progressFile;
  const run = (ports.exec ?? spawnSync)(ticket.hostBin, ticket.argv, { cwd: ticket.cwd, env, encoding: 'utf8', timeout: RUNNER_TIMEOUT_MS, maxBuffer: MAX_REQUEST_BYTES });
  const line = lastJsonLine(run.stdout);
  // Read after the verb ran: the host writes the progress file while it runs.
  const progressUnitRunId = ticket.verb === HEAD_RUN_VERB ? unitRunIdOf(readProgressFile(progressFile) ?? {}) : null;
  const ok = run.status === 0;
  const done = { ...ticket, runner: (ports.selfRecord ?? selfRecord)(), state: ok ? 'done' : 'failed', exit: run.status, endedAt: new Date().toISOString() };
  if (!ok) {
    const outcomeFailure = runOutcomeFailure(line);
    const refusal = refusalOf(run, line);
    if (outcomeFailure) {
      done.code = outcomeFailure.code;
      const message = outcomeFailure.message ?? refusal.message ?? run.error?.message ?? outcomeFailure.code;
      done.message = message.slice(0, FAILURE_MESSAGE_MAX_CHARS);
    } else {
      done.code = refusal.code ?? (ticket.verb === HEAD_RUN_VERB && run.status === 11 && line === null ? 'run-ended-without-outcome' : `exit-${run.status ?? 'signal'}`);
      const message = refusal.message ?? run.error?.message;
      if (message) done.message = message.slice(0, FAILURE_MESSAGE_MAX_CHARS);
    }
    const tail = String(run.stderr ?? '').trim().split('\n').slice(-STDERR_TAIL_LINES).join('\n').slice(-FAILURE_MESSAGE_MAX_CHARS);
    if (tail) done.stderrTail = tail;
  }
  if (ticket.verb === HEAD_RUN_VERB) {
    const unitRunId = unitRunIdOf(line);
    if (unitRunId ?? progressUnitRunId) done.unitRunId = unitRunId ?? progressUnitRunId;
  } else if (line !== null) {
    done.result = JSON.stringify(line).length > RESULT_MAX_CHARS ? { truncated: true } : line;
  }
  writeTicket(file, done);
  try { fs.rmSync(progressFile, { force: true }); } catch { /* best-effort cleanup of settled progress sidecar */ }
  return wakeOwner(file, done, ports);
}

/** The outcome of a run, read from its assignment record through the Unit-run readers: whether it exists, is settled, and its summary outcome. */
function assignmentOf(projectRoot, unitRunId) {
  const fgosDir = fgosDirFromRoot(projectRoot);
  const facts = unitRunFacts(fgosDir, unitRunId);
  const view = { dir: `.fgos/assignments/${unitRunId}`, present: facts.exists, settled: facts.settled };
  if (!facts.exists) return view;
  try {
    const text = readStoredUnitSummary(assignmentDir(fgosDir, unitRunId));
    const summary = text === null ? null : JSON.parse(text);
    if (summary !== null) {
      view.outcome = summary.outcome ?? null;
      if (summary.settledAt) view.settledAt = summary.settledAt;
    }
  } catch { /* an unreadable summary leaves the outcome out: only positive evidence is shown */ }
  return view;
}

const readProgressFile = (file) => {
  try {
    const parsed = JSON.parse(fs.readFileSync(file, 'utf8'));
    return parsed !== null && typeof parsed === 'object' && !Array.isArray(parsed) ? parsed : null;
  } catch {
    return null;
  }
};

/**
 * Counts other `*.progress` files under every `head-tickets` head folder whose sibling `<id>.json` ticket is still `running`,
 * whose `phase` is `slot-wait`, and whose `since` is strictly earlier than `ownProgress.since`. Unreadable files are ignored.
 */
function slotWaitAheadCount(ownProgressFile, ownProgress) {
  const ownSince = typeof ownProgress?.since === 'string' ? Date.parse(ownProgress.since) : NaN;
  if (!Number.isFinite(ownSince)) return 0;
  const ownResolved = path.resolve(ownProgressFile);
  const ticketsRoot = path.dirname(path.dirname(ownProgressFile));
  let dirs;
  try { dirs = fs.readdirSync(ticketsRoot, { withFileTypes: true }); } catch { return 0; }
  let count = 0;
  for (const entry of dirs) {
    if (!entry.isDirectory()) continue;
    const roleDir = path.join(ticketsRoot, entry.name);
    let files;
    try { files = fs.readdirSync(roleDir); } catch { continue; }
    for (const name of files) {
      if (!name.endsWith('.progress')) continue;
      const ticketId = name.slice(0, -'.progress'.length);
      if (!ID_PATTERN.test(ticketId)) continue;
      const candidate = path.join(roleDir, name);
      if (path.resolve(candidate) === ownResolved) continue;
      const siblingTicket = readTicketFile(path.join(roleDir, `${ticketId}.json`));
      if (siblingTicket?.state !== 'running') continue;
      const other = readProgressFile(candidate);
      if (other?.phase !== 'slot-wait') continue;
      const otherSince = typeof other.since === 'string' ? Date.parse(other.since) : NaN;
      if (Number.isFinite(otherSince) && otherSince < ownSince) count += 1;
    }
  }
  return count;
}

function ticketElapsedText(ticket, now) {
  const startMs = typeof ticket.startedAt === 'string' ? Date.parse(ticket.startedAt) : NaN;
  if (!Number.isFinite(startMs)) return 'unknown';
  const endMs = ticket.endedAt ? Date.parse(ticket.endedAt) : now();
  if (!Number.isFinite(endMs)) return 'unknown';
  return formatLockDurationMs(Math.max(0, endMs - startMs));
}

function ticketStatusLine(ticket, progress, elapsed) {
  const base = `ticket ${ticket.id} ${ticket.state} ${elapsed}`;
  if (ticket.state !== 'running' || typeof progress?.phase !== 'string' || progress.phase === '') return base;
  const phase = progress.phase.replace(/[\r\n]+/g, ' ');
  let detail = `: ${ticket.verb} ${phase}`;
  if (typeof progress.gate === 'string' && progress.gate !== '') {
    detail += ` ${JSON.stringify(progress.gate)}`;
  }
  if (typeof progress.attempt === 'number' && Number.isFinite(progress.attempt)) {
    detail += ` (attempt ${progress.attempt})`;
  }
  if (progress.phase === 'slot-wait' && typeof progress.ahead === 'number') {
    detail += `, ${progress.ahead} ahead`;
  }
  return `${base}${detail}`;
}

/** What `request result` shows of a ticket as stored: the Rust door settles a dead runner's ticket `failed`/`runner-gone` before it forwards the read. */
function viewOf(ticket, projectRoot, { withResult, ticketDir, now = () => Date.now() }) {
  const { state, code } = ticket;
  const view = { id: ticket.id, verb: ticket.verb, state, startedAt: ticket.startedAt };
  if (ticket.endedAt) view.endedAt = ticket.endedAt;
  if (ticket.exit !== undefined) view.exit = ticket.exit;
  if (code) view.code = code;
  if (ticket.message) view.message = ticket.message;
  if (ticket.stderrTail) view.stderrTail = ticket.stderrTail;
  if (ticket.argv) view.argv = ticket.argv;
  let progress = null;
  if (state === 'running' && ticketDir) {
    const progressFile = path.join(ticketDir, `${ticket.id}.progress`);
    const raw = readProgressFile(progressFile);
    if (raw) {
      progress = raw.phase === 'slot-wait'
        ? { ...raw, ahead: slotWaitAheadCount(progressFile, raw) }
        : raw;
      view.progress = progress;
    }
  }
  const unitRunId = ticket.unitRunId
    ?? (state === 'running' && ticket.verb === HEAD_RUN_VERB && typeof progress?.unitRunId === 'string' && UNIT_RUN_ID_PATTERN.test(progress.unitRunId)
      ? progress.unitRunId
      : undefined);
  if (unitRunId) {
    view.unitRunId = unitRunId;
    view.assignment = assignmentOf(projectRoot, unitRunId);
  }
  if (withResult && ticket.result !== undefined) view.result = ticket.result;
  view.status = ticketStatusLine(ticket, progress, ticketElapsedText(ticket, now));
  return view;
}

/** The tickets of `role` under `projectRoot`: one ticket by `id` (waiting up to `wait` seconds while it runs), or the recent list. */
export async function requestResult({ projectRoot, role, id, wait }, ports = {}) {
  return readTickets({ args: { ...(id !== undefined ? { id } : {}), ...(wait !== undefined ? { wait } : {}) }, envelope: { session: { role } }, projectRoot, ports, maxWaitS: RESULT_WAIT_MAX_S });
}

async function readTickets({ args, envelope, projectRoot, ports, maxWaitS = RESULT_WAIT_MAX_S }) {
  exactKeys(args, ['id', 'wait']);
  if (args.wait !== undefined && !(typeof args.wait === 'number' && Number.isFinite(args.wait) && args.wait >= 0)) throw badArgs('wait must be a number of seconds');
  if (args.id !== undefined && typeof args.id !== 'string') throw badArgs('id must be a string');
  const dir = ticketDirOf(projectRoot, envelope.session.role);
  const now = ports.now ?? (() => Date.now());
  if (args.id === undefined) {
    let names = [];
    try { names = fs.readdirSync(dir).filter((n) => n.endsWith('.json')); } catch (err) { if (err.code !== 'ENOENT') throw err; }
    const tickets = names.map((n) => readTicketFile(path.join(dir, n))).filter(Boolean)
      .sort((a, b) => String(b.startedAt).localeCompare(String(a.startedAt))).slice(0, LIST_MAX)
      .map((t) => viewOf(t, projectRoot, { withResult: false, ticketDir: dir, now }));
    return { tickets };
  }
  const file = path.join(dir, `${args.id}.json`);
  const unknown = () => Object.assign(new Error(`this role has no ticket ${JSON.stringify(args.id)}`), { code: 'ticket-unknown' });
  if (!ID_PATTERN.test(args.id)) throw unknown();
  const sleep = ports.sleep ?? ((ms) => new Promise((resolve) => setTimeout(resolve, ms)));
  const startAt = now();
  const until = startAt + Math.min(args.wait ?? 0, maxWaitS) * 1000;
  let nextStatusAt = startAt + RESULT_STATUS_INTERVAL_MS;
  for (;;) {
    const ticket = readTicketFile(file);
    if (!ticket) throw unknown();
    const currentAt = now();
    const view = viewOf(ticket, projectRoot, { withResult: true, ticketDir: dir, now: () => currentAt });
    if (view.state !== 'running' || currentAt >= until) return view;
    if (ports.onStatus && currentAt >= nextStatusAt) {
      ports.onStatus(view.status);
      while (nextStatusAt <= currentAt) nextStatusAt += RESULT_STATUS_INTERVAL_MS;
    }
    await sleep(RESULT_POLL_MS);
  }
}

// -- worktree create, session stop

function worktreeCreate({ args, envelope, projectRoot, ports }) {
  exactKeys(args, ['path', 'branch', 'base']);
  if (personaOf(envelope) !== 'lead') throw roleErr('only a lead creates worktrees');
  if (typeof args.path !== 'string' || args.path === '' || args.path.startsWith('-')) throw badArgs('path must be a path');
  if (typeof args.branch !== 'string' || !REF_PATTERN.test(args.branch)) throw badArgs('branch is required: a detached worktree is not this door\'s');
  if (args.base !== undefined && (typeof args.base !== 'string' || !REF_PATTERN.test(args.base))) throw badArgs('base must be a ref');
  if (!path.isAbsolute(args.path)) throw badArgs('path must be absolute, in the sibling worktrees directory of the project (<project dir>-worktrees/<plan dir>-p<NN>)');
  const inside = (parent) => { const rel = path.relative(parent, path.resolve(args.path)); return rel === '' || (!rel.startsWith('..') && !path.isAbsolute(rel)); };
  if (inside(projectRoot)) throw badArgs('path must be outside the project root (it holds the sandbox writes of the head)');
  const argv = ['worktree', 'create', args.path, '--branch', args.branch, ...(args.base ? ['--base', args.base] : []), '--json'];
  try {
    const answer = hostCall({ envelope, projectRoot, argv }, ports);
    return Object.keys(answer).length > 0 ? answer : { created: true };
  } catch (err) {
    if (err.code === 'host-failed') err.code = 'worktree-create-failed';
    throw err;
  }
}

/** The asker of an answered owner question holds `role`: the host's `questions --answered --json` rows carry `asker.roles`. A host failure surfaces with its own code. */
function askerAnswered({ envelope, projectRoot, role, ports }) {
  if (ports.askerAnswered) return ports.askerAnswered(role);
  const rows = hostCall({ envelope, projectRoot, argv: ['questions', '--answered', '--json'] }, ports);
  const list = Array.isArray(rows) ? rows : (rows.questions ?? []);
  return Array.isArray(list) && list.some((q) => Array.isArray(q?.asker?.roles) && q.asker.roles.includes(role));
}

async function stopVerb({ args, envelope, projectRoot, ports }) {
  exactKeys(args, ['persona', 'name', 'reason', 'wakeAt', 'plan', 'phase']);
  if (args.reason !== undefined && (typeof args.reason !== 'string' || args.reason.length > 200)) throw badArgs('reason must be a string of at most 200 characters');
  assertHeadArgs({ persona: args.persona, name: args.name, projectRoot });
  const role = headRoleOf(args.persona, args.name);
  const planHead = () => {
    try { return isPlanHeadName(projectRoot, args.persona, args.name, ports.plan ?? {}); } catch (err) {
      if (err instanceof HeadPlanError) return false; // a project without a handle has no plan heads; the other rules still apply
      throw err;
    }
  };
  // The two coordinators may end any head; this door ends heads only, so a persona that holds no head grant is not theirs.
  const coordinator = COORDINATORS.has(personaOf(envelope));
  const heads = headPersonas(ports.table ?? nativeDoor().sessionHost);
  if (coordinator && !heads.includes(args.persona)) {
    throw Object.assign(new Error(`${role} is not a head: "${args.persona}" is no head persona (${heads.join(', ')}), so this door cannot stop it`), { code: 'stop-target-not-head' });
  }
  const allowed = coordinator || role === envelope.session.role || planHead() || askerAnswered({ envelope, projectRoot, role, ports });
  if (!allowed) throw roleErr(`${role} is not a lead or planner of this project, the asker of an answered question, or this session's own role`);
  return stopHeadSession({ persona: args.persona, name: args.name, projectRoot, reason: args.reason ?? null, wakeAt: args.wakeAt ?? null, plan: args.plan ?? null, phase: args.phase ?? null }, ports.stop ?? {});
}

// -- coordination verbs: raise, tune, read and type on site, record and prune evidence

const COORDINATION_KIND_PREFIX = 'fgos.coordination.';
const RECORDS_MAX = 10;

/** `metrics record` of this door writes coordination evidence only: every record's kind must be `fgos.coordination.*`. */
function metricsRecordVerb({ args, envelope, projectRoot, ports }) {
  exactKeys(args, ['records']);
  if (!Array.isArray(args.records) || args.records.length < 1 || args.records.length > RECORDS_MAX) throw badArgs(`records must be 1 to ${RECORDS_MAX} record objects`);
  for (const record of args.records) {
    if (record === null || typeof record !== 'object' || Array.isArray(record)) throw badArgs('every record must be an object');
    if (typeof record.kind !== 'string' || !record.kind.startsWith(COORDINATION_KIND_PREFIX)) {
      throw Object.assign(new Error(`this door records ${COORDINATION_KIND_PREFIX}* kinds only, got ${JSON.stringify(record.kind)}`), { code: 'kind-not-allowed' });
    }
  }
  return hostCall({ envelope, projectRoot, argv: ['metrics', 'record', '--json', '-'], input: JSON.stringify(args.records) }, ports);
}

/** The detached stop of the caller's own session: waits until the route that started it has exited, so the reply is out first. */
export async function runStopSelf({ persona, name, projectRoot, waitPid }, ports = {}) {
  const sleep = ports.sleep ?? ((ms) => new Promise((resolve) => setTimeout(resolve, ms)));
  const watched = waitPid ? (ports.observe ?? observe)(waitPid) : null;
  const alive = ports.alive ?? (() => watched !== null && (ports.judge ?? judge)(watched) !== 'dead');
  const until = Date.now() + STOP_WAIT_MS;
  while (watched !== null && alive() && Date.now() < until) await sleep(100);
  await sleep(STOP_GRACE_MS);
  return stopHeadSession({ persona, name, projectRoot, reason: 'supervisor-done' }, ports.stop ?? {});
}

/**
 * Runs the verb of one request for the attempt in `runDir`, in this attempt's project: `session start`, `session rotate`,
 * `session answered`, `session restore role` (which only checks its arguments: the supervisor registers the role), a
 * `questions ask|ack|cancel|answer` verb (served by the host route, `ports.questions` replacing it in a test), or one of the
 * policy verbs `land`, `supervisor widen`, `run`, `request result`, `worktree create`, `session stop`, `supervisor done` and `metrics record`.
 * The verbs that only forward an `fgos` argv are not here: the run supervisor decides and runs them itself
 * (`packages/session-host/rust`, the `fgos` frame of `head-request.v1.json`). Returns `{ exit, line }`: the one JSON line to print, `{result: 'done', data}` or
 * `{result: 'error', code, message}`, and the exit code (0 done, 70 error). Who may ask and for what was decided by
 * the supervisor before it ran this; the verb arguments are re-checked here because they come from the sandbox.
 * `session rotate` returns at once (the rotation runs detached); `session answered` is the one verb of a successor that does
 * not hold the role yet: it records the answer, and the supervisor moves the role after this line says done.
 */
export async function runHeadRequest({ runDir, request, requestHostBin }, ports = {}) {
  try {
    // A per-request context only: the verified attempt envelope on disk and its hostBin/payloadRoot stay immutable.
    // The Rust handover supplies this host out of band, never from the sandbox's request frame.
    const envelope = { ...readEnvelope(runDir), requestHostBin };
    const args = request?.args;
    if (args === null || typeof args !== 'object' || Array.isArray(args)) throw badArgs('args must be an object');
    const projectRoot = typeof envelope.session.projectRoot === 'string' && path.isAbsolute(envelope.session.projectRoot) ? envelope.session.projectRoot : envelope.cwd;
    let data;
    switch (request?.verb) {
      case HEAD_START_VERB:
        exactKeys(args, ['persona', 'name', 'beside', 'forQuestion']);
        if (args.beside !== undefined && typeof args.beside !== 'string') throw badArgs('beside must be a string');
        if (args.forQuestion !== undefined && typeof args.forQuestion !== 'string') throw badArgs('forQuestion must be a string');
        if (await claimsItem({ persona: args.persona, name: args.name, beside: args.beside, projectRoot, ports })) {
          // The claim waits for the merge slot as long as a land does, which no request route lives that long: the start is a ticket.
          const argv = ['session', 'start', args.persona, '--name', args.name, ...(args.forQuestion ? ['--for-question', args.forQuestion] : []), '--json'];
          data = startTicket({ id: request.id, verb: HEAD_START_VERB, argv, envelope, projectRoot, ports });
          break;
        }
        data = await startHeadSession({ persona: args.persona, name: args.name, beside: args.beside ?? null, forQuestion: args.forQuestion ?? null, projectRoot }, {
          rotationHolds: (lineage) => rotationHolds({ projectRoot, ...lineage }), ...ports,
        });
        break;
      case HEAD_ROTATE_VERB: {
        exactKeys(args, ['persona', 'name', 'reason', 'stopFacts', 'measure']);
        ownLineage(args, envelope);
        data = requestRotation({ persona: args.persona, name: args.name, reason: args.reason, stopFacts: args.stopFacts, measure: args.measure, projectRoot }, ports.rotation ?? {});
        break;
      }
      case HEAD_ANSWERED_VERB:
        exactKeys(args, ['persona', 'name', 'sessionId', 'rotationId', 'message']);
        ownLineage(args, envelope);
        data = markSuccessorAnswered({ projectRoot, persona: args.persona, name: args.name, key: envelope.unitRunId, sessionId: args.sessionId, rotationId: args.rotationId, message: args.message });
        break;
      case HEAD_RESTORE_VERB:
        exactKeys(args, ['persona', 'name']);
        ownLineage(args, envelope);
        data = {};
        break;
      case HEAD_QUESTIONS_ASK_VERB:
      case HEAD_QUESTIONS_ACK_VERB:
      case HEAD_QUESTIONS_CANCEL_VERB:
      case HEAD_QUESTIONS_ANSWER_VERB: {
        const hostBin = hostBinOf(envelope);
        const call = { hostBin, runDir, cwd: projectRoot, request: { verb: request.verb, args } };
        data = ports.questions ? await ports.questions(call) : callHeadQuestions(call);
        break;
      }
      case HEAD_LAND_VERB:
        data = await landVerb({ args, envelope, projectRoot, id: request.id, ports });
        break;
      case HEAD_SUPERVISOR_WIDEN_VERB:
        data = await widenVerb({ args, envelope, projectRoot, id: request.id, ports });
        break;
      case HEAD_RUN_VERB:
        data = await runVerb({ args, envelope, projectRoot, id: request.id, ports });
        break;
      case HEAD_REQUEST_RESULT_VERB:
        data = await readTickets({ args, envelope, projectRoot, ports, maxWaitS: ROUTE_RESULT_WAIT_MAX_S });
        break;
      case HEAD_WORKTREE_CREATE_VERB:
        data = worktreeCreate({ args, envelope, projectRoot, ports });
        break;
      case HEAD_STOP_VERB:
        data = await stopVerb({ args, envelope, projectRoot, ports });
        break;
      case HEAD_METRICS_RECORD_VERB:
        data = metricsRecordVerb({ args, envelope, projectRoot, ports });
        break;
      case HEAD_SUPERVISOR_DONE_VERB:
        exactKeys(args, []);
        data = hostCall({ envelope, projectRoot, argv: ['supervisor', 'done', '--json'] }, ports);
        if (data?.done === true) {
          // The caller ends its own session after this route has printed its line (the stop waits for this process to exit).
          const { persona, name } = envelope.session;
          const started = (ports.spawnStop ?? spawnStopSelf)({ persona, name, projectRoot });
          if (started?.pid) data = { ...data, stopping: true };
        }
        break;
      default:
        throw Object.assign(new Error(`unknown verb ${JSON.stringify(request?.verb)}`), { code: 'unknown-verb' });
    }
    return { exit: 0, line: { result: 'done', data } };
  } catch (err) {
    return { exit: 70, line: { result: 'error', code: String(err?.code ?? 'internal'), message: String(err?.message ?? err).slice(0, 500) } };
  }
}

async function readStdin() {
  const chunks = [];
  let size = 0;
  for await (const chunk of process.stdin) {
    size += chunk.length;
    if (size > MAX_REQUEST_BYTES) throw new Error('the request is over the size limit');
    chunks.push(chunk);
  }
  return JSON.parse(Buffer.concat(chunks).toString('utf8'));
}

const flagValue = (name) => {
  const at = process.argv.indexOf(name);
  return at > 0 ? process.argv[at + 1] : undefined;
};

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) {
  if (process.argv.includes('--ticket')) {
    const file = flagValue('--ticket');
    if (!file) process.exitCode = 2; else runTicket(path.resolve(file));
  } else if (process.argv.includes('--stop-self')) {
    const [persona, name, projectRoot] = [flagValue('--persona'), flagValue('--name'), flagValue('--project-root')];
    if (!persona || !name || !projectRoot) process.exitCode = 2;
    else {
      try { await runStopSelf({ persona, name, projectRoot, waitPid: Number(flagValue('--wait-pid')) || 0 }); } catch (err) {
        process.stderr.write(`session stop of ${persona}-${name} failed: ${err.message}\n`);
        process.exitCode = 70;
      }
    }
  } else {
    const runDir = flagValue('--run-dir');
    if (!runDir) {
      process.stderr.write('usage: head-request.mjs --run-dir <attemptDir>\n');
      process.exitCode = 2;
    } else {
      let request;
      try { request = await readStdin(); } catch (err) {
        emit({ result: 'error', code: 'bad-frame', message: String(err.message).slice(0, 500) });
        process.exitCode = 70;
      }
      if (request !== undefined) {
        const { exit, line } = await runHeadRequest({ runDir: path.resolve(runDir), request, requestHostBin: process.env.FGOS_HEAD_REQUEST_HOST_BIN });
        emit(line);
        process.exitCode = exit;
      }
    }
  }
}

// ---- rotation: the request half ---------------------------------------------------------------------------------

/**
 * Records the first answer of the successor, the one fact the executor waits for. Called through the request socket
 * (`session answered`) with the successor's own `key` (its attempt's unit run id, from the envelope, never from the
 * sandbox). Refused `no-rotation-pending` when this lineage has no rotation waiting for that key (the executor removes
 * `rotation.json` before it gives up, so a late answer is refused), and `answer-mismatch` when `rotationId` is not
 * exactly the pending rotation's id; the role does not move in either case. This is the one place the answer is
 * checked. `{ sessionId, rotationId, message }` are the successor's Identity session id, the id it read from its
 * handoff (`rotationIdLine`) and its last assistant message, kept as evidence.
 */
export function markSuccessorAnswered({ projectRoot, persona, name, key, sessionId, rotationId, message }, ports = {}) {
  const { now = () => new Date() } = ports;
  try { assertHeadArgs({ persona, name, projectRoot }); } catch (err) { fail(err.code ?? 'bad-args', err.message); }
  if (typeof sessionId !== 'string' || sessionId === '' || sessionId.length > 200) fail('bad-args', 'sessionId must be a non-empty string');
  if (typeof rotationId !== 'string' || !ROTATION_ID_PATTERN.test(rotationId)) fail('bad-args', 'rotationId must be the 16 hex characters of the handoff\'s rotation id line');
  if (typeof message !== 'string' || message.trim() === '' || message.length > MAX_TEXT) fail('bad-args', `message must be a non-empty string of at most ${MAX_TEXT} characters`);
  const dir = lineageDirOf(projectRoot, persona, name);
  if (resolveOrphan({ projectRoot, persona, name }, ports) === false) fail('rotation-in-progress', 'the orphan rotation is being resolved');
  const pending = readJson(path.join(dir, 'rotation.json'));
  if (!pending || pending.successorKey !== key) fail('no-rotation-pending', `${headRoleOf(persona, name)} has no rotation waiting for ${key}`);
  if (rotationId !== pending.id) fail('answer-mismatch', 'rotationId is not the id of the pending rotation');
  const record = { gen: pending.gen, key, sessionId, message: redactText(message), answeredAt: now().toISOString() };
  writeJson(dir, 'answered.json', record);
  return { accepted: true, gen: pending.gen };
}

/**
 * The one entry that asks for a rotation, for every caller (the request socket's `session rotate`, `fgos session rotate`, a
 * hook outside the sandbox): checks the request, writes it under the lineage folder and starts `rotateHeadSession`
 * as a detached process through the one detach door, then returns at once; a Stop hook never waits for a rotation.
 * Returns `{ started: true, pid }`, or `{ started: false, reason }` for `rotation-in-progress` or `spawn-failed`.
 */
export function requestRotation(request, ports = {}) {
  let checked;
  let dir;
  let outcome;
  try {
    checked = checkRequest(request);
    dir = lineageDirOf(checked.projectRoot, checked.persona, checked.name);
    outcome = startRotation(checked, dir, ports);
  } catch (err) {
    if (request?.measure !== undefined) {
      try {
        // A malformed measure still belongs to a Stop, but an invalid lineage must never become a write path.
        assertHeadArgs(request);
        dir ??= lineageDirOf(request.projectRoot, request.persona, request.name);
        incident(dir, { event: 'stop-failed', code: err.code ?? 'internal', detail: String(err.message ?? err).slice(0, 300) });
      } catch { /* recording a failed Stop is best effort, like every incident */ }
    }
    throw err;
  }
  if (checked.measure) {
    const { fraction, source, stale, decision } = checked.measure;
    recordStopTrace(dir, { fraction, source, stale, decision, reason: checked.reason, outcome: outcome.started ? 'started' : outcome.reason });
  }
  return outcome;
}

function startRotation(checked, dir, ports) {
  if (checked.reason === NO_ROTATION_REASON) return { started: false, reason: 'below-threshold' };
  if ((ports.holds ?? rotationHolds)(checked)) return { started: false, reason: 'rotation-in-progress' };
  const file = path.join(dir, `request-${crypto.randomBytes(6).toString('hex')}.json`);
  writeJson(dir, path.basename(file), { ...checked, requestedAt: new Date().toISOString() });
  // The executor, and with it the successor it starts, runs from the active release, never the payload this process sits in.
  let release;
  try { release = (ports.activeRelease ?? activeReleaseEntry)(checked.projectRoot); } catch (err) {
    fs.rmSync(file, { force: true });
    incident(dir, { event: 'rotation-not-started', code: err.code ?? 'activation-unreadable', detail: String(err.message ?? err).slice(0, 300) });
    return { started: false, reason: err.code ?? 'activation-unreadable' };
  }
  const rotatePath = path.join(release.payloadRoot, 'src', 'session-host', 'head-start.mjs');
  const spawned = (ports.spawn ?? spawnDetachedCli)({
    executable: process.execPath, args: [rotatePath, '--request', file], cwd: checked.projectRoot, env: envForRelease(ports.env ?? process.env, release), logPath: path.join(dir, 'rotation.log'),
  });
  if (spawned.pid === null) {
    fs.rmSync(file, { force: true });
    incident(dir, { event: 'rotation-not-started', code: 'spawn-failed', detail: spawned.error ?? null });
    return { started: false, reason: 'spawn-failed' };
  }
  return { started: true, pid: spawned.pid };
}
