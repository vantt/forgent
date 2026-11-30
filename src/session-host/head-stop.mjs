// head-stop.mjs -- the end of a head session on purpose.
//
// `stopHeadSession` ends the live head of one persona-name through its own supervisor, retires its pane and writes `retiredAt`
// (RFC 3339) into the lineage's `placement.json`; the head-state source answers `retired` from that field
// (`apps/fgos/src/wiring/observe_sources/head_state.rs`). The next `session start` of the lineage replaces the file and so
// clears it. Who may ask is the request route's rule; this is only the effect.

import fs from 'node:fs';
import path from 'node:path';
import { readConfig } from '../config/facade.mjs';
import { fgosDirFromRoot } from '../util/fgos-file-registry.mjs';
import { writeHandoff } from '../session-rotation/handoff-store.mjs';
import { latestContextFraction } from '../session-rotation/rotate.mjs';
import { requestCancel } from '../run-supervisor/cancel-registry.mjs';
import { judge } from '../native/process-identity.mjs';
import { createSessionHost } from './client.mjs';
import { headRoleOf, identityHolder, lineageDirOf, readHeadPlacement, writeHeadPlacement } from './head-start.mjs';

export class HeadStopError extends Error {
  constructor(code, message) {
    super(message);
    this.name = 'HeadStopError';
    this.code = code;
  }
}

const CLOSE_WAIT_MS = 30_000;
const POLL_MS = 100;

// RFC 3339 needs an explicit timezone and a real calendar date, not Date.parse's normalized February 30.
function validWakeAt(value) {
  if (typeof value !== 'string') return false;
  const match = /^(\d{4})-(\d{2})-(\d{2})[Tt](\d{2}):(\d{2}):(\d{2})(?:\.\d+)?(?:[Zz]|[+-](\d{2}):(\d{2}))$/.exec(value);
  if (!match) return false;
  const [, y, m, d, h, min, s, oh = '0', om = '0'] = match;
  const days = new Date(`${y}-${m}-01T00:00:00Z`);
  days.setUTCMonth(days.getUTCMonth() + 1);
  days.setUTCDate(0);
  return +m >= 1 && +m <= 12 && +d >= 1 && +d <= days.getUTCDate()
    && +h < 24 && +min < 60 && +s < 60 && +oh < 24 && +om < 60 && Number.isFinite(Date.parse(value));
}

/** The short role a lead may hold when it was started by hand: `lead:<LANE>`; the same pattern as `is_short_lead_role` in the wake door (packages/supervision/rust/src/wake.rs). */
const SHORT_LEAD_ROLE = /^lead:[A-Za-z0-9_-]{1,64}$/;

/**
 * Whether the run supervisor of the attempt in `runDir` is alive: the same judgement as `supervisor_alive` in
 * `apps/fgos/src/wiring/observe_sources/head_state.rs`, on the same file. `closed.json` or `receipt.json` is the
 * supervisor's own end of the run, so the attempt is not waiting on a live supervisor; a missing or unreadable
 * binding, or a missing supervisor record, proves nothing and counts as alive. Only the process door's `dead`
 * verdict (pid and start identity, never pid alone) makes it gone.
 */
function defaultSupervisorAlive(runDir) {
  if (fs.existsSync(path.join(runDir, 'closed.json')) || fs.existsSync(path.join(runDir, 'receipt.json'))) return true;
  let supervisor;
  try {
    supervisor = JSON.parse(fs.readFileSync(path.join(runDir, 'supervisor-binding.json'), 'utf8'))?.supervisor;
  } catch {
    return true;
  }
  if (supervisor === null || typeof supervisor !== 'object') return true;
  try {
    return judge(supervisor) !== 'dead';
  } catch {
    return true;
  }
}

/**
 * Ends the attempt of a head whose run supervisor is gone: the run supervisor's `end-dead-attempt` op signals only the one
 * systemd scope the attempt's binding names and the binding's own gate record (by pid and start identity, `SIGTERM` then
 * `SIGKILL`: a head's gate and agent live in the herdr pane's cgroup, not in the scope), waits for the gate to be judged
 * dead, and adopts the run dir (`closed.json`). `runDir` is `<fgos>/assignments/<id>/runs/<NN>`. A refusal
 * (`{ refused: { code, message } }`) is returned as it is: the attempt was not ended. A throw means the op did not answer
 * (the host died mid-op), so what it already signalled is unknown.
 */
async function defaultEndAttempt(runDir, projectRoot, cause) {
  const { executionOp } = await import('../native/execution-door.mjs');
  return executionOp('end-dead-attempt', { runDir: path.resolve(runDir), ...(cause ? { cause } : {}) }, { cwd: projectRoot });
}

// Refusals of the `request-socket-unbound` cause that only say the socket cannot be proven lost: the head is asked and waited for.
// A missing binding is the same: a live supervisor with no readable binding counts as alive and is asked, as before.
const SOCKET_NOT_LOST = new Set(['request-socket-bound', 'request-socket-start-window', 'socket-table-unavailable', 'no-request-socket', 'no-binding']);

/**
 * Stops the live head of `persona` and `name`, or the live lead that holds the short role `role` (`lead:<LANE>`). Returns
 * `{ stopped: true }`, or `{ stopped: false, reason: 'not-live' }` when no live session holds the role (nothing is ended or
 * written). A plain pane close is refused while an agent is the pane's foreground (session-host spec section 8.2), so the
 * head ends the way a rotation ends the old head: its own supervisor is asked to stop it (`cancel-requested.json`), its
 * release step closes the pane, and only then is the pane retired. `retiredAt` is written first, before anything that can
 * end the route child (a head stopping its own role), and is put back as it was only when no stop request could be
 * written (`stop-not-ended`); after a request it stays, and a head that does not end in time (`stop-not-ended`) or a pane
 * that will not close (`retire-refused`) is reported with the stamp kept.
 *
 * A supervisor judged gone can neither answer a stop request nor close the attempt, so that head is never asked to stop:
 * its attempt is ended through the run supervisor's `end-dead-attempt` op (only the attempt's own systemd scope and the
 * binding's own gate record are signalled, the gate by pid and start identity; the gate is then waited on, the empty
 * domain adopted and `closed.json` published) and its pane is retired only once the attempt is closed. A refusal
 * that signalled nothing (no-binding, supervisor-alive, domain-not-scope, scope-mismatch) is `stop-not-ended` with the
 * stamp put back; `domain-not-ended`, an op that threw (the scope and the gate may already have been signalled), or an
 * answer whose adopt did not close the attempt, is `stop-not-ended` with the stamp kept and the pane left alone. The next
 * generation starts through `fgos session start`.
 *
 * A short role is resolved through Identity to its live session, and its lineage (run directory, pane and `retiredAt`
 * stamp) is the head its record names (`ids.head`), ended exactly as a head is. A lead whose record names no lineage with
 * a run directory has no supervisor to ask and its pane is never closed plain: `{ stopped: false, reason: 'no-supervisor' }`,
 * for the caller to report.
 *
 * `ports` (for a test): `host` (Session Host client: `retireAsync(placement, 'close', { groupKey })`),
 * `identity({ role, projectRoot }) -> { live, record? }`, `now() -> Date`, `groupKeyOf(record) -> string`,
 * `end(runDir) -> boolean` (asks the head's supervisor to stop it), `closed(runDir) -> boolean`, `sleep(ms)`, `waitMs`,
 * `supervisorAlive(runDir) -> boolean` (the attempt's supervisor is not proven dead), `endAttempt(runDir) -> { ended } |
 * { refused }` (ends the attempt of a gone supervisor; a throw is `stop-not-ended` with the stamp kept, because the op may
 * have signalled before it died), `config(projectRoot)` (sessionRotation config) and
 * `writeHandoff(args)` (the existing handoff writer).
 * A sleep requires wakeAt, stamps its wake/plan/phase/context/CLI binding in that same first write, and writes its
 * handoff before asking for the stop. A handoff failure restores the placement and ends nothing.
 */
export async function stopHeadSession({ persona, name, role: shortRole = null, projectRoot, reason = null, wakeAt = null, plan = null, phase = null } = {}, ports = {}) {
  const sleeping = reason === 'sleep';
  if ((sleeping && !validWakeAt(wakeAt)) || (!sleeping && wakeAt !== null)) {
    throw new HeadStopError('wake-at-invalid', 'sleep requires --wake-at <RFC 3339>; --wake-at is only valid with --reason sleep');
  }
  if (!sleeping && (plan !== null || phase !== null)) {
    throw new HeadStopError('bad-args', '--plan and --phase are only valid with --reason sleep');
  }
  if (plan !== null && (typeof plan !== 'string' || !plan.startsWith('plans/') || plan.includes('\\') || /\s/.test(plan) || plan.split('/').some((part) => ['', '.', '..'].includes(part)))) {
    throw new HeadStopError('bad-args', 'plan must be a project-relative plans directory');
  }
  if (phase !== null && (typeof phase !== 'string' || !/^\d{2}$/.test(phase))) throw new HeadStopError('bad-args', 'phase must be two digits (NN)');
  if (shortRole !== null && !SHORT_LEAD_ROLE.test(shortRole)) {
    throw new HeadStopError('bad-role', `a role stopped by name must be a lead's short role (lead:<LANE>), got ${JSON.stringify(shortRole)}`);
  }
  const role = shortRole ?? headRoleOf(persona, name);
  const identity = ports.identity ?? ((ask) => identityHolder(ask.role, ask.projectRoot));
  const holder = await identity({ role, projectRoot });
  if (!holder.live) return { stopped: false, reason: 'not-live' };

  let dir;
  if (shortRole === null) {
    dir = lineageDirOf(projectRoot, persona, name);
  } else {
    const head = holder.record?.ids?.head;
    dir = head?.persona && head?.name ? lineageDirOf(projectRoot, head.persona, head.name) : null;
  }
  const record = dir ? readHeadPlacement(dir) : null;
  if (shortRole === null && !record) return { stopped: false, reason: 'not-live' };
  // A lead is ended only through its own run supervisor; a plain pane close is refused while an agent is the pane's
  // foreground (session-host spec section 8.2), so a lead with no lineage run directory is reported, not pane-closed.
  if (shortRole !== null && !record?.runDir) return { stopped: false, reason: 'no-supervisor' };
  const placement = record.placement;

  const now = ports.now?.() ?? new Date();
  const retiredAt = now.toISOString();
  const cliSessionId = holder.record?.ids?.cliSession?.id ?? null;
  writeHeadPlacement(dir, {
    ...record, retiredAt, ...(reason ? { retiredReason: String(reason).slice(0, 200) } : {}),
    ...(sleeping ? { wakeAt, plan, phase, contextFraction: latestContextFraction(dir), cliSessionId } : {}),
  });
  // The stamp is put back only while nothing was asked of the head: once its stop request is written the head may end at
  // any moment, so the stamp stays and the error names the unfinished stop.
  let requested = false;
  try {
    if (sleeping) {
      try {
        const head = shortRole === null ? { persona, name } : holder.record.ids.head;
        const config = (ports.config ?? ((root) => readConfig({ projectRoot: root, sections: ['sessionRotation'] }).value.sessionRotation))(projectRoot);
        await (ports.writeHandoff ?? writeHandoff)({
          fgosDir: fgosDirFromRoot(projectRoot), ...head, sessionId: cliSessionId ?? record.placement.key,
          rotate: 'sleep', keep: config.keep, now, plan, phase, wakeAt,
          portfolio: plan ? [`${plan}/plan.md`] : [],
        });
      } catch (err) {
        throw new HeadStopError('handoff-not-written', `${role} cannot sleep without its handoff: ${err.message}`);
      }
    }
    if (record.runDir) {
      const endAttempt = ports.endAttempt ?? ((runDir, cause) => defaultEndAttempt(runDir, projectRoot, cause));
      // Ends the attempt through the op with the cause named; the op re-proves it. Returns the refusal when it ended nothing
      // and `onRefused` did not throw, so the caller can fall back.
      const endThrough = async (cause, { fallbackOn = null } = {}) => {
        let ended;
        try {
          ended = await endAttempt(record.runDir, cause);
        } catch (err) {
          // An op that did not answer may already have signalled the scope and its gate, so the stamp stays.
          requested = true;
          throw new HeadStopError('stop-not-ended', `${role} could not be ended: end-dead-attempt did not answer (${err.message})`);
        }
        if (ended?.refused) {
          if (fallbackOn?.has(ended.refused.code)) return ended;
          // Only `domain-not-ended` signalled the scope and its gate; every other refusal signalled nothing, so the stamp is put back.
          if (ended.refused.code === 'domain-not-ended') requested = true;
          throw new HeadStopError('stop-not-ended', `${role} could not be ended: ${ended.refused.code} (${ended.refused.message})`);
        }
        // The scope was stopped and its gate signalled, so the stamp stays; the pane is retired only once the attempt is closed.
        requested = true;
        const state = ended?.adopt?.state;
        if (state !== 'closed' && !(ports.closed ?? ((runDir) => fs.existsSync(path.join(runDir, 'closed.json'))))(record.runDir)) {
          const why = ended?.adopt?.reason;
          throw new HeadStopError('stop-not-ended', `${role} did not close: adopt answered ${state}${why ? ` (${why})` : ''}`);
        }
        return ended;
      };
      if ((ports.supervisorAlive ?? defaultSupervisorAlive)(record.runDir)) {
        // A live supervisor whose request socket is gone can never answer a stop request; the op reads the kernel's
        // bound-socket table (never a connect) and ends the attempt only when it proves the socket unbound.
        const unbound = await endThrough('request-socket-unbound', { fallbackOn: SOCKET_NOT_LOST });
        if (unbound?.refused) {
          const end = ports.end ?? ((runDir) => requestCancel(runDir, 'session-stop'));
          if (!end(record.runDir)) throw new HeadStopError('stop-not-ended', `${role} could not be asked to stop: no stop request could be written for ${record.runDir}`);
          requested = true;
          const closed = ports.closed ?? ((runDir) => fs.existsSync(path.join(runDir, 'closed.json')));
          const sleep = ports.sleep ?? ((ms) => new Promise((resolve) => setTimeout(resolve, ms)));
          const until = Date.now() + (ports.waitMs ?? CLOSE_WAIT_MS);
          while (!closed(record.runDir) && Date.now() < until) await sleep(POLL_MS);
          if (!closed(record.runDir)) {
            // The wait ran out: the op ends the attempt when the request has stood past the stop wait.
            await endThrough('stop-wait-expired');
          }
        }
      } else {
        await endThrough(undefined);
      }
    }
    const host = ports.host ?? createSessionHost();
    const groupKey = (ports.groupKeyOf ?? ((r) => r.placement.groupKey ?? r.placement.key))({ ...record, placement });
    const answer = await host.retireAsync(placement, 'close', { groupKey });
    if (answer.result !== 'retired') {
      throw new HeadStopError('retire-refused', `${role} could not be closed: ${answer.code ?? answer.result}${answer.detail ? ` (${answer.detail})` : ''}`);
    }
  } catch (err) {
    if (!requested) writeHeadPlacement(dir, record);
    throw err;
  }
  return { stopped: true };
}
