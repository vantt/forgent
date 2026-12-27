#!/usr/bin/env node
// Runs the whole test suite and Rust workspace on the trunk tip, once per new tip. The branch, land and release
// gates run only the tests a change can affect, so this is the run that certifies the trunk and the only one that
// reaches the heavy tests those selections leave out. A red is raised to the supervisor.
//
// Each run checks the tip out anew in a worktree beside the project; the build output lives in that worktree's
// cargo target directory beside it, so it is reused from run to run.
// With no change against its own HEAD, `fgos coding test run` runs everything.

import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { isMainModule } from './lib/is-main-module.mjs';
import { commitAt, ensureScriptAddon } from './lib/git-ports.mjs';

export const TRUNK = 'main';
const NAME = 'nightly-full-suite-run';

function trunkTip(root) {
  ensureScriptAddon();
  return commitAt(root, TRUNK);
}

export function nightlyFullSuite(root, { run = spawnSync, tipOf = trunkTip, log = console.log, inherited = process.env } = {}) {
  const call = (program, args, options = {}) => run(program, args, { cwd: root, encoding: 'utf8', ...options });
  const tip = tipOf(root);
  const stateFile = path.join(root, '.fgos', 'runtime', 'nightly-full-suite.json');
  let last = null;
  try {
    last = JSON.parse(fs.readFileSync(stateFile, 'utf8'));
  } catch {
    // No record yet.
  }
  if (last?.tip === tip) {
    log(`nightly full suite: ${tip.slice(0, 10)} already ran (${last.green ? 'green' : 'red'})`);
    return 0;
  }
  const worktrees = path.join(path.dirname(root), `${path.basename(root)}-worktrees`);
  const tree = path.join(worktrees, NAME);
  // The run is this tree's own: nothing of the caller's fgOS identity or queue switches reaches its tests.
  const env = Object.fromEntries(Object.entries(inherited).filter(([name]) => !name.startsWith('FGOS_')));
  env.CARGO_TARGET_DIR = path.join(worktrees, 'targets', NAME);
  const worktree = (...args) => {
    const out = call('fgos', ['worktree', ...args]);
    if (out.status !== 0) throw new Error(`fgos worktree ${args.join(' ')} failed: ${String(out.stderr).trim()}`);
  };
  if (fs.existsSync(tree)) worktree('remove', tree, '--delivered-to', TRUNK, '--discard-ignored');
  worktree('create', tree, '--detach', '--base', tip);
  const result = call('fgos', ['coding', 'test', 'run', '--base', 'HEAD'], { cwd: tree, env, stdio: 'inherit' });
  const green = result.status === 0;
  fs.mkdirSync(path.dirname(stateFile), { recursive: true });
  fs.writeFileSync(stateFile, `${JSON.stringify({ tip, green, at: new Date().toISOString() })}\n`);
  if (green) return 0;
  const reason = `trunk red: the daily full run failed at ${tip.slice(0, 10)} (${tree})`;
  const raised = call('fgos', ['supervisor', 'raise', '--kind', 'coordination-help', '--ref', 'release', '--reason', reason]);
  if (raised.status !== 0) log(`nightly full suite: the red could not be raised: ${String(raised.stderr).trim()}`);
  log(`nightly full suite: ${reason}`);
  return 1;
}

if (isMainModule(import.meta.url)) process.exit(nightlyFullSuite(process.cwd()));
