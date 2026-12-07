// Shared fixture for runner-loop tests whose workers run as Unit runs (`runUnit`).
//
// A loop worker runs confined: it can write only its own worktree, never git, never the main
// checkout's `.fgos/`, never a file elsewhere on disk. `runUnit` reads the runner config from the
// main checkout's project config, never from the caller's memory. So a test that hands the
// loop a runner config also has to put it on disk, with executors the Unit can bind: each one
// with a bwrap-confined cli invocation, and a capability pool for each step the loop dispatches.

import fs from 'node:fs';
import path from 'node:path';
import { capabilityServedBy, writeProjectConfig, readProjectConfig } from '../helpers/config-fixture.mjs';

const CONFINED_INVOCATION_ID = 'cli';

// The executor id each loop step resolves to (executorIdForWork) and the capability its Unit
// asks for (workUnitFor): the executing step and the discovery sweep.
export const LOOP_STEP_EXECUTORS = Object.freeze({
  'code:implement': 'fgos-coding-implement',
  'coding:discover': 'fgos-coding-discovering',
});

function confinedEntry(entry) {
  if (!entry || typeof entry !== 'object') return entry;
  if (Array.isArray(entry.invocations) && entry.invocations.length > 0) return entry;
  // The launch fields of the default executor move onto the invocation: an executor entry holds none.
  const { command, args, adapter: _adapter, env, permissionMode: _permissionMode, promptDelivery: _promptDelivery, interactiveMode: _interactiveMode, liveOutput: _liveOutput, ...rest } = entry;
  return {
    kind: 'agent',
    allowCrossProvider: true,
    // An executor that names no family would be filed under its command path, which has no model cell.
    ...(entry.providerModel || entry.provider ? {} : { providerModel: 'claude' }),
    ...rest,
    invocations: [{
      id: CONFINED_INVOCATION_ID,
      via: 'cli',
      adapter: 'cli-spawn',
      confinement: { backend: 'bwrap' },
      command,
      args: args ?? [],
      ...(env ? { env } : {}),
    }],
  };
}

/**
 * The runner config a confined loop worker can bind with. A config that names only the global
 * `executor` gets that executor registered under each loop step's executor id; every executor
 * without invocations gets a bwrap-confined cli one; each loop step's capability gets a pool
 * naming its executor unless the config already declares it.
 */
export function confinedRunnerConfig(config = {}) {
  const executors = { ...(config.executors ?? {}) };
  for (const executorId of Object.values(LOOP_STEP_EXECUTORS)) {
    if (!executors[executorId] && config.executor) executors[executorId] = { ...config.executor };
  }
  for (const [id, entry] of Object.entries(executors)) executors[id] = confinedEntry(entry);
  const capabilities = { ...(config.capabilities ?? {}) };
  for (const [capability, executorId] of Object.entries(LOOP_STEP_EXECUTORS)) {
    if (!capabilities[capability] && executors[executorId]) capabilities[capability] = capabilityServedBy(executorId, capability, { tier: config.defaults?.tier });
  }
  // The walk after a failure follows the families `tierFallback` lists, so the fixture lists the families its executors serve.
  const families = [...new Set(Object.values(executors).filter((entry) => entry?.kind !== 'tool' && entry?.providerModel).map((entry) => entry.providerModel))];
  const tierFallback = config.tierFallback ?? Object.fromEntries(['nano', 'mini', 'standard', 'advanced', 'flagship', 'frontier'].map((tier) => [tier, families]));
  // A project config in the seat-binding schema: the loader refuses one that has no marker.
  // The raw `executor` key is already copied into each loop step's executor; passing it on would mount a second, family-less executor.
  const { executor: _legacyExecutor, ...rest } = config;
  return { ...rest, executors, capabilities, ...(families.length > 0 ? { tierFallback } : {}), patterns: { ...(config.patterns ?? {}), seatBinding: { schema: 1 } } };
}

/** Write `config` as the runner block of the project config of `repoRoot`, keeping other blocks. */
export function persistRunnerConfig(repoRoot, config) {
  let existing = {};
  try { existing = readProjectConfig(repoRoot); } catch { /* none yet */ }
  writeProjectConfig(repoRoot, { ...existing, runner: config });
}

/** The Unit runs the loop started in this repo, oldest first, each with its unit.json record. */
export function unitRuns(repoRoot) {
  const dir = path.join(repoRoot, '.fgos', 'assignments');
  if (!fs.existsSync(dir)) return [];
  return fs.readdirSync(dir)
    .filter((name) => name.startsWith('unit-run-'))
    .sort()
    .flatMap((unitRunId) => {
      try {
        return [{ unitRunId, record: JSON.parse(fs.readFileSync(path.join(dir, unitRunId, 'unit.json'), 'utf8')) }];
      } catch {
        return [];
      }
    });
}

/** How many worker processes the loop actually launched in this repo: one settled run each. */
export function countWorkerRuns(repoRoot) {
  let n = 0;
  for (const { unitRunId } of unitRuns(repoRoot)) {
    const roleDir = path.join(repoRoot, '.fgos', 'assignments', unitRunId, 'producer');
    if (!fs.existsSync(roleDir)) continue;
    for (const attempt of fs.readdirSync(roleDir)) {
      const runs = path.join(roleDir, attempt, 'runs');
      if (fs.existsSync(runs)) n += fs.readdirSync(runs).length;
    }
  }
  return n;
}

/**
 * Worker-side source for a script body: how many Unit runs of this repo existed before this one
 * (the current run's own directory is already there when the worker starts).
 */
export function priorUnitRunsSource(repoRoot) {
  const dir = JSON.stringify(path.join(repoRoot, '.fgos', 'assignments'));
  return `(() => { try { return Math.max(0, fs.readdirSync(${dir}).filter((n) => n.startsWith('unit-run-')).length - 1); } catch { return 0; } })()`;
}
