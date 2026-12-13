#!/usr/bin/env node
// measure-selector.mjs -- precision and recall of scripts/test-affected.mjs over past commits on main.
//
//   node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs precision [--commits 40] [--json]
//   node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs recall    [--commits 200] [--json]
//   node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs probe --paths <p1,p2,...> [--json]
//   every mode also takes --map <file> (another dependency map) and --ref <ref> (default main)
//
// Read-only: it reads git history, the live dependency map of the main checkout (.fgos/runtime/test-deps.json) and
// `cargo metadata --offline`; it runs no test and writes nothing.
//
// precision: for each of the last N first-parent commits of main whose diff against its first parent touches code
//   (src, bin, scripts, apps, packages, components, test, Cargo.*), it calls the selector's own `plan()` with that diff
//   and prints how many Node test files it selects and runs and how many crates `cargo test -p` gets. Commits are
//   classed: rust-test-only (every code path is a file under a crate's tests/ directory), rust-src, js-only, other.
// recall: for each of the last N code commits that changed both test files and other code, it selects with the
//   non-test paths only and checks that every co-changed test file the map knows is still selected (Node), and that
//   the crate owning every co-changed Rust test file is still in the `cargo test -p` set (Rust). A co-changed test is
//   the commit author's own statement that the test proves that code, so a selection that drops it is a miss.
//
// probe: what one hand-named change selects (each path counted as modified), e.g. a single crate test file.
//
// The import graph and the crate graph are read from the current checkout, not from each commit: an approximation
// that is the same for the before and after measurement.

import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const { plan, workspaceCrates } = await import(path.join(REPO, 'scripts', 'test-affected.mjs'));
const { collectRangeChanges } = await import(path.join(REPO, 'scripts', 'lib', 'test-deps.mjs'));

const args = process.argv.slice(2);
const mode = args[0];
const flag = (name, fallback) => { const i = args.indexOf(name); return i === -1 ? fallback : args[i + 1]; };
const json = args.includes('--json');
const want = Number(flag('--commits', mode === 'recall' ? 200 : 40));
const ref = flag('--ref', 'main');
// --map <file>: measure against another dependency map (a freshly recorded one in scratch); default is the live map.
const mapPath = flag('--map', null);
if (!['precision', 'recall', 'probe'].includes(mode)) { console.error('usage: measure-selector.mjs precision|recall [--commits N] [--ref main] [--map <file>] [--json] | probe --paths <p1,p2> [--map <file>]'); process.exit(2); }

const CODE = /^(src|bin|scripts|apps|packages|components|test)\/|^Cargo\.(toml|lock)$/;
const NODE_TEST = /^test\/.*\.test\.mjs$/;
const RUST_TEST = /^(apps|packages|components)\/.+\/tests\/.+\.rs$/;
const isTest = (p) => NODE_TEST.test(p) || RUST_TEST.test(p);

const crates = workspaceCrates(REPO);
const ownerCrate = (p) => crates.filter((c) => p.startsWith(`${c.dir}/`)).sort((a, b) => b.dir.length - a.dir.length)[0]?.name ?? null;
const commits = execFileSync('git', ['-C', REPO, 'rev-list', '--first-parent', '--max-count=2000', ref], { encoding: 'utf8' }).split('\n').filter(Boolean);

function classOf(code) {
  if (code.length > 0 && code.every((p) => RUST_TEST.test(p))) return 'rust-test-only';
  if (code.some((p) => /\.rs$|Cargo\.(toml|lock)$/.test(p))) return 'rust-src';
  if (code.some((p) => /\.(mjs|js|cjs)$/.test(p))) return 'js-only';
  return 'other';
}
const median = (xs) => { if (xs.length === 0) return null; const s = [...xs].sort((a, b) => a - b); return s[Math.floor((s.length - 1) / 2)]; };
const selectWith = (changes) => plan({ base: 'measure', cwd: REPO, collect: () => ({ changes }), ...(mapPath && { mapPath: path.resolve(mapPath) }) });

if (mode === 'probe') {
  const paths = String(flag('--paths', '')).split(',').filter(Boolean);
  const r = selectWith(paths.map((p) => ({ path: p, status: 'M', source: 'probe' })));
  // Tests selected only because they read a crate directory or a crate file (the addon fingerprint walk records these).
  const readsCrate = r.full ? [] : r.selected.filter((t) => /^reads (apps|packages|components)\/[^ ]*(rust|fgos|fgctl)[^ ]*/.test(r.reasons[t] ?? ''));
  const out = { mode, paths, full: r.full, selected: r.full ? r.allTests.length : r.selected.length, run: r.full ? r.allTests.length : r.run.length, crates: r.full || r.crates === null ? 'all' : r.crates.tests, rustWhy: r.rustWhy ?? r.why, readsCrate };
  console.log(json ? JSON.stringify(out, null, 2) : `probe ${paths.join(' ')}: selected ${out.selected}, run ${out.run}, selected for reading a crate path ${readsCrate.length}, cargo test -p: ${Array.isArray(out.crates) ? out.crates.join(' ') || 'none' : out.crates} (${out.rustWhy})`);
  process.exit(0);
}

const rows = [];
for (const sha of commits) {
  if (rows.length >= want) break;
  const got = collectRangeChanges({ cwd: REPO, from: `${sha}^1`, to: sha });
  if (got.error) continue;
  const code = [...new Set(got.changes.map((c) => c.path))].filter((p) => CODE.test(p));
  if (code.length === 0) continue;
  if (mode === 'precision') {
    const r = selectWith(got.changes);
    rows.push({ sha: sha.slice(0, 10), class: classOf(code), full: r.full, selected: r.full ? r.allTests.length : r.selected.length, run: r.full ? r.allTests.length : r.run.length, all: r.allTests.length, crates: r.full || r.crates === null ? 'all' : r.crates.tests.length, ...(r.full && { why: r.why }) });
  } else {
    const tests = code.filter(isTest);
    const rest = got.changes.filter((c) => !isTest(c.path));
    if (tests.length === 0 || !rest.some((c) => CODE.test(c.path))) continue;
    const r = selectWith(rest);
    const nodeTests = tests.filter((t) => NODE_TEST.test(t) && r.allTests.includes(t));
    const rustCrates = [...new Set(tests.filter((t) => RUST_TEST.test(t)).map(ownerCrate).filter(Boolean))];
    const nodeMiss = r.full ? [] : nodeTests.filter((t) => !r.selected.includes(t));
    const rustMiss = r.full || r.crates === null ? [] : rustCrates.filter((c) => !r.crates.tests.includes(c));
    rows.push({ sha: sha.slice(0, 10), nodeExpected: nodeTests.length, rustExpected: rustCrates.length, nodeMiss, rustMiss, full: r.full });
  }
}

if (mode === 'precision') {
  const byClass = {};
  for (const row of rows) (byClass[row.class] ??= []).push(row);
  const summary = Object.fromEntries(Object.entries(byClass).map(([k, list]) => [k, { commits: list.length, medianSelected: median(list.map((r) => r.selected)), medianRun: median(list.map((r) => r.run)), maxSelected: Math.max(...list.map((r) => r.selected)), medianCrates: median(list.map((r) => (r.crates === 'all' ? crates.length : r.crates))) }]));
  const out = { mode, ref, commits: rows.length, medianSelected: median(rows.map((r) => r.selected)), summary, rows };
  if (json) console.log(JSON.stringify(out, null, 2));
  else {
    console.log(`precision over ${rows.length} code commits of ${ref}: median ${out.medianSelected} Node test files selected`);
    for (const [k, s] of Object.entries(summary)) console.log(`  ${k}: ${s.commits} commits, median selected ${s.medianSelected}, median run ${s.medianRun}, max ${s.maxSelected}, median crates tested ${s.medianCrates}`);
    for (const r of rows) console.log(`  ${r.sha} ${r.class.padEnd(14)} selected ${String(r.selected).padStart(3)} run ${String(r.run).padStart(3)} crates ${r.crates}${r.full ? ` (full: ${r.why})` : ''}`);
  }
} else {
  const expected = rows.reduce((n, r) => n + r.nodeExpected + r.rustExpected, 0);
  const misses = rows.flatMap((r) => [...r.nodeMiss.map((t) => `${r.sha} ${t}`), ...r.rustMiss.map((c) => `${r.sha} crate ${c}`)]);
  const out = { mode, ref, commits: rows.length, expected, missed: misses.length, recall: expected === 0 ? null : (expected - misses.length) / expected, misses };
  if (json) console.log(JSON.stringify(out, null, 2));
  else {
    console.log(`recall over ${rows.length} commits that changed tests with code: ${expected - misses.length} of ${expected} co-changed tests still selected (${out.recall === null ? 'n/a' : (out.recall * 100).toFixed(1)}%)`);
    for (const m of misses) console.log(`  miss ${m}`);
  }
}
