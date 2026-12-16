#!/usr/bin/env node
// herdr-cockpit-notify.mjs — the "dashboard + attention" pane of the herdr
// operator cockpit (P40/D d3dbe7f5): polls the real fgOS CLI (`fgos questions
// list --json`, an external process through the project's installed shim)
// and fires exactly one native `herdr notification show` the first time a
// question waiting on a person is observed: an owner question of the store,
// a gate a Workflow run waits on, or an item parked on a question.
//
// HARD RULE (D d3dbe7f5): this file must never call herdr's agent-detection
// API (`herdr agent start`, any `agent_status`/`--source detection` read).
// Every real signal comes from fgOS's own question door.

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { isMainModule } from './lib/is-main-module.mjs';

/**
 * Pure: the questions waiting on a person in one `fgos questions list --json`
 * `data` value, each as `{ id, title }`: the store's questions by id, and the
 * Work layer's gates and asks by their ref.
 */
export function pendingQuestions(data) {
  const store = (data?.questions ?? []).map((q) => ({ id: q.id, title: q.headline ?? q.id }));
  const gates = (data?.work?.gates ?? []).map((g) => ({ id: g.ref, title: g.question }));
  const asks = (data?.work?.asks ?? []).map((a) => ({ id: a.ref, title: a.title ?? a.question }));
  return [...store, ...gates, ...asks];
}

/**
 * Pure: given the ids pending at the PREVIOUS poll and this poll's pending
 * questions, returns which ids are newly pending (never notified about while
 * continuously pending) and the full current pending id set. The caller
 * REPLACES its seen-set with `currentPendingIds` every cycle — a question that
 * stops pending and later pends again is treated as new again.
 */
export function detectNewPending(previouslySeenIds, pending) {
  const seen = previouslySeenIds instanceof Set ? previouslySeenIds : new Set(previouslySeenIds ?? []);
  const currentPendingIds = new Set(pending.map((q) => q.id));
  const newlyPending = [...currentPendingIds].filter((id) => !seen.has(id));
  return { newlyPending, currentPendingIds };
}

/** Pure: one compact status line — how many questions wait on a person. */
export function formatStatusLine(pending) {
  const time = new Date().toLocaleTimeString();
  return pending.length ? `[${time}] needs you: ${pending.length}` : `[${time}] (nothing waits on you)`;
}

function pollOnce(repoRoot) {
  const shim = path.join(repoRoot, '.fgos', 'installation', 'bin', 'fgos');
  if (!fs.existsSync(shim)) {
    throw new Error(`no fgos workspace shim at ${shim}; run \`fgctl init\``);
  }
  const result = spawnSync(shim, ['questions', 'list', '--json'], { cwd: repoRoot, encoding: 'utf8' });
  if (result.status !== 0 || !result.stdout) {
    throw new Error(`fgos questions list --json failed (status ${result.status}): ${result.stderr}`);
  }
  return pendingQuestions(JSON.parse(result.stdout).data);
}

function notify(question) {
  try {
    spawnSync('herdr', [
      'notification', 'show', 'fgOS: cần bạn',
      '--body', `${question.id}: ${question.title}`,
      '--sound', 'request',
    ]);
  } catch (err) {
    // observability must never crash the dashboard pane
    console.error(`herdr-cockpit-notify: notification failed for "${question.id}": ${err.message}`);
  }
}

async function runLoop({ repoRoot, intervalMs }) {
  let seenIds = new Set();
  for (;;) {
    try {
      const pending = pollOnce(repoRoot);
      console.log(formatStatusLine(pending));
      const { newlyPending, currentPendingIds } = detectNewPending(seenIds, pending);
      seenIds = currentPendingIds;
      const byId = new Map(pending.map((q) => [q.id, q]));
      for (const id of newlyPending) notify(byId.get(id));
    } catch (err) {
      console.error(`herdr-cockpit-notify: poll failed: ${err.message}`);
    }
    await new Promise((resolve) => setTimeout(resolve, intervalMs));
  }
}

function parseIntervalSeconds(argv) {
  const idx = argv.indexOf('--interval');
  const value = idx >= 0 ? Number(argv[idx + 1]) : NaN;
  return Number.isFinite(value) && value > 0 ? value : 5;
}

if (isMainModule(import.meta.url)) {
  const intervalSeconds = parseIntervalSeconds(process.argv.slice(2));
  const repoRoot = path.resolve(import.meta.dirname, '..');
  runLoop({ repoRoot, intervalMs: intervalSeconds * 1000 });
}
