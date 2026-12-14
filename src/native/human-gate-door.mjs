// human-gate-door.mjs -- the one Node adapter to the human gate door (`fgos gate`, crate fgos-human-gate). Each
// function runs one sub-command through `invokeHost` and returns the envelope's `data`, or throws an error whose `code`
// is the door's refusal code (`consent-missing`, `answer-not-owner`, ...), whose `category` is that code's category
// in the door's refusal contract (`categoryOf` and the CLI exit map read it), and whose `pending` is the q- id a
// `consent-missing` or `ask-pending` names. Call it before taking the Work state
// lock: the hot guard refuses a host spawn under it. Spec: docs/platform/human-gate/spec.md.
import fs from 'node:fs';
import { invokeHost } from './host-bin.mjs';

const REFUSALS = JSON.parse(fs.readFileSync(new URL('../../packages/human-gate/contracts/refusals.v1.json', import.meta.url), 'utf8'));
const CATEGORY_OF_CODE = new Map(REFUSALS.refusals.map((r) => [r.code, r.category]));

function gate(sub, args, { input, dir } = {}) {
  try {
    return invokeHost(['gate', sub, ...args, '--json'], { input, dir });
  } catch (err) {
    if (err.code !== 'host-exec-error' || err.timedOut) throw err;
    const message = (err.stderr ?? '').trim() || err.message;
    const refusal = new Error(message);
    refusal.name = 'GateRefusal';
    refusal.code = /\[([a-z0-9-]+)\]\s*$/.exec(message)?.[1] ?? 'gate-refused';
    refusal.category = CATEGORY_OF_CODE.get(refusal.code) ?? 'unexpected';
    if (refusal.code === 'consent-missing' || refusal.code === 'ask-pending') {
      const pending = /\b(q-[a-z0-9]+)\b/.exec(message)?.[1];
      if (pending) refusal.pending = pending;
    }
    refusal.status = err.status;
    throw refusal;
  }
}

const json = (value) => JSON.stringify(value);

/** `gate check`: the skill gates' decision ({canAutoApprove, decision, reasons}). */
export const gateDecide = (id, gateName, flags = [], options) => gate('check', [id, '--gate', gateName, ...flags], options);
/** `gate ask`: asks the owner about `subject` with the five-part question `question`; returns {askId}. */
export const gateAsk = (subject, question, options) =>
  gate('ask', ['--subject', '-', '--input', '-'], { ...options, input: json({ subject, input: question }) });
/** `gate grant`: answers an ask (`{ask}`) or a subject (`{subject}`) as the owner. */
export const gateGrant = ({ ask, subject, option, source }, options) =>
  gate('grant', [
    ...(ask ? ['--ask', ask] : ['--subject', '-']),
    ...(option ? ['--option', option] : []),
    ...(source ? ['--source', source] : []),
  ], { ...options, input: ask ? undefined : json(subject) });
/** `gate require`: the grant covering `subject`, or a thrown refusal (`consent-missing`, `consent-stale`, ...). */
export const gateRequire = (subject, options) => gate('require', ['--subject', '-'], { ...options, input: json(subject) });
/** `gate show`: the gate state of a Work item, a case, or everything. Display only. */
export const gateShow = ({ work, kase, pending = false } = {}, options) =>
  gate('show', [...(work ? ['--work', work] : []), ...(kase ? ['--case', kase] : []), ...(pending ? ['--pending'] : [])], options);
/** `gate risk`: the risk class of `paths` under the project's `riskPaths` classes. */
export const gateRisk = (paths, options) => gate('risk', ['--paths', '-'], { ...options, input: json(paths) });
/**
 * Grants every pending ask of the door about Work item `work` with its approving option, recording `source` as the
 * route (only `gateway:<caller>` is taken). Returns their q- ids, none when nothing waits. The door's owner check
 * refuses the first grant from an agent session, before anything is answered.
 */
export function gateGrantPendingOf(work, source, options) {
  const asks = gateShow({ work, pending: true }, options).subjects.flatMap((s) => s.pending.map((p) => p.askId));
  for (const ask of asks) gateGrant({ ask, source }, options);
  return asks;
}
/** `gate check --subject`: the consent of a merge about to run ({consent: {by: policy|grant|caller}}), or a thrown
 * refusal (`merge-consent-missing`, whose message names the q- id the owner answers). */
export const gateMergeConsent = (subject, options) => gate('check', ['--subject', '-'], { ...options, input: json(subject) });
