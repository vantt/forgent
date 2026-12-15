// test-deps.mjs -- the test dependency map and the selection made from it.
//
// The map is MEASURED, never hand-written: a full run with FGOS_TEST_DEP_RECORD_TO set has each test file's
// processes record the repository paths they touch (scripts/lib/test-dep-recorder.mjs), and `buildDepMap` folds
// those records into `{ tests: { <test file>: [<dep>, ...] } }`. A change affects a test when it touches a path in
// that test's list: the file itself, a file inside a directory the test listed (a directory dep ends in `/`), or,
// for the Rust workspace, any source of it when the test starts a built binary (a `rust:` dep).
//
// Nothing is dropped silently: a test file the map has never seen (new, or never recorded) is always selected, a
// changed test file is always selected, and a map that is missing or unreadable selects everything.

import fs from 'node:fs';
import path from 'node:path';
import { REPO_ROOT } from '../run-tests.mjs';
import { ensureScriptAddon, inspectRepo } from './git-ports.mjs';
import { replaceDurably } from '../../src/native/door.mjs';
import { observe } from '../../src/native/process-identity.mjs';
import { inspectEntries } from '../../src/git/git-paths.mjs';

const JS_FILE = /\.(mjs|js|cjs)$/;
const SKIP_DIRS = new Set(['node_modules', 'target', '.git', '.fgos']);
// A relative module specifier in `import ... from`, `import(...)`, `import '...'` and `require(...)`.
const SPECIFIER = /(?:\bfrom\s*|\bimport\s*\(?\s*|\brequire\s*\(\s*)['"](\.{1,2}\/[^'"]+)['"]/g;
const EXTENSIONS = ['', '.mjs', '.js', '.cjs', '/index.mjs', '/index.js'];

export const DEP_MAP_VERSION = 1;
// A test selected only through a dependency, whose suite-baseline cost is at least this many CPU seconds, is left to the
// full run on main. 69 of 493 files are this heavy and carry 69% of the suite's CPU.
export const DEFER_OVER_SECONDS = 20;
// Where the map lives, relative to the MAIN checkout (a linked worktree and a land candidate read the same one): run
// output of this machine, never a tracked file, so regenerating it adds no commit to main.
export const DEP_MAP_PATH = '.fgos/runtime/test-deps.json';

// What counts as "the Rust workspace" for a change: its crates, manifests and toolchain pin.
const RUST_SOURCE_PREFIXES = ['packages/', 'apps/', 'components/'];
const RUST_SOURCE_FILES = new Set(['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'rust-toolchain']);
// Paths whose bytes are produced by a run, never by a change: not a dependency of any test.
const RUN_OUTPUT_PREFIXES = ['.fgos/runtime/', '.fgos/logs/'];
// Loadable native libraries under .fgos/runtime/ (fgos.node) are always dependencies when probed or loaded; staged
// binaries (fgos, fgctl) are only dependencies when started (recorded as rust:bin:<name>), never from fs probes alone.
const LOADABLE_ARTIFACTS = { 'fgos.node': 'fgos-node-addon', 'libfgos_node_addon.so': 'fgos-node-addon' };
// The built artifacts under target/ a test starts, copies or loads, by file name, and the cargo package that builds each.
const ARTIFACT_PACKAGES = { fgos: 'fgos', fgctl: 'fgctl', ...LOADABLE_ARTIFACTS };

/**
 * One recorded path as the map stores it: a stable dep, a `rust:<package>` dep for a built artifact (the cargo package
 * that builds it), or null when it is run output no change can touch.
 */
export function normalizeDep(dep) {
  if (dep.startsWith('cmd:')) return 'rust:workspace';
  if (dep.startsWith('rust:bin:')) return `rust:${dep.slice('rust:bin:'.length)}`;
  if (RUN_OUTPUT_PREFIXES.some((prefix) => dep.startsWith(prefix))) {
    const name = dep.slice(dep.lastIndexOf('/') + 1);
    return LOADABLE_ARTIFACTS[name] ? `rust:${LOADABLE_ARTIFACTS[name]}` : null;
  }
  if (dep.startsWith('target/') || dep.includes('/target/')) {
    const name = dep.slice(dep.lastIndexOf('/') + 1);
    return ARTIFACT_PACKAGES[name] ? `rust:${ARTIFACT_PACKAGES[name]}` : null;
  }
  return dep;
}

/** Folds recorder records (`{ owner, deps }` per process) into `{ <test>: Set<dep> }`, each test listing itself. */
function foldRecords(records, only = null) {
  const byTest = new Map();
  for (const record of records) {
    if (!record || typeof record.owner !== 'string' || !Array.isArray(record.deps)) continue;
    if (only !== null && !only.has(record.owner)) continue;
    const set = byTest.get(record.owner) ?? new Set();
    for (const dep of record.deps) {
      const normal = normalizeDep(dep);
      if (normal !== null) set.add(normal);
    }
    set.add(record.owner);
    byTest.set(record.owner, set);
  }
  return byTest;
}

/** The stored map for `tests` (`{ <test>: Iterable<dep> }`): every path once in `paths`, each test listing indexes into it. */
function packMap(tests, { sha, generatedAt, recorded }) {
  const names = Object.keys(tests).sort();
  const paths = [...new Set(names.flatMap((name) => [...tests[name]]))].sort();
  const index = new Map(paths.map((p, i) => [p, i]));
  const packed = {};
  for (const name of names) packed[name] = [...new Set(tests[name])].map((p) => index.get(p)).sort((a, b) => a - b);
  return { version: DEP_MAP_VERSION, sha, generatedAt, recorded, paths, tests: packed };
}

/** Folds recorder records into the dependency map; every test is recorded at `generatedAt`. */
export function buildDepMap(records, { sha = null, generatedAt = new Date().toISOString() } = {}) {
  const tests = Object.fromEntries(foldRecords(records));
  return packMap(tests, { sha, generatedAt, recorded: Object.fromEntries(Object.keys(tests).map((name) => [name, generatedAt])) });
}

/**
 * `base` (a map as `readDepMap` returns it) with the entry of each test file in `passed` replaced by what `records`
 * say; every other entry stays as it was, and `sha` stays the full-run baseline. A test absent from `base` is added.
 * Each replaced test is stamped `recordedAt` in `recorded`.
 */
export function mergeDepMap(base, records, { passed, recordedAt = new Date().toISOString() }) {
  const tests = { ...base.tests };
  const recorded = { ...base.recorded };
  for (const [name, deps] of foldRecords(records, new Set(passed))) { tests[name] = deps; recorded[name] = recordedAt; }
  return { ...packMap(tests, { sha: base.sha, generatedAt: base.generatedAt, recorded }), updatedAt: recordedAt };
}

/** Writes the map through the durable-file door (a temporary file, a rename), so a reader never sees half of it. */
export function writeDepMapAtomic(mapPath, map) {
  ensureScriptAddon();
  fs.mkdirSync(path.dirname(mapPath), { recursive: true });
  replaceDurably(path.dirname(mapPath), path.basename(mapPath), `${JSON.stringify(map)}\n`, 0o644);
}

const sleepMs = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
// Only a process the door proves absent (or a zombie) is gone; an unreadable one counts as alive.
const pidAlive = (pid) => { ensureScriptAddon(); return !['absent', 'zombie'].includes(observe(pid).kind); };

/**
 * Runs `fn` while holding `<mapPath>.lock`, created exclusively and holding the owner's pid: a second writer waits for it,
 * and a lock whose owner no longer runs is taken over. `fn` reads the map afresh, so two writers never lose each other's entries.
 */
export function withDepMapLock(mapPath, fn, { waitMs = 15000 } = {}) {
  const lock = `${mapPath}.lock`;
  fs.mkdirSync(path.dirname(mapPath), { recursive: true });
  const deadline = Date.now() + waitMs;
  for (;;) {
    try {
      fs.writeFileSync(lock, String(process.pid), { flag: 'wx' });
      break;
    } catch (err) {
      if (err.code !== 'EEXIST') throw err;
      let owner = 0;
      try { owner = Number(fs.readFileSync(lock, 'utf8').trim()); } catch { continue; }
      if (!(owner > 0) || !pidAlive(owner)) { fs.rmSync(lock, { force: true }); continue; }
      if (Date.now() > deadline) throw new Error(`${lock} is held by process ${owner}`);
      sleepMs(50);
    }
  }
  try { return fn(); } finally { fs.rmSync(lock, { force: true }); }
}

export function readRecords(jsonlPath) {
  const records = [];
  for (const line of fs.readFileSync(jsonlPath, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    try { records.push(JSON.parse(line)); } catch { /* a torn line from a killed process */ }
  }
  return records;
}

/** The map at `mapPath`, or `{ error }` (never throws) when it is absent or not a map of this version. */
export function readDepMap(mapPath) {
  try {
    const map = JSON.parse(fs.readFileSync(mapPath, 'utf8'));
    if (map?.version !== DEP_MAP_VERSION || typeof map.tests !== 'object' || map.tests === null || !Array.isArray(map.paths)) return { error: `${mapPath} is not a version ${DEP_MAP_VERSION} dependency map` };
    // A map written before entries carried their own time has every entry at the time of its full run.
    const recorded = Object.fromEntries(Object.keys(map.tests).map((test) => [test, map.recorded?.[test] ?? map.generatedAt ?? null]));
    return { map: { ...map, recorded, tests: Object.fromEntries(Object.entries(map.tests).map(([test, ids]) => [test, ids.map((i) => map.paths[i])])) } };
  } catch (err) {
    return { error: `no readable dependency map at ${mapPath}: ${err.code ?? err.message}` };
  }
}

export const isRustSource = (p) => RUST_SOURCE_FILES.has(p) || RUST_SOURCE_PREFIXES.some((prefix) => p.startsWith(prefix));
const isRustChange = (changes) => changes.some((c) => isRustSource(c.path));

/**
 * Selects the test files a set of changes affects.
 *
 * `changes` is `[{ path, status }]` (rename halves already flattened: collectChangedPaths). `allTests` is every
 * discovered test file, repo-relative. `rustCrates` is the cargo packages the change touches or reaches: `[]` when no
 * Rust source changed, `null` when the whole workspace is affected. Returns `{ selected: string[], reasons: { <test>: string }, unmapped, untouched }`:
 * `unmapped` are the tests selected only because the map has never seen them.
 */
export function selectAffected({ map, changes, allTests, rustCrates = isRustChange(changes) ? null : [] }) {
  const paths = [...new Set(changes.map((c) => c.path))];
  // A file the importer closure added changed only through a module it imports: a dependency, not its own edit.
  const edited = new Set(changes.filter((c) => c.source !== 'importer').map((c) => c.path));
  const reasons = {};
  const select = (test, reason) => { if (!(test in reasons)) reasons[test] = reason; };
  const known = new Set(Object.keys(map.tests));
  const unmapped = [];

  for (const test of allTests) {
    if (!known.has(test)) { select(test, 'not in the dependency map'); unmapped.push(test); continue; }
    if (edited.has(test)) { select(test, 'the test file itself changed'); continue; }
    if (paths.includes(test)) { select(test, 'imports a changed module'); continue; }
    for (const dep of map.tests[test]) {
      if (dep.startsWith('rust:')) {
        const package_ = dep.slice('rust:'.length);
        const hit = rustCrates === null || (package_ === 'workspace' ? rustCrates.length > 0 : rustCrates.includes(package_));
        if (hit) { select(test, `uses ${dep}, which a Rust change rebuilds`); break; }
        continue;
      }
      const hit = dep.endsWith('/') ? paths.find((p) => p.startsWith(dep)) : paths.find((p) => p === dep);
      if (hit) { select(test, `reads ${dep}, changed: ${hit}`); break; }
    }
  }
  const selected = allTests.filter((test) => test in reasons);
  return { selected, reasons, unmapped, untouched: allTests.length - selected.length };
}

// A crate's own test, bench and example sources: built only into that crate's test targets, never into an artifact.
const CRATE_TEST_DIRS = ['tests/', 'benches/', 'examples/'];

/**
 * The workspace crate directories a change touches, or null for "the whole workspace": `source` the crates whose own
 * artifact changes, `testOnly` the crates touched only under their `tests/`, `benches/` or `examples/` directory (their
 * own `cargo test -p` runs; nothing that links them is rebuilt). A file inside a package directory but outside any
 * crate (a contract JSON beside `rust/`) belongs to every crate of that package; a path under a package root that
 * `isOtherWorkspace` names (a Cargo workspace of its own, such as the excluded gateway) reaches nothing here; any
 * other Rust path owned by no known package, and a workspace manifest, widen to the whole workspace.
 */
export function changedCrateDirs(paths, crateDirs, isOtherWorkspace = () => false) {
  const source = new Set();
  const tests = new Set();
  for (const p of paths) {
    if (RUST_SOURCE_FILES.has(p)) return null;
    if (!RUST_SOURCE_PREFIXES.some((prefix) => p.startsWith(prefix))) continue;
    const owner = crateDirs.filter((dir) => p === dir || p.startsWith(`${dir}/`)).sort((a, b) => b.length - a.length)[0];
    if (owner !== undefined) {
      const inside = p.slice(owner.length + 1);
      (CRATE_TEST_DIRS.some((dir) => inside.startsWith(dir)) ? tests : source).add(owner);
      continue;
    }
    const packageRoot = p.split('/').slice(0, 2).join('/');
    const members = crateDirs.filter((dir) => dir.startsWith(`${packageRoot}/`));
    if (members.length === 0 && isOtherWorkspace(packageRoot)) continue;
    if (members.length === 0) return null;
    for (const dir of members) source.add(dir);
  }
  return { source: [...source], testOnly: [...tests].filter((dir) => !source.has(dir)) };
}

/**
 * Splits a selection into the tests the check runs now and the heavy ones it leaves to the full run on main. A test is
 * deferred only when it is selected through a dependency and its recorded cost is at least `deferOverSeconds`: a changed
 * test file, and a test the map has never seen, always run. `weights` is repo-relative path -> seconds of CPU.
 */
export function deferHeavy({ selected, reasons, weights, deferOverSeconds }) {
  if (!(deferOverSeconds > 0)) return { run: selected, deferred: [] };
  const mustRun = (test) => /^the test file itself changed|^not in the dependency map/.test(reasons[test] ?? '');
  const deferred = selected.filter((test) => !mustRun(test) && (weights[test] ?? 0) >= deferOverSeconds);
  return { run: selected.filter((test) => !deferred.includes(test)), deferred };
}

export const repoRelativeTests = (root, files) => files.map((file) => path.relative(root, file).split(path.sep).join('/'));

function walkJs(root, dir = '', out = []) {
  for (const entry of fs.readdirSync(path.join(root, dir), { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (!SKIP_DIRS.has(entry.name)) walkJs(root, path.posix.join(dir, entry.name), out);
    } else if (entry.isFile() && JS_FILE.test(entry.name)) {
      out.push(path.posix.join(dir, entry.name));
    }
  }
  return out;
}

/**
 * The current import graph of the checkout's JavaScript: importee -> the files that import it by a relative specifier.
 * The recorded map says what a test loaded when it was recorded; this graph says who imports whom now, so a module that
 * gained an import since the recording still reaches the tests of its importers.
 */
export function importerGraph(root, files = walkJs(root), read = (rel) => fs.readFileSync(path.join(root, rel), 'utf8')) {
  const known = new Set(files);
  const importers = new Map();
  for (const file of files) {
    let source;
    try { source = read(file); } catch { continue; }
    for (const match of source.matchAll(SPECIFIER)) {
      const base = path.posix.normalize(path.posix.join(path.posix.dirname(file), match[1]));
      const target = EXTENSIONS.map((ext) => `${base}${ext}`).find((candidate) => known.has(candidate));
      if (target === undefined) continue;
      if (!importers.has(target)) importers.set(target, new Set());
      importers.get(target).add(file);
    }
  }
  return importers;
}

/**
 * `paths` plus the files whose import of them, direct or through other files, the recorded map may not hold.
 * The walk goes up the whole importer graph; an importer is added when `isNew(importer, imported)` says that import
 * edge is new since the map was recorded. An edge that existed then was followed by every test that loaded the
 * importer, so that test's record already holds the imported file and all it imports; a test that reaches the change
 * through a new edge further up is selected through that edge's importer. Without `isNew` every importer is added.
 */
export function withImporters(paths, importers, isNew = () => true) {
  const out = new Set(paths);
  const seen = new Set(paths);
  const queue = [...paths];
  while (queue.length > 0) {
    const imported = queue.pop();
    for (const importer of importers.get(imported) ?? []) {
      if (!out.has(importer) && isNew(importer, imported)) out.add(importer);
      if (!seen.has(importer)) { seen.add(importer); queue.push(importer); }
    }
  }
  return [...out];
}

/** Whether `source`, the text of `file`, imports `target` by a relative specifier. */
function importsTarget(file, source, target) {
  for (const match of source.matchAll(SPECIFIER)) {
    const base = path.posix.normalize(path.posix.join(path.posix.dirname(file), match[1]));
    if (EXTENSIONS.some((ext) => `${base}${ext}` === target)) return true;
  }
  return false;
}

/**
 * Whether the edge "`importer` imports `imported`" is new since commit `sha`: true when the importer is absent there,
 * did not import that file there, or cannot be read there. No `sha`: every edge counts as new.
 * `readAt(file)` is the file's text at `sha` (null when absent there).
 */
export function importEdgeNewSince({ root, sha, readAt = sha ? textAtRevision(root, sha) : null }) {
  if (!sha) return () => true;
  const before = new Map();
  const textAt = (file) => {
    if (!before.has(file)) {
      let text;
      try { text = readAt(file); } catch { text = undefined; /* unreadable: every edge of it is followed */ }
      before.set(file, text);
    }
    return before.get(file);
  };
  return (importer, imported) => {
    const text = textAt(importer);
    return typeof text !== 'string' || !importsTarget(importer, text, imported);
  };
}

/** A file's text at `revision` through the git port, null when absent there; throws when it cannot be read. */
function textAtRevision(root, revision) {
  let inspect = null;
  return (file) => {
    inspect ??= inspectRepo(root);
    const [entry] = inspect.pathsAtRevision({ revision, paths: [[...Buffer.from(file)]], maxBlobBytes: 32 * 1024 * 1024 });
    if (entry?.value.kind === 'present') return Buffer.from(entry.value.bytes).toString('utf8');
    if (entry?.value.kind === 'absent') return null;
    throw new Error(`${file} at ${revision}: ${entry?.value.kind ?? 'no answer'}`);
  };
}

// -- what changed ---------------------------------------------------------

// Same worktree-shared-dependency symlink entries scripts/test-timing.mjs
// already excludes (its own SYMLINKED_BUILD_ARTIFACT_ENTRIES): a worktree
// that symlinks in node_modules/target for fast dependency reuse reports
// them as a bare untracked path (no trailing slash, unlike a genuinely
// untracked real directory) -- without this exclusion, EVERY selector run in
// ANY such worktree would see a spurious "unknown" changed path and escalate
// to full every single time, silently defeating the selector's whole purpose
// in exactly the worktree setup this repo's own tooling encourages. Found via
// P05 shadow evaluation.
const SYMLINKED_BUILD_ARTIFACT_PATHS = new Set(['node_modules', 'target']);

const text = (bytes) => Buffer.from(bytes).toString('utf8');

/**
 * Collects every changed path since `base` (default `main`), from four
 * independent sources, each tagged so `--explain` can show provenance:
 * committed (merge-base..HEAD), staged, unstaged, untracked. Renames are
 * detected on every diff and keep BOTH old and new paths (the old path as
 * its own row, `renameOf` pointing forward); a rename's old path is never
 * silently dropped. Returns `{ error }` (never throws) when the base cannot
 * be resolved -- a missing or invalid `--base` is a selection-time
 * condition, not a crash.
 */
export function collectChangedPaths({ cwd = REPO_ROOT, base = 'main' } = {}) {
  let inspect;
  let head;
  let mergeBase;
  try {
    inspect = inspectRepo(cwd);
    head = inspect.resolveCommit({ name: 'HEAD' });
    const baseCommit = inspect.resolveCommit({ name: base });
    if (typeof head !== 'string' || typeof baseCommit !== 'string') throw new Error('unresolved');
    mergeBase = inspect.compareCommits({ left: baseCommit, right: head }).mergeBase;
    if (!mergeBase) throw new Error('no merge base');
  } catch {
    return { error: `invalid or unresolvable base "${base}"` };
  }

  const rows = [];
  const tag = (list, source) => list.forEach((r) => rows.push({ ...r, source }));
  const diff = (sides) => inspectEntries((page) => inspect.diff({ ...page, ...sides, renames: true }))
    .map((e) => ({ status: String.fromCharCode(e.change), path: text(e.path), ...(e.from && { oldPath: text(e.from) }) }));

  try {
    tag(diff({ before: mergeBase, after: head }), 'committed');
    tag(diff({ before: head, index: true }), 'staged');
    tag(diff({ index: true, worktree: true }), 'unstaged');
    tag(inspectEntries((page) => inspect.status({ ...page, untracked: 'all' }))
      .filter((e) => e.untracked)
      .map((e) => ({ status: 'A', path: text(e.path) }))
      .filter((r) => !SYMLINKED_BUILD_ARTIFACT_PATHS.has(r.path)), 'untracked');
  } catch (err) {
    return { error: `git read failed: ${err.message}` };
  }

  // Flatten renames into two independent path entries (old + new) so
  // downstream matching never has to special-case a two-path row; dedupe
  // by (path, source) while keeping every distinct source label.
  const byPathSource = new Map();
  for (const row of rows) {
    if (row.oldPath) {
      const oldKey = `${row.oldPath}::${row.source}`;
      if (!byPathSource.has(oldKey)) byPathSource.set(oldKey, { path: row.oldPath, status: 'D', source: row.source, renamedTo: row.path });
    }
    const key = `${row.path}::${row.source}`;
    if (!byPathSource.has(key)) byPathSource.set(key, { path: row.path, status: row.status, source: row.source, renamedFrom: row.oldPath ?? null });
  }

  return { mergeBase, changes: Array.from(byPathSource.values()) };
}

/** Every path that differs between the commits `from` and `to` (a rename lists both halves), or `{ error }`. */
export function collectRangeChanges({ cwd = REPO_ROOT, from, to }) {
  try {
    const inspect = inspectRepo(cwd);
    const before = inspect.resolveCommit({ name: from });
    const after = inspect.resolveCommit({ name: to });
    if (typeof before !== 'string' || typeof after !== 'string') throw new Error('unresolved');
    const rows = inspectEntries((page) => inspect.diff({ ...page, before, after, renames: true }));
    const changes = rows.flatMap((e) => [
      { path: text(e.path), status: String.fromCharCode(e.change), source: 'range' },
      ...(e.from ? [{ path: text(e.from), status: 'D', source: 'range' }] : []),
    ]);
    return { changes };
  } catch (err) {
    return { error: `cannot read the changes from ${from} to ${to}: ${String(err.message).split('\n')[0]}` };
  }
}

// -- measuring the selection ----------------------------------------------

/**
 * What the OLD map's selection would have skipped. `changes` are the paths changed since the old map's commit (importers
 * already added), `failed` the test files that failed in a full run, `newMap` what that run recorded.
 * `selected`: what the old map selects, deferral off. `misses`: failing files outside it. `drift`: files whose new
 * dependencies reach a changed path although the old map did not select them, with the reason the new map gives.
 */
export function auditSelection({ oldMap, newMap, changes, allTests, rustCrates, failed }) {
  const before = selectAffected({ map: oldMap, changes, allTests, rustCrates });
  const chosen = new Set(before.selected);
  const after = selectAffected({ map: newMap, changes, allTests, rustCrates });
  return {
    selected: before.selected,
    misses: failed.filter((test) => !chosen.has(test)),
    drift: after.selected.filter((test) => !chosen.has(test) && test in newMap.tests).map((test) => ({ test, via: after.reasons[test] })),
  };
}

// -- run metrics ------------------------------------------------------------

export const RUN_METRICS_PATH = '.fgos/runtime/test-affected-runs.jsonl';
export const AUDIT_PATH = '.fgos/runtime/test-affected-audit.jsonl';

/** Appends one JSON line; a failure is one warning and never changes the caller's outcome. */
export function appendJsonLine(file, entry, warn = (m) => console.error(m)) {
  try {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.appendFileSync(file, `${JSON.stringify(entry)}\n`);
  } catch (err) {
    warn(`test-affected: could not write ${file}: ${err.message}`);
  }
}

const quantile = (sorted, q) => (sorted.length === 0 ? null : sorted[Math.min(sorted.length - 1, Math.ceil(q * sorted.length) - 1)]);
const round = (n, digits = 1) => (n === null ? null : Number(n.toFixed(digits)));

/** What the metrics lines say: runs, share run full and why, wall median and p90, median selected share, deferred files. */
export function summarizeRuns(entries) {
  const full = entries.filter((e) => e.mode === 'full');
  const selectedRuns = entries.filter((e) => e.mode === 'selected' && e.counts?.all > 0);
  const reasons = new Map();
  for (const e of full) {
    const kind = String(e.why ?? 'unknown').replace(/\/[^\s:]+/g, '<path>').split(':')[0];
    reasons.set(kind, (reasons.get(kind) ?? 0) + 1);
  }
  const walls = entries.map((e) => (e.nodeSeconds ?? 0) + (e.cargoSeconds ?? 0)).sort((a, b) => a - b);
  const shares = selectedRuns.map((e) => e.counts.selected / e.counts.all).sort((a, b) => a - b);
  return {
    runs: entries.length,
    fullShare: entries.length === 0 ? null : round(full.length / entries.length, 3),
    fullReasons: [...reasons].sort((a, b) => b[1] - a[1]).map(([why, count]) => ({ why, count })),
    wallMedian: round(quantile(walls, 0.5)),
    wallP90: round(quantile(walls, 0.9)),
    selectedShareMedian: round(quantile(shares, 0.5), 3),
    deferredTotal: entries.reduce((sum, e) => sum + (e.counts?.deferred ?? 0), 0),
  };
}

/** The lines of a JSONL file that parse; a torn or foreign line is skipped. Absent file: no lines. */
export function readJsonLines(file) {
  let raw;
  try { raw = fs.readFileSync(file, 'utf8'); } catch { return []; }
  const out = [];
  for (const line of raw.split('\n')) {
    if (!line.trim()) continue;
    try { out.push(JSON.parse(line)); } catch { /* torn line */ }
  }
  return out;
}
