#!/usr/bin/env node
// test-affected.mjs -- run only the tests a change can affect.
//
//   node scripts/test-affected.mjs build --from <deps.jsonl> [--out <map>]   fold a recorded full run into the map
//   node scripts/test-affected.mjs refresh [-- <run-tests args>]             run the whole suite recording dependencies, then
//                                                                            rebuild the map from it (the check of record)
//   node scripts/test-affected.mjs plan  [--base main] [--json]              what a change selects, and why
//   node scripts/test-affected.mjs run   [--base main] [--only node|rust] [--defer-over <s>] [--record] [-- <run-tests args>]
//                                                                            run it: the selected node test files
//                                                                            and `cargo test -p` for the touched crates;
//                                                                            --record also refreshes the map entry of each
//                                                                            file that passed
//   node scripts/test-affected.mjs report                                    what the recorded runs say (runs, full share, wall, ...)
//
// The selection reads the measured dependency map (scripts/lib/test-deps.mjs), never a hand-written table. A map
// that is missing or unreadable, or a base that does not resolve, runs the whole suite and the whole workspace:
// an unexplained change is never a smaller run. The full suite stays the check of record on main (`npm test`).

import fs from 'node:fs';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { REPO_ROOT, DEFAULT_TEST_ROOT, DEP_RECORD_ENV, FAILED_FILES_ENV, discoverTestFiles, stageLockDriver } from './run-tests.mjs';
import { acquireFullSuiteQueue, isHeavyRun, QUEUE_HELD_ENV } from './lib/full-suite-queue.mjs';
import { isMainModule } from './lib/is-main-module.mjs';
import { readSuiteBaseline } from './test-proof-inventory.mjs';
import { inspectRepo, mainCheckoutRoot } from './lib/git-ports.mjs';
import { AUDIT_PATH, DEP_MAP_PATH, DEFER_OVER_SECONDS, RUN_METRICS_PATH, appendJsonLine, auditSelection, buildDepMap, changedCrateDirs, collectChangedPaths, collectRangeChanges, deferHeavy, importerGraph, importEdgeNewSince, isRustSource, mergeDepMap, readDepMap, readJsonLines, readRecords, repoRelativeTests, selectAffected, summarizeRuns, withDepMapLock, withImporters, writeDepMapAtomic } from './lib/test-deps.mjs';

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
 * `artifacts`: the crates whose source changed and every crate whose built artifact links one of them (a built binary
 * or addon a Node test starts changes with them). `tests`: those plus every crate whose own tests link one of them as a
 * dev-dependency, plus every crate touched only under its `tests/`, `benches/` or `examples/` (a test-only change runs
 * that crate's own tests and rebuilds nothing), the set `cargo test -p` has to run.
 */
export function affectedCrates(paths, crates, isOtherWorkspace) {
  const dirs = changedCrateDirs(paths, crates.map((c) => c.dir), isOtherWorkspace);
  if (dirs === null) return null;
  const artifacts = new Set(crates.filter((c) => dirs.source.includes(c.dir)).map((c) => c.name));
  for (let grew = true; grew;) {
    grew = false;
    for (const crate of crates) {
      if (!artifacts.has(crate.name) && crate.deps.some((d) => artifacts.has(d))) { artifacts.add(crate.name); grew = true; }
    }
  }
  const tests = new Set(artifacts);
  for (const crate of crates) if (crate.devDeps.some((d) => artifacts.has(d)) || dirs.testOnly.includes(crate.dir)) tests.add(crate.name);
  return { artifacts: [...artifacts].sort(), tests: [...tests].sort() };
}

/** The Rust crates a set of changed paths reaches, and a sentence saying how that was decided. */
function rustReach(paths, cwd, crateGraph) {
  if (!paths.some(isRustSource)) return { crates: { artifacts: [], tests: [] }, rustWhy: 'no Rust source changed' };
  try {
    // A package root holding its own Cargo.lock is a Cargo workspace of its own (the gateway), which this workspace never builds.
    const crates = affectedCrates(paths, crateGraph(cwd), (dir) => fs.existsSync(path.join(cwd, dir, 'Cargo.lock')));
    return { crates, rustWhy: crates === null ? 'a workspace manifest or an unowned Rust path changed' : `${crates.artifacts.length} crate(s) rebuilt, ${crates.tests.length} with tests to run` };
  } catch (err) {
    return { crates: null, rustWhy: `crate graph unreadable (${err.message.split('\n')[0]})` };
  }
}

/**
 * What `changes` select against `map`: the crates reached, the importers of changed JavaScript added, then the
 * selection. `edgeIsNew` says whether an import edge is new since the map's commit (seam; default reads the importer at
 * `map.sha` through the git port).
 */
function selectFor({ map, changes, allTests, cwd, crateGraph = workspaceCrates, edgeIsNew = importEdgeNewSince({ root: cwd, sha: map.sha }) }) {
  const paths = [...new Set(changes.map((c) => c.path))];
  const { crates, rustWhy } = rustReach(paths, cwd, crateGraph);
  // A changed JavaScript file also changes what every file importing it does. The map's records already hold every
  // import edge that existed at its commit, so only the importer of an edge new since then joins the change.
  const reached = withImporters(paths.filter((p) => /\.(mjs|js|cjs)$/.test(p)), importerGraph(cwd), edgeIsNew);
  const withReached = [...changes, ...reached.filter((p) => !paths.includes(p)).map((p) => ({ path: p, status: 'M', source: 'importer' }))];
  return { paths, crates, rustWhy, changes: withReached, rustCrates: crates === null ? null : crates.artifacts, ...selectAffected({ map, changes: withReached, allTests, rustCrates: crates === null ? null : crates.artifacts }) };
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
  const { paths, crates, rustWhy, selected, reasons, unmapped, untouched } = selectFor({ map, changes: collected.changes, allTests, cwd });
  const { run, deferred } = deferHeavy({ selected, reasons, weights, deferOverSeconds });
  const refreshed = Object.values(map.recorded).filter((at) => at !== map.generatedAt).length;
  return { full: false, allTests, paths, mapSha: map.sha, refreshedEntries: refreshed, selected, reasons, unmapped, untouched, run, deferred, crates, rustWhy };
}

/**
 * `--base` names the ref a change is measured against. A release run that has a release on record names its commit in
 * `FGOS_RELEASE_BASE`, because its checkout is the trunk tip itself and `main` would read as no change; an explicit
 * `--base` still wins, and with neither the base is `main`.
 */
export function parseArgs(argv, env = process.env) {
  const out = { command: argv[0], base: env.FGOS_RELEASE_BASE || 'main', json: false, from: null, out: null, only: null, deferOver: null, record: false, rest: [] };
  const split = argv.indexOf('--');
  const own = split === -1 ? argv.slice(1) : argv.slice(1, split);
  out.rest = split === -1 ? [] : argv.slice(split + 1);
  for (let i = 0; i < own.length; i++) {
    if (own[i] === '--base') out.base = own[++i];
    else if (own[i] === '--json') out.json = true;
    else if (own[i] === '--from') out.from = own[++i];
    else if (own[i] === '--out') out.out = own[++i];
    else if (own[i] === '--only') out.only = own[++i];
    else if (own[i] === '--record') out.record = true;
    else if (own[i] === '--defer-over') out.deferOver = Number(own[++i]);
    else throw new Error(`unknown argument ${own[i]}`);
  }
  return out;
}

function printPlan(result, json) {
  if (json) { console.log(JSON.stringify(result, null, 2)); return; }
  if (result.full) { console.log(`full run: ${result.why}`); return; }
  console.log(`changed paths: ${result.paths.length}; map built at ${result.mapSha ?? 'unknown commit'}${result.refreshedEntries > 0 ? `, ${result.refreshedEntries} entries refreshed since` : ''}`);
  console.log(`node tests: ${result.selected.length} of ${result.allTests.length} selected (${result.unmapped.length} only because the map has not seen them); ${result.run.length} run now, ${result.deferred.length} heavy deferred to the full run`);
  if (result.deferred.length > 0) console.log(`  deferred (each costs at least ${DEFER_OVER_SECONDS} s of CPU in the suite baseline): ${result.deferred.join(', ')}`);
  for (const test of result.selected.slice(0, 40)) console.log(`  ${test}  <- ${result.reasons[test]}`);
  if (result.selected.length > 40) console.log(`  ... and ${result.selected.length - 40} more`);
  console.log(`rust: ${result.crates === null ? 'whole workspace' : result.crates.tests.length === 0 ? 'none' : `cargo test -p ${result.crates.tests.join(' -p ')}`} (${result.rustWhy})`);
}

const runtimeFile = (...parts) => path.join(mainCheckoutRoot(REPO_ROOT), '.fgos', 'runtime', ...parts);
const headSha = () => inspectRepo(REPO_ROOT).resolveCommit({ name: 'HEAD' });
const readLines = (file) => (fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean) : []);
/** The test files among `known` that a run's reporter saw fail, repo-relative (a test that itself runs a failing fixture reports it too). */
const readFailedFiles = (file, known) => [...new Set(readLines(file).map((abs) => path.relative(REPO_ROOT, abs).split(path.sep).join('/')))].filter((rel) => known.includes(rel)).sort();
/** A freshly built stored map in the spelled-out form `readDepMap` returns. */
const spelledOut = (stored) => ({ ...stored, tests: Object.fromEntries(Object.entries(stored.tests).map(([test, ids]) => [test, ids.map((i) => stored.paths[i])])) });

/** The metrics line of one run: what was planned, what ran, how long each part took. */
function runMetrics({ base, result, ran, nodeSeconds, cargoSeconds, nodeStatus, cargoStatus, rust, rerun }) {
  let sha = null;
  try { sha = headSha(); } catch { /* the line is still worth writing */ }
  const all = result.allTests.length;
  return {
    at: new Date().toISOString(), sha, base,
    mode: result.full ? 'full' : 'selected', ...(result.full && { why: result.why }),
    counts: { all, selected: result.full ? all : result.selected.length, run: ran, deferred: result.full ? 0 : result.deferred.length, unmapped: result.full ? 0 : result.unmapped.length },
    rust, nodeSeconds, cargoSeconds, nodeStatus, cargoStatus, ...(rerun && { rerun }),
  };
}

/** After a recorded run: the entry of each file that passed is replaced in the map; failed files keep their old one. */
function mergeRecorded({ record, failedLog, ranFiles, status }) {
  try {
    const failed = readFailedFiles(failedLog, ranFiles);
    if (status !== 0 && failed.length === 0) { console.error('test-affected: the run failed without naming a file, so the map is unchanged'); return; }
    const passed = ranFiles.filter((file) => !failed.includes(file));
    const mapPath = path.join(mainCheckoutRoot(REPO_ROOT), DEP_MAP_PATH);
    const merged = withDepMapLock(mapPath, () => {
      const { map, error } = readDepMap(mapPath);
      if (error) { console.error(`test-affected: nothing to update: ${error}; run \`refresh\` once first`); return null; }
      const next = mergeDepMap(map, fs.existsSync(record) ? readRecords(record) : [], { passed });
      writeDepMapAtomic(mapPath, next);
      return next;
    });
    if (merged) console.log(`test-affected: updated the map entries of ${passed.length} passing test files${failed.length ? `; kept the old entries of ${failed.length} failing` : ''}`);
  } catch (err) {
    console.error(`test-affected: the map was not updated: ${err.message}`);
  }
}

/**
 * A red Node run whose reporter named at most RERUN_LIMIT failing files runs those files once more, alone, with the
 * same runner arguments. Green on that second run means the files are flaky, not broken: the run counts as green and
 * the files are printed and recorded in the run's metrics line (`rerun.flaky`), so a flaky test still shows. A red
 * run that names no file (a runner refusal, a suite report check) or more files than the limit is not rerun: that is
 * a broken change, and a second run would only double its cost. Returns null when nothing was rerun.
 */
export const RERUN_LIMIT = 10;
export function rerunFailed({ failed, rest, spawn = spawnSync }) {
  if (failed.length === 0 || failed.length > RERUN_LIMIT) return null;
  console.error(`test-affected: ${failed.length} test file(s) failed; running them once more, alone: ${failed.join(' ')}`);
  const started = Date.now();
  const status = spawn(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), ...failed, ...rest], { cwd: REPO_ROOT, stdio: 'inherit', env: process.env }).status ?? 1;
  const seconds = (Date.now() - started) / 1000;
  if (status === 0) console.error(`test-affected: FLAKY: passed only on the second run: ${failed.join(' ')}`);
  return { files: failed, status, seconds, ...(status === 0 && { flaky: failed }) };
}

/**
 * What a plan will run, read once so the queue rule and the run itself cannot disagree: the argv and files each child
 * gets, whether each child runs at all, and the two heaviness inputs `isHeavyRun` reads. `nodeFiles` counts what the
 * Node child is given (a full run is every test file); `rustScope` is `'workspace'`, the reached crates, or null for no
 * cargo at all.
 */
function jobShape(result, { only, rest }) {
  const nodeArgs = result.full ? [...rest] : [...result.run, ...rest];
  const ranFiles = result.full ? result.allTests : result.run;
  const runsNode = only !== 'rust' && (result.full || result.run.length > 0);
  const rustNone = !result.full && result.crates !== null && result.crates.tests.length === 0;
  const runsCargo = only !== 'node' && !rustNone;
  const cargoArgs = result.full || result.crates === null ? ['--workspace'] : result.crates.tests.flatMap((name) => ['-p', name]);
  return {
    nodeArgs, ranFiles, runsNode, runsCargo, cargoArgs,
    nodeFiles: runsNode ? ranFiles.length : 0,
    rustScope: !runsCargo ? null : result.full || result.crates === null ? 'workspace' : result.crates.tests,
  };
}

/**
 * The run itself: the Node child over the selected files, then cargo over the reached crates. `queued` says the caller
 * already holds the machine-wide queue, so the Node child is marked never to wait on its own parent. Seams, so a run
 * is provable without a real suite: `spawnNode`/`spawnCargo` (the two children), `runtime` (the main checkout's
 * `.fgos/runtime`) and `env`.
 */
function runBody(result, { base, only, record, rest }, { spawnNode, spawnCargo, runtime, env, queued = false }) {
  let status = 0;
  const { nodeArgs, ranFiles, runsNode, runsCargo, cargoArgs } = jobShape(result, { only, rest });
  const recording = record && runsNode && !(result.full && rest.length > 0);
  if (record && runsNode && !recording) console.error('test-affected: --record needs the whole file set: not recording a full run with extra run-tests arguments');
  const scratch = path.join(runtime, 'tmp');
  const recordFile = path.join(scratch, `test-deps-${process.pid}.jsonl`);
  const failedLog = path.join(scratch, `test-failed-${process.pid}.txt`);
  let nodeSeconds = null;
  let nodeStatus = null;
  let rerun = null;
  if (runsNode) {
    fs.mkdirSync(scratch, { recursive: true });
    const childEnv = { ...env, [FAILED_FILES_ENV]: failedLog, ...(queued && { [QUEUE_HELD_ENV]: '1' }), ...(recording && { [DEP_RECORD_ENV]: recordFile }) };
    const started = Date.now();
    nodeStatus = spawnNode(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), ...nodeArgs], { cwd: REPO_ROOT, stdio: 'inherit', env: childEnv }).status ?? 1;
    nodeSeconds = (Date.now() - started) / 1000;
    if (recording) mergeRecorded({ record: recordFile, failedLog, ranFiles, status: nodeStatus });
    if (nodeStatus !== 0) {
      rerun = rerunFailed({ failed: readFailedFiles(failedLog, ranFiles), rest });
      if (rerun?.status === 0) nodeStatus = 0;
    }
    status = nodeStatus;
    fs.rmSync(recordFile, { force: true });
    fs.rmSync(failedLog, { force: true });
  }
  let cargoSeconds = null;
  let cargoStatus = null;
  if (runsCargo) {
    const started = Date.now();
    cargoStatus = spawnCargo('cargo', ['test', ...cargoArgs], { cwd: REPO_ROOT, stdio: 'inherit' }).status ?? 1;
    cargoSeconds = (Date.now() - started) / 1000;
    status = status || cargoStatus;
  }
  try {
    const rust = result.full || result.crates === null ? 'all' : result.crates.tests.length === 0 ? 'none' : { artifacts: result.crates.artifacts.length, tests: result.crates.tests.length };
    appendJsonLine(path.join(runtime, path.basename(RUN_METRICS_PATH)), runMetrics({ base, result, ran: runsNode ? ranFiles.length : 0, nodeSeconds, cargoSeconds, nodeStatus, cargoStatus, rust, rerun }));
  } catch (err) {
    console.error(`test-affected: run metrics not written: ${err.message}`);
  }
  return status;
}

/**
 * Runs the plan, inside the machine-wide full-suite queue when the job is heavy: the plan is computed and printed first
 * (so a run made to wait says what it is about to run), then `isHeavyRun` decides once -- a job as big as a suite stages
 * this checkout's lock driver, takes the queue and holds it across both children, and the Node child is marked so the
 * run it starts never waits on its own parent. A light job never stages and never waits. Returns the exit status.
 *
 * Seams, so the hold is provable without a real suite: `planRun` (what to run), `stage` (the lock driver), `queue` (the
 * lock), plus `runBody`'s own `spawnNode`/`spawnCargo`/`runtime`/`env`.
 */
export function run({ base, only, deferOver, record, rest }, {
  planRun = plan,
  stage = stageLockDriver,
  queue = acquireFullSuiteQueue,
  spawnNode = spawnSync,
  spawnCargo = spawnSync,
  runtime = runtimeFile(),
  env = process.env,
} = {}) {
  const result = planRun({ base, ...(deferOver === null ? {} : { deferOverSeconds: deferOver }) });
  printPlan(result, false);
  const seams = { spawnNode, spawnCargo, runtime, env };
  if (!isHeavyRun(jobShape(result, { only, rest }))) return runBody(result, { base, only, record, rest }, seams);
  // The queue is a kernel lock taken through this checkout's door: stage its driver before asking for it.
  stage(env);
  const release = queue({ env });
  try {
    return runBody(result, { base, only, record, rest }, { ...seams, queued: true });
  } finally {
    release();
  }
}

/**
 * How many failures the OLD map's selection (importers and Rust crates included, nothing deferred) would have skipped
 * between its commit and `to`, and which files' new dependencies drifted onto a changed path. Never throws.
 */
export function audit({ oldMap, newMap, to, failed, allTests, cwd = REPO_ROOT, readChanges = collectRangeChanges, crateGraph = workspaceCrates }) {
  const line = { at: new Date().toISOString(), from: oldMap?.sha ?? null, to, failing: failed.length };
  if (!oldMap) return { ...line, skipped: 'no previous map' };
  if (!oldMap.sha) return { ...line, skipped: 'the previous map names no commit' };
  try {
    const got = readChanges({ cwd, from: oldMap.sha, to });
    if (got.error) return { ...line, skipped: got.error };
    const reach = selectFor({ map: oldMap, changes: got.changes, allTests, cwd, crateGraph });
    const result = auditSelection({ oldMap, newMap, changes: reach.changes, allTests, rustCrates: reach.rustCrates, failed });
    return { ...line, changedPaths: reach.paths.length, selected: result.selected.length, misses: result.misses, drift: result.drift, refreshedEntries: Object.values(oldMap.recorded).filter((at) => at !== oldMap.generatedAt).length };
  } catch (err) {
    return { ...line, skipped: `audit failed: ${String(err.message).split('\n')[0]}` };
  }
}

function printAudit(line) {
  if (line.skipped) { console.log(`test-affected audit: skipped (${line.skipped})`); return; }
  const names = (list) => (list.length === 0 ? '' : `: ${list.slice(0, 10).join(', ')}${list.length > 10 ? ', ...' : ''}`);
  console.log(`test-affected audit: map at ${line.from.slice(0, 10)} to ${line.to.slice(0, 10)}: ${line.changedPaths} changed paths, ${line.selected} tests selected, ${line.failing} failed`);
  console.log(`test-affected audit: ${line.misses.length} failing files the old map would have skipped${names(line.misses)}`);
  console.log(`test-affected audit: ${line.drift.length} files whose dependencies drifted onto a changed path${names(line.drift.map((d) => `${d.test} (${d.via})`))}`);
}

/** Runs the whole suite with every test file recording what it touches, then rebuilds the map from that record. */
function refresh({ rest }) {
  const scratch = runtimeFile('tmp');
  fs.mkdirSync(scratch, { recursive: true });
  const record = path.join(scratch, `test-deps-${process.pid}.jsonl`);
  const failedLog = path.join(scratch, `test-failed-${process.pid}.txt`);
  try {
    const status = spawnSync(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), ...rest], {
      cwd: REPO_ROOT, stdio: 'inherit', env: { ...process.env, [DEP_RECORD_ENV]: record, [FAILED_FILES_ENV]: failedLog },
    }).status ?? 1;
    if (!fs.existsSync(record)) { console.error('test-affected refresh: the run recorded nothing, the map is unchanged'); return status || 1; }
    const sha = headSha();
    const map = buildDepMap(readRecords(record), { sha });
    const out = path.join(mainCheckoutRoot(REPO_ROOT), DEP_MAP_PATH);
    // The old map is read before it is replaced: it is what the audit judges.
    const old = readDepMap(out);
    const allTests = repoRelativeTests(REPO_ROOT, discoverTestFiles(DEFAULT_TEST_ROOT));
    const line = audit({ oldMap: old.map ?? null, newMap: spelledOut(map), to: sha, failed: readFailedFiles(failedLog, allTests), allTests });
    appendJsonLine(runtimeFile(path.basename(AUDIT_PATH)), line);
    printAudit(line);
    withDepMapLock(out, () => writeDepMapAtomic(out, map));
    console.log(`test-affected refresh: wrote ${out}: ${Object.keys(map.tests).length} test files at ${sha}${status === 0 ? '' : ` (the run exited ${status}: a failing file records only what it reached before failing)`}`);
    return status;
  } finally {
    fs.rmSync(record, { force: true });
    fs.rmSync(failedLog, { force: true });
  }
}

function report() {
  const entries = readJsonLines(runtimeFile(path.basename(RUN_METRICS_PATH)));
  if (entries.length === 0) { console.log('test-affected report: no recorded runs yet (a `run` writes one line each)'); return; }
  const s = summarizeRuns(entries);
  console.log(`runs: ${s.runs}; ran the whole suite: ${Math.round(s.fullShare * 100)}%${s.fullReasons.length ? ` (${s.fullReasons.slice(0, 3).map((r) => `${r.why} x${r.count}`).join('; ')})` : ''}`);
  console.log(`wall seconds per run: median ${s.wallMedian}, p90 ${s.wallP90}`);
  console.log(`selected share of the suite (selected runs): median ${s.selectedShareMedian === null ? 'n/a' : `${Math.round(s.selectedShareMedian * 100)}%`}; heavy files deferred in total: ${s.deferredTotal}`);
}

if (isMainModule(import.meta.url)) {
  let args;
  try { args = parseArgs(process.argv.slice(2)); } catch (err) { console.error(`test-affected: ${err.message}`); process.exit(2); }
  if (args.command === 'build') {
    if (!args.from) { console.error('test-affected build: --from <deps.jsonl> is required'); process.exit(2); }
    const sha = headSha();
    const map = buildDepMap(readRecords(args.from), { sha });
    const out = path.resolve(args.out ?? path.join(mainCheckoutRoot(REPO_ROOT), DEP_MAP_PATH));
    withDepMapLock(out, () => writeDepMapAtomic(out, map));
    console.log(`wrote ${out}: ${Object.keys(map.tests).length} test files at ${sha}`);
  } else if (args.command === 'plan') {
    printPlan(plan({ base: args.base, ...(args.deferOver === null ? {} : { deferOverSeconds: args.deferOver }) }), args.json);
  } else if (args.command === 'run') {
    process.exitCode = run(args);
  } else if (args.command === 'refresh') {
    process.exitCode = refresh(args);
  } else if (args.command === 'report') {
    report();
  } else {
    console.error('usage: test-affected.mjs build --from <deps.jsonl> [--out <map>] | refresh [-- <run-tests args>] | report | plan [--base <ref>] [--json] | run [--base <ref>] [--record] [-- <run-tests args>]');
    process.exit(2);
  }
}
