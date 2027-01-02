#!/usr/bin/env node
// Runs the whole test suite and Rust workspace on the trunk tip, once per new tip. The branch and land gates run only the
// tests a change can affect, so between releases this is the run that certifies the trunk and reaches the heavy
// tests those selections leave out. A red is raised to the supervisor.
//
// Each run checks the tip out anew in a worktree beside the project; the build output lives in that worktree's
// cargo target directory beside it, so it is reused from run to run.
// With no change against its own HEAD, `fgos coding test run` runs everything. `--record` asks the run to record what
// each test reads: this is the only scheduled run that does, and later runs select by those lists.
// Only a run that happened is recorded: a tree that could not be set up, or a run that never got to its tests, leaves
// the tip to be tried again.

import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { isMainModule } from './lib/is-main-module.mjs';
import { commitAt, createGitInspect, ensureScriptAddon, gitPortOptions, inspectEntries } from './lib/git-ports.mjs';

export const TRUNK = 'main';
const NAME = 'nightly-full-suite-run';

function trunkTip(root) {
  ensureScriptAddon();
  return commitAt(root, TRUNK);
}

/** The blob paths under `prefix` at `revision`. */
function blobsUnder(inspect, revision, prefix) {
  const paths = [];
  let cursor = null;
  do {
    const page = inspect.listTree({ revision, prefix, cursor, maxEntries: 4096 });
    paths.push(...page.entries.filter((entry) => entry.kind === 'blob').map((entry) => entry.path));
    cursor = page.nextCursor;
  } while (cursor);
  return paths;
}

/** `{ relative, bytes }` of each of `paths` as committed at `revision`; one that cannot be read throws. */
function committedFiles(inspect, revision, paths) {
  if (paths.length === 0) return [];
  return inspect.pathsAtRevision({ revision, paths, maxBlobBytes: 16 * 1024 * 1024 }).map(({ path: name, value }) => {
    const relative = Buffer.from(name).toString();
    if (value.kind !== 'present') throw new Error(`${relative} at ${revision.slice(0, 10)}: ${value.cause ?? value.kind}`);
    return { relative, bytes: Buffer.from(value.bytes) };
  });
}

// `fgos worktree create` leaves the tracked `.fgos` files out of a linked checkout, and without them no verb finds a
// project there. The tip's committed bytes go back in, as `release check` does for its own checkout.
function carryCommittedState(root, tree, tip) {
  ensureScriptAddon();
  const inspect = createGitInspect(gitPortOptions(root));
  const paths = blobsUnder(inspect, tip, '.fgos');
  if (paths.length === 0) throw new Error(`${tip.slice(0, 10)} carries no .fgos: the run tree would be no project`);
  for (const { relative, bytes } of committedFiles(inspect, tip, paths)) {
    const file = path.join(tree, relative);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, bytes);
  }
}

/** Whether every directory between `tree` and `relative` is a real one, or not there at all. */
function parentsAreOwn(tree, relative) {
  let dir = tree;
  return relative.split('/').slice(0, -1).every((part) => {
    dir = path.join(dir, part);
    return fs.lstatSync(dir, { throwIfNoEntry: false })?.isDirectory() ?? true;
  });
}

// The suite may rewrite tracked files of the run tree, and the door then refuses to remove it, which would stop every
// later run. After that refusal each rewritten file is copied under `.fgos/runtime/`, then gets its committed bytes
// back. Each attempt has its own copy directory. Hidden `.fgos` files show in no status, so each of them is compared.
function restoreRewritten(root, tree, log) {
  ensureScriptAddon();
  const inspect = createGitInspect({ ...gitPortOptions(root), repoPath: tree });
  const head = inspect.resolveCommit({ name: 'HEAD' });
  const changed = inspectEntries((page) => inspect.status({ untracked: 'none', ...page }))
    .filter((entry) => !entry.untracked).map((entry) => entry.path);
  const hidden = blobsUnder(inspect, head, '.fgos').filter((name) => fs.existsSync(path.join(tree, Buffer.from(name).toString())));
  const keptRoot = path.join(root, '.fgos', 'runtime', 'nightly-full-suite-rewritten');
  let kept = null;
  for (const { relative, bytes } of committedFiles(inspect, head, [...changed, ...hidden])) {
    const file = path.join(tree, relative);
    // A link or a file in a parent's place would lead the write out of the tree.
    if (!parentsAreOwn(tree, relative)) continue;
    const now = fs.lstatSync(file, { throwIfNoEntry: false });
    // A link or a directory in a file's place is not the suite's rewrite: the door keeps refusing it.
    if (now && !now.isFile()) continue;
    if (now) {
      const current = fs.readFileSync(file);
      if (current.equals(bytes)) continue;
      if (!kept) {
        fs.mkdirSync(keptRoot, { recursive: true });
        kept = fs.mkdtempSync(path.join(keptRoot, `${head.slice(0, 10)}-`));
      }
      fs.mkdirSync(path.dirname(path.join(kept, relative)), { recursive: true });
      fs.writeFileSync(path.join(kept, relative), current);
    }
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, bytes);
    log(`nightly full suite: the last run rewrote ${relative}; ${now ? `its copy is in ${kept}, ` : ''}committed bytes restored`);
  }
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
  if (fs.existsSync(tree)) {
    const remove = () => worktree('remove', tree, '--delivered-to', TRUNK, '--discard-ignored');
    try {
      remove();
    } catch (error) {
      // Only a refusal about rewritten files is ours to answer; any other leaves the tree as it is.
      if (!/worktree-(worker-state|dirty)-preserved/.test(error.message)) throw error;
      restoreRewritten(root, tree, log);
      remove();
    }
  }
  worktree('create', tree, '--detach', '--base', tip);
  carryCommittedState(root, tree, tip);
  const result = call('fgos', ['coding', 'test', 'run', '--base', 'HEAD', '--record'], { cwd: tree, env, stdio: 'inherit' });
  // No status (not started, or killed), a signal's `128+n`, or a refusal (2 precondition, 4 usage): no test answered.
  if (result.status === null || result.status >= 128 || result.status === 2 || result.status === 4) {
    log(`nightly full suite: ${tip.slice(0, 10)} did not run (${result.error?.message ?? `status ${result.status}`}); nothing recorded`);
    return 1;
  }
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
