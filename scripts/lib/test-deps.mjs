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
import { inspectRepo } from './git-ports.mjs';
import { inspectEntries } from '../../src/util/git-paths.mjs';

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
const RUN_PRODUCED_PREFIXES = ['.fgos/runtime/', 'target/', '.fgos/logs/'];
// The built artifacts a test starts or loads, by file name, and the cargo package that builds each.
const ARTIFACT_PACKAGES = { fgos: 'fgos', fgctl: 'fgctl', 'fgos.node': 'fgos-node-addon', 'libfgos_node_addon.so': 'fgos-node-addon' };

/**
 * One recorded path as the map stores it: a stable dep, a `rust:<package>` dep for a built artifact (the cargo package
 * that builds it), or null when it is run output no change can touch.
 */
export function normalizeDep(dep) {
  if (dep.startsWith('cmd:')) return 'rust:workspace';
  if (dep.startsWith('rust:bin:')) return `rust:${dep.slice('rust:bin:'.length)}`;
  const runProduced = RUN_PRODUCED_PREFIXES.some((prefix) => dep.startsWith(prefix)) || dep.includes('/target/');
  if (runProduced) {
    const name = dep.slice(dep.lastIndexOf('/') + 1);
    return ARTIFACT_PACKAGES[name] ? `rust:${ARTIFACT_PACKAGES[name]}` : null;
  }
  return dep;
}

/** Folds recorder records (`{ owner, deps }` per process) into the dependency map. */
export function buildDepMap(records, { sha = null, generatedAt = new Date().toISOString() } = {}) {
  const byTest = new Map();
  for (const record of records) {
    if (!record || typeof record.owner !== 'string' || !Array.isArray(record.deps)) continue;
    const set = byTest.get(record.owner) ?? new Set();
    for (const dep of record.deps) {
      const normal = normalizeDep(dep);
      if (normal !== null) set.add(normal);
    }
    set.add(record.owner);
    byTest.set(record.owner, set);
  }
  // Every path is stored once in `paths`; a test lists indexes into it (the map is read by `readDepMap`).
  const paths = [...new Set([...byTest.values()].flatMap((set) => [...set]))].sort();
  const index = new Map(paths.map((p, i) => [p, i]));
  const tests = {};
  for (const owner of [...byTest.keys()].sort()) tests[owner] = [...byTest.get(owner)].map((p) => index.get(p)).sort((a, b) => a - b);
  return { version: DEP_MAP_VERSION, sha, generatedAt, paths, tests };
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
    return { map: { ...map, tests: Object.fromEntries(Object.entries(map.tests).map(([test, ids]) => [test, ids.map((i) => map.paths[i])])) } };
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
  const reasons = {};
  const select = (test, reason) => { if (!(test in reasons)) reasons[test] = reason; };
  const known = new Set(Object.keys(map.tests));
  const unmapped = [];

  for (const test of allTests) {
    if (!known.has(test)) { select(test, 'not in the dependency map'); unmapped.push(test); continue; }
    if (paths.includes(test)) { select(test, 'the test file itself changed'); continue; }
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

/**
 * The workspace crate directories a change touches, or null for "the whole workspace". A file inside a package
 * directory but outside any crate (a contract JSON beside `rust/`) belongs to every crate of that package; a Rust
 * path owned by no known package, and a workspace manifest, widen to the whole workspace.
 */
export function changedCrateDirs(paths, crateDirs) {
  const dirs = new Set();
  for (const p of paths) {
    if (RUST_SOURCE_FILES.has(p)) return null;
    if (!RUST_SOURCE_PREFIXES.some((prefix) => p.startsWith(prefix))) continue;
    const owner = crateDirs.filter((dir) => p === dir || p.startsWith(`${dir}/`)).sort((a, b) => b.length - a.length)[0];
    if (owner !== undefined) { dirs.add(owner); continue; }
    const packageRoot = p.split('/').slice(0, 2).join('/');
    const members = crateDirs.filter((dir) => dir.startsWith(`${packageRoot}/`));
    if (members.length === 0) return null;
    for (const dir of members) dirs.add(dir);
  }
  return [...dirs];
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

/** `paths` plus every file that imports one of them, directly or through other files. */
export function withImporters(paths, importers) {
  const out = new Set(paths);
  const queue = [...paths];
  while (queue.length > 0) {
    for (const importer of importers.get(queue.pop()) ?? []) {
      if (!out.has(importer)) { out.add(importer); queue.push(importer); }
    }
  }
  return [...out];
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
