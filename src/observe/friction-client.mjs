// friction-client.mjs — thin Node client of the Observe friction writer.
// It builds `fgos friction record|resolve` from what the caller passed; the Rust
// host owns every value list, default and validation.
// A refusal of the caller's input (the host names it `friction-invalid-input:`)
// is rethrown as a StoreError so programming mistakes surface in tests. Any other
// failure, including an answer of `ok: false` from the write door, is best-effort:
// it is logged to invocation-faults.jsonl and warned on stderr, never thrown into
// the workflow that recorded the friction.

import { invokeHost } from '../native/host-bin.mjs';
import { recordInvocationFault } from './invocation-fault-log.mjs';
import { resolveMainCheckoutRoot } from '../runner/paths.mjs';
import { fgosDirFromRoot } from '../convention/fgos-file-registry.mjs';

const INPUT_REFUSAL = /^fgos: error: invocation failed: provider failed: friction-invalid-input:\s*/;

function validationError(message) {
  const err = new Error(message);
  err.name = 'StoreError';
  err.category = 'validation';
  return err;
}

// `(dir, payload)` or `({ dir, ...payload })`.
function target(name, dirOrOptions, payload) {
  if (typeof dirOrOptions === 'string') return [dirOrOptions, payload || {}];
  if (dirOrOptions && typeof dirOrOptions === 'object') return [dirOrOptions.dir || process.cwd(), dirOrOptions];
  throw new TypeError(`${name}: invalid arguments`);
}

const requireId = (id, name) => {
  if (typeof id !== 'string' || !id.trim()) throw validationError(`${name} requires a non-empty "id".`);
  return `work:${id}`;
};

// The subject a record names: `subject` as `kind:id` when given (the host owns the kind list), else the work item `id`.
const subjectOf = (p) => {
  if (p.subject == null) return requireId(p.id, 'friction');
  if (typeof p.subject !== 'string' || !/^[a-z]+:\S/.test(p.subject)) throw validationError('friction "subject" must be "<kind>:<id>".');
  return p.subject;
};

// `--flag value` for every pair whose value the caller supplied.
const flags = (pairs) => pairs.filter(([, value]) => value != null).flatMap(([flag, value]) => [flag, String(value)]);

// A friction the host could not store: logged as an invocation fault and warned on stderr.
function reportLoss(what, args, dir, code, message) {
  recordInvocationFault({
    fgosDir: dir ? (dir.endsWith('.fgos') ? dir : fgosDirFromRoot(dir)) : null,
    cwd: dir,
    verb: 'friction',
    sub: args[1],
    faultClass: 'friction-write-failed',
    message: `${code}: ${message}`,
    argv: args,
  });
  console.error(`fgos: warning: friction ${what} failed [${code}]: ${message}`);
}

// The write door never fails its caller: a record it could not store (lock timeout, I/O) comes back as
// `{ ok: false, outcome, message }` with exit 0. The answer is returned unchanged, and the loss is reported.
function callHost(what, args, { dir, input }) {
  let answer;
  try {
    answer = invokeHost(args, { input, dir: resolveMainCheckoutRoot(dir) || dir });
  } catch (err) {
    const firstLine = String(err.stderr ?? '').split('\n', 1)[0];
    if (INPUT_REFUSAL.test(firstLine)) throw validationError(firstLine.replace(INPUT_REFUSAL, ''));
    reportLoss(what, args, dir, err.code || 'host-exec-error', err.message);
    return null;
  }
  if (answer && answer.ok === false) {
    reportLoss(what, args, dir, answer.outcome || 'not-stored', answer.message || 'the host did not store the record');
  }
  return answer;
}

// `--ref kind:id` once per ref; a ref is `'kind:id'` or `{ kind, id }`.
const refFlags = (refs) => (refs ?? []).flatMap((ref) => ['--ref', typeof ref === 'string' ? ref : `${ref.kind}:${ref.id}`]);

/**
 * Record a friction event: `{ id | subject, layer, errorClass, disposition, detail?, attempts?, docType?, producer?, kind?,
 * refs? }`. `id` names a work item; `subject` (`kind:id`) names any other subject. `kind` is the friction kind (bug,
 * instability, missing, awkward, doc); `refs` point at a run, session, plan, phase, backlog row, executor, case or work
 * item besides the subject.
 */
export function recordFriction(dirOrOptions, maybePayload) {
  const [dir, p] = target('recordFriction', dirOrOptions, maybePayload);
  const subject = subjectOf(p);
  const args = ['friction', 'record', ...flags([
    ['--subject', subject],
    ['--kind', p.kind],
    ['--layer', p.layer],
    ['--error-class', p.errorClass],
    ['--disposition', p.disposition],
    ['--producer', p.producer ?? 'work'],
    ['--attempts', typeof p.attempts === 'number' ? p.attempts : null],
    ['--doc-type', p.docType || null],
  ]), ...refFlags(p.refs), '--detail-stdin'];
  return callHost('write', args, { dir, input: p.detail != null ? String(p.detail) : '' });
}

/**
 * Resolve friction: `{ id, reason, by }` for one work item, or `{ class, reason, by }` for every unsettled friction
 * with that signature. `reason` may be `filed:<backlog-id>`.
 */
export function resolveFriction(dirOrOptions, maybeOptions) {
  const [dir, o] = target('resolveFriction', dirOrOptions, maybeOptions);
  if (o.class != null && o.id != null) throw validationError('resolveFriction takes an "id" or a "class", not both.');
  const scope = o.class != null ? ['--class', o.class] : ['--subject', requireId(o.id, 'resolveFriction')];
  const args = ['friction', 'resolve', ...flags([scope, ['--reason', o.reason], ['--by', o.by]])];
  return callHost('resolve', args, { dir });
}
