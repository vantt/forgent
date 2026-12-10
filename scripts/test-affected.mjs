#!/usr/bin/env node
// test-affected.mjs -- run only the tests a change can affect.
//
//   node scripts/test-affected.mjs build --from <deps.jsonl> [--out <map>]   fold a recorded full run into the map
//   node scripts/test-affected.mjs refresh [-- <run-tests args>]             run the whole suite recording dependencies, then
//                                                                            rebuild the map from it (the check of record)
//   node scripts/test-affected.mjs plan  [--base main] [--json]              what a change selects, and why
//   node scripts/test-affected.mjs run   [--base main] [--only node|rust] [--defer-over <s>] [-- <run-tests args>]
//                                                                            run it: the selected node test files
//                                                                            and `cargo test -p` for the touched crates
//
// The selection reads the measured dependency map (scripts/lib/test-deps.mjs), never a hand-written table. A map
// that is missing or unreadable, or a base that does not resolve, runs the whole suite and the whole workspace:
// an unexplained change is never a smaller run. The full suite stays the check of record on main (`npm test`).

import fs from 'node:fs';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { REPO_ROOT, DEFAULT_TEST_ROOT, discoverTestFiles } from './run-tests.mjs';
import { isMainModule } from './lib/is-main-module.mjs';
import { readSuiteBaseline } from './test-proof-inventory.mjs';
import { inspectRepo, mainCheckoutRoot } from './lib/git-ports.mjs';
import { DEP_MAP_PATH, DEFER_OVER_SECONDS, buildDepMap, changedCrateDirs, collectChangedPaths, deferHeavy, importerGraph, isRustSource, readDepMap, readRecords, repoRelativeTests, selectAffected, withImporters } from './lib/test-deps.mjs';

/**
 * Workspace crates as `{ name, dir, deps, devDeps }`: `dir` relative to the root, `deps` the workspace crates it links
 * into its own artifact (normal and build dependencies), `devDeps` the ones only its tests link. From cargo's metadata.
 */
export function workspaceCrates(root = REPO_ROOT, run = (cmd, args, opts) => execFileSync(cmd, args, opts)) {
  const raw = run('cargo', ['metadata', '--format-version', '1', '--no-deps', '--offline'], { cwd: root, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 });
  const members = JSON.parse(raw).packages;
  const names = new Set(members.map((p) => p.name));
  const named = (p, dev) => [...new Set(p.dependencies.filter((d) => (d.kind === 'dev') === dev).map((d) => d.name).filter((n) => names.has(n)))];
  return members.map((p) => ({
    name: p.name,
    dir: path.relative(root, path.dirname(p.manifest_path)).split(path.sep).join('/'),
    deps: named(p, false),
    devDeps: named(p, true),
  }));
}

/**
 * What a change reaches in the Rust workspace, or null for "the whole workspace".
 * `artifacts`: the touched crates and every crate whose built artifact links one of them (a built binary or addon a
 * Node test starts changes with them). `tests`: those plus every crate whose own tests link one of them as a
 * dev-dependency, the set `cargo test -p` has to run.
 */
export function affectedCrates(paths, crates) {
  const dirs = changedCrateDirs(paths, crates.map((c) => c.dir));
  if (dirs === null) return null;
  const artifacts = new Set(crates.filter((c) => dirs.includes(c.dir)).map((c) => c.name));
  for (let grew = true; grew;) {
    grew = false;
    for (const crate of crates) {
      if (!artifacts.has(crate.name) && crate.deps.some((d) => artifacts.has(d))) { artifacts.add(crate.name); grew = true; }
    }
  }
  const tests = new Set(artifacts);
  for (const crate of crates) if (crate.devDeps.some((d) => artifacts.has(d))) tests.add(crate.name);
  return { artifacts: [...artifacts].sort(), tests: [...tests].sort() };
}

export function plan({ base, deferOverSeconds = DEFER_OVER_SECONDS, weights = readSuiteBaseline().fileCpu, cwd = REPO_ROOT, mapPath = path.join(mainCheckoutRoot(cwd), DEP_MAP_PATH), collect = collectChangedPaths }) {
  const allTests = repoRelativeTests(cwd, discoverTestFiles(DEFAULT_TEST_ROOT));
  const collected = collect({ cwd, base });
  if (collected.error) return { full: true, why: collected.error, allTests };
  // Nothing differs from the base: this is the trunk tip itself (a release check runs in a clean checkout of it), which is
  // the check of record and runs everything.
  if (collected.changes.length === 0) return { full: true, why: `no change against ${base}: the trunk tip itself, so the whole suite`, allTests };
  const { map, error } = readDepMap(mapPath);
  if (error) return { full: true, why: error, allTests };
  const paths = [...new Set(collected.changes.map((c) => c.path))];
  let crates = { artifacts: [], tests: [] };
  let rustWhy = 'no Rust source changed';
  if (paths.some(isRustSource)) {
    try {
      crates = affectedCrates(paths, workspaceCrates(cwd));
      rustWhy = crates === null ? 'a workspace manifest or an unowned Rust path changed' : `${crates.artifacts.length} crate(s) rebuilt, ${crates.tests.length} with tests to run`;
    } catch (err) {
      crates = null;
      rustWhy = `crate graph unreadable (${err.message.split('\n')[0]})`;
    }
  }
  // A changed JavaScript file also changes what every file importing it does: add those importers to the change.
  const reached = withImporters(paths.filter((p) => /\.(mjs|js|cjs)$/.test(p)), importerGraph(cwd));
  const changes = [...collected.changes, ...reached.filter((p) => !paths.includes(p)).map((p) => ({ path: p, status: 'M', source: 'importer' }))];
  const selection = selectAffected({ map, changes, allTests, rustCrates: crates === null ? null : crates.artifacts });
  const { run, deferred } = deferHeavy({ selected: selection.selected, reasons: selection.reasons, weights, deferOverSeconds });
  return { full: false, allTests, paths, mapSha: map.sha, ...selection, run, deferred, crates, rustWhy };
}

function parseArgs(argv) {
  const out = { command: argv[0], base: 'main', json: false, from: null, out: null, only: null, deferOver: null, rest: [] };
  const split = argv.indexOf('--');
  const own = split === -1 ? argv.slice(1) : argv.slice(1, split);
  out.rest = split === -1 ? [] : argv.slice(split + 1);
  for (let i = 0; i < own.length; i++) {
    if (own[i] === '--base') out.base = own[++i];
    else if (own[i] === '--json') out.json = true;
    else if (own[i] === '--from') out.from = own[++i];
    else if (own[i] === '--out') out.out = own[++i];
    else if (own[i] === '--only') out.only = own[++i];
    else if (own[i] === '--defer-over') out.deferOver = Number(own[++i]);
    else throw new Error(`unknown argument ${own[i]}`);
  }
  return out;
}

function printPlan(result, json) {
  if (json) { console.log(JSON.stringify(result, null, 2)); return; }
  if (result.full) { console.log(`full run: ${result.why}`); return; }
  console.log(`changed paths: ${result.paths.length}; map built at ${result.mapSha ?? 'unknown commit'}`);
  console.log(`node tests: ${result.selected.length} of ${result.allTests.length} selected (${result.unmapped.length} only because the map has not seen them); ${result.run.length} run now, ${result.deferred.length} heavy deferred to the full run`);
  if (result.deferred.length > 0) console.log(`  deferred (each costs at least ${DEFER_OVER_SECONDS} s of CPU in the suite baseline): ${result.deferred.join(', ')}`);
  for (const test of result.selected.slice(0, 40)) console.log(`  ${test}  <- ${result.reasons[test]}`);
  if (result.selected.length > 40) console.log(`  ... and ${result.selected.length - 40} more`);
  console.log(`rust: ${result.crates === null ? 'whole workspace' : result.crates.tests.length === 0 ? 'none' : `cargo test -p ${result.crates.tests.join(' -p ')}`} (${result.rustWhy})`);
}

function run({ base, only, deferOver, rest }) {
  const result = plan({ base, ...(deferOver === null ? {} : { deferOverSeconds: deferOver }) });
  printPlan(result, false);
  let status = 0;
  const nodeArgs = result.full ? [...rest] : [...result.run, ...rest];
  if (only !== 'rust' && (result.full || result.run.length > 0)) {
    status = spawnSync(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), ...nodeArgs], { cwd: REPO_ROOT, stdio: 'inherit' }).status ?? 1;
  }
  const rustNone = !result.full && result.crates !== null && result.crates.tests.length === 0;
  const cargoArgs = result.full || result.crates === null ? ['--workspace'] : result.crates.tests.flatMap((name) => ['-p', name]);
  if (only !== 'node' && !rustNone) {
    const cargo = spawnSync('cargo', ['test', ...cargoArgs], { cwd: REPO_ROOT, stdio: 'inherit' }).status ?? 1;
    status = status || cargo;
  }
  return status;
}

/** Runs the whole suite with every test file recording what it touches, then rebuilds the map from that record. */
function refresh({ rest }) {
  const scratch = path.join(mainCheckoutRoot(REPO_ROOT), '.fgos', 'runtime', 'tmp');
  fs.mkdirSync(scratch, { recursive: true });
  const record = path.join(scratch, `test-deps-${process.pid}.jsonl`);
  try {
    const status = spawnSync(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), ...rest], {
      cwd: REPO_ROOT, stdio: 'inherit', env: { ...process.env, FGOS_TEST_DEP_RECORD_TO: record },
    }).status ?? 1;
    if (!fs.existsSync(record)) { console.error('test-affected refresh: the run recorded nothing, the map is unchanged'); return status || 1; }
    const sha = inspectRepo(REPO_ROOT).resolveCommit({ name: 'HEAD' });
    const map = buildDepMap(readRecords(record), { sha });
    const out = path.join(mainCheckoutRoot(REPO_ROOT), DEP_MAP_PATH);
    fs.writeFileSync(out, `${JSON.stringify(map)}\n`);
    console.log(`test-affected refresh: wrote ${out}: ${Object.keys(map.tests).length} test files at ${sha}${status === 0 ? '' : ` (the run exited ${status}: a failing file records only what it reached before failing)`}`);
    return status;
  } finally {
    fs.rmSync(record, { force: true });
  }
}

if (isMainModule(import.meta.url)) {
  let args;
  try { args = parseArgs(process.argv.slice(2)); } catch (err) { console.error(`test-affected: ${err.message}`); process.exit(2); }
  if (args.command === 'build') {
    if (!args.from) { console.error('test-affected build: --from <deps.jsonl> is required'); process.exit(2); }
    const sha = inspectRepo(REPO_ROOT).resolveCommit({ name: 'HEAD' });
    const map = buildDepMap(readRecords(args.from), { sha });
    const out = path.resolve(args.out ?? path.join(mainCheckoutRoot(REPO_ROOT), DEP_MAP_PATH));
    fs.mkdirSync(path.dirname(out), { recursive: true });
    fs.writeFileSync(out, `${JSON.stringify(map)}\n`);
    console.log(`wrote ${out}: ${Object.keys(map.tests).length} test files at ${sha}`);
  } else if (args.command === 'plan') {
    printPlan(plan({ base: args.base, ...(args.deferOver === null ? {} : { deferOverSeconds: args.deferOver }) }), args.json);
  } else if (args.command === 'run') {
    process.exitCode = run(args);
  } else if (args.command === 'refresh') {
    process.exitCode = refresh(args);
  } else {
    console.error('usage: test-affected.mjs build --from <deps.jsonl> [--out <map>] | refresh [-- <run-tests args>] | plan [--base <ref>] [--json] | run [--base <ref>] [-- <run-tests args>]');
    process.exit(2);
  }
}
