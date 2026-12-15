// src/workflow/case-lock.mjs — the `advance` lock of a Workflow case: acquire, hold, liveness
// Architecture guard: MUST NOT import src/state/** or src/runner/coordination/** (A4 boundary)

import fs from 'node:fs';

import { RunnerConfigError, runDirOf } from '../native/execution-door.mjs';
import { acquireSync, createLockScope, lockHolders, probe, resolveLock } from '../holder-lock/index.mjs';
import { createAdvanceHold, recoverWorkflowLedgerTail } from './store.mjs';
import { drainCaseInbox } from './case-runtime.mjs';
import { fgosDirFromRoot } from '../convention/fgos-file-registry.mjs';

export const PROGRESS_LINE_LIMIT = 300;
// Set by the detached child that advances a case, so only it prints progress to its log.
export const ADVANCE_DETACHED_ENV = 'FGOS_WORKFLOW_ADVANCE_DETACHED';

// The advance lock is a kernel mutex on `<runDir>/locks/advance.lock` (src/holder-lock): the kernel
// lets one process advance a run at a time and releases it the moment that process dies, so a holder
// killed mid-advance never leaves the run stuck.
function advanceLockParams(mainRoot, workflowRunId) {
  return { fgosDir: fgosDirFromRoot(mainRoot), workflowRunDir: runDirOf(mainRoot, workflowRunId) };
}

/** `{ pid }` of the process currently advancing the run (pid null when unlistable), null when nothing holds it. */
function liveAdvanceHolder(mainRoot, workflowRunId) {
  const params = advanceLockParams(mainRoot, workflowRunId);
  // A run whose lock file was never created was never advanced under this lock: nothing to probe.
  if (!fs.existsSync(resolveLock('advance', params).v3Path)) return null;
  // The kernel's holder list takes no lock, so a status read never makes a concurrent advance see
  // the lock held; the probe, which does, is only for a platform that cannot list holders.
  const holders = lockHolders('advance', params);
  if (holders.kind === 'list') return holders.holders.length > 0 ? { pid: holders.holders[0].pid } : null;
  return probe('advance', params).result === 'free' ? null : { pid: null };
}

/** The refusal every verb gives for an id that names no case. */
export const caseNotFound = (workflowRunId) => new RunnerConfigError(`Workflow run "${workflowRunId}" not found`, { code: 'case-not-found' });

function advanceRefusal(workflowRunId, pid) {
  const holder = pid ? `process ${pid}` : 'another process';
  return new RunnerConfigError(
    `Workflow run "${workflowRunId}" is already being advanced by ${holder}; read progress with "fgos workflow status ${workflowRunId}" and retry once it parks or finishes`,
    { code: 'case-advance-busy' },
  );
}

/**
 * Take the run's `advance` once. Returns the hold the ledger demands for every append, or null when
 * another process holds it. A ledger that ends in an unfinished line (an append cut short by a crash)
 * is repaired here, by the one process allowed to, and whatever was left beside the ledger while nobody
 * held `advance` (settles, gate answers) is folded in, before anything reads or appends. A caller that is
 * itself bringing one result to the ledger (a settle) passes `drain: false` and appends it first: the drain
 * gives back reservations whose controller is gone, and a settle in flight is the last thing it may meet.
 */
export function tryAcquireAdvanceLock(mainRoot, workflowRunId, { drain = true } = {}) {
  const params = advanceLockParams(mainRoot, workflowRunId);
  // Taking the lock creates its directory; never bring back a run that was deleted.
  if (!fs.existsSync(params.workflowRunDir)) throw caseNotFound(workflowRunId);
  const res = acquireSync(createLockScope('advance'), 'advance', params);
  if (res.result !== 'acquired') return null;
  const hold = createAdvanceHold({ workflowRunId, release: () => res.handle.release() });
  try {
    recoverWorkflowLedgerTail({ repoRoot: mainRoot, workflowRunId, hold });
    if (drain) drainCaseInbox({ mainRoot, caseId: workflowRunId, hold });
  } catch (err) {
    hold.release();
    throw err;
  }
  return hold;
}

/** Hold the run for this process while it advances, so two processes never advance one run at once; refuses when it is held. */
export function acquireAdvanceLock(mainRoot, workflowRunId) {
  const hold = tryAcquireAdvanceLock(mainRoot, workflowRunId);
  if (hold === null) throw advanceRefusal(workflowRunId, liveAdvanceHolder(mainRoot, workflowRunId)?.pid);
  return hold;
}

/** Run `advance(hold)` while this process holds the run's advance lock. */
export async function withAdvanceLock(mainRoot, workflowRunId, advance) {
  const hold = acquireAdvanceLock(mainRoot, workflowRunId);
  try {
    return await advance(hold);
  } finally {
    hold.release();
  }
}

/** Run `action(hold)` while this process holds the run's advance lock; for a caller that does not advance. */
export function withAdvanceLockSync(mainRoot, workflowRunId, action) {
  const hold = acquireAdvanceLock(mainRoot, workflowRunId);
  try {
    return action(hold);
  } finally {
    hold.release();
  }
}
