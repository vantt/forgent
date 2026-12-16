import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test, { after } from 'node:test';
import { pathToFileURL } from 'node:url';
import { reuseGitAddon } from '../../scripts/lib/git-addon-stage.mjs';
import { RERUN_LIMIT, affectedCrates, audit, parseArgs, plan, rerunFailed } from '../../scripts/test-affected.mjs';
import { appendJsonLine, auditSelection, buildDepMap, changedCrateDirs, collectChangedPaths, deferHeavy, importerGraph, importEdgeNewSince, mergeDepMap, normalizeDep, readDepMap, readJsonLines, readRecords, selectAffected, summarizeRuns, withDepMapLock, withImporters, writeDepMapAtomic } from '../../scripts/lib/test-deps.mjs';

const RECORDER = path.resolve('scripts/lib/test-dep-recorder.mjs');

const mapOf = (tests) => ({ version: 1, sha: 'abc', tests });
// What `readDepMap` hands back for a stored map: every test's paths spelled out.
const readFromMap = (stored) => Object.fromEntries(Object.entries(stored.tests).map(([test, ids]) => [test, ids.map((i) => stored.paths[i])]));
const change = (p, status = 'M') => ({ path: p, status, source: 'committed' });

test('a run-produced path is no dependency and a built artifact becomes a dependency on the cargo package that builds it', () => {
  assert.equal(normalizeDep('.fgos/runtime/tmp/x'), null);
  assert.equal(normalizeDep('.fgos/runtime/git-addon/h1/h2/fgos'), null, 'probing a staged host binary alone is no dependency');
  assert.equal(normalizeDep('.fgos/runtime/git-addon/h1/h2/fgos.node'), 'rust:fgos-node-addon');
  assert.equal(normalizeDep('.fgos/runtime/git-addon/h1/h2/manifest.json'), null);
  assert.equal(normalizeDep('target/debug/fgos'), 'rust:fgos');
  assert.equal(normalizeDep('target/debug/libfgos_node_addon.so'), 'rust:fgos-node-addon');
  assert.equal(normalizeDep('rust:bin:fgos'), 'rust:fgos');
  assert.equal(normalizeDep('rust:bin:fgctl'), 'rust:fgctl');
  assert.equal(normalizeDep('cmd:cargo'), 'rust:workspace');
  assert.equal(normalizeDep('src/a.mjs'), 'src/a.mjs');
});

test('records of one test file from several processes merge into one sorted dependency list that includes the file itself', () => {
  const map = buildDepMap([
    { owner: 'test/a.test.mjs', deps: ['src/b.mjs', 'src/a.mjs'] },
    { owner: 'test/a.test.mjs', deps: ['src/c.mjs', '.fgos/runtime/x'] },
    { owner: 'test/b.test.mjs', deps: [] },
    { nonsense: true },
  ], { sha: 's1' });
  assert.deepEqual(readFromMap(map)['test/a.test.mjs'], ['src/a.mjs', 'src/b.mjs', 'src/c.mjs', 'test/a.test.mjs']);
  assert.deepEqual(Object.keys(map.tests), ['test/a.test.mjs', 'test/b.test.mjs']);
  assert.equal(map.sha, 's1');
});

test('a change selects exactly the tests whose recorded dependencies it touches, and says why', () => {
  const map = mapOf({
    'test/a.test.mjs': ['src/a.mjs', 'test/a.test.mjs'],
    'test/b.test.mjs': ['src/b.mjs', 'test/b.test.mjs'],
    'test/c.test.mjs': ['core/skills/', 'test/c.test.mjs'],
  });
  const allTests = Object.keys(map.tests);
  const one = selectAffected({ map, changes: [change('src/a.mjs')], allTests });
  assert.deepEqual(one.selected, ['test/a.test.mjs']);
  assert.match(one.reasons['test/a.test.mjs'], /src\/a\.mjs/);
  assert.equal(one.untouched, 2);
  const dir = selectAffected({ map, changes: [change('core/skills/new/SKILL.md', 'A')], allTests });
  assert.deepEqual(dir.selected, ['test/c.test.mjs'], 'a file created inside a directory a test listed reaches that test');
  assert.deepEqual(selectAffected({ map, changes: [change('docs/readme.md')], allTests }).selected, [], 'a path no test reads selects nothing');
  const imported = selectAffected({ map, changes: [change('src/a.mjs'), { path: 'test/b.test.mjs', status: 'M', source: 'importer' }], allTests });
  assert.equal(imported.reasons['test/b.test.mjs'], 'imports a changed module', 'a test the importer closure reached is selected for its import, not as an edited file');
});

test('a changed test file and a test the map has never seen are always selected', () => {
  const map = mapOf({ 'test/a.test.mjs': ['src/a.mjs', 'test/a.test.mjs'] });
  const out = selectAffected({ map, changes: [change('test/a.test.mjs')], allTests: ['test/a.test.mjs', 'test/new.test.mjs'] });
  assert.deepEqual(out.selected, ['test/a.test.mjs', 'test/new.test.mjs']);
  assert.deepEqual(out.unmapped, ['test/new.test.mjs']);
});

test('a Rust change selects only the tests that use an artifact built from a touched crate', () => {
  const map = mapOf({
    'test/host.test.mjs': ['rust:fgos', 'test/host.test.mjs'],
    'test/addon.test.mjs': ['rust:fgos-node-addon', 'test/addon.test.mjs'],
    'test/cargo.test.mjs': ['rust:workspace', 'test/cargo.test.mjs'],
    'test/pure.test.mjs': ['src/a.mjs', 'test/pure.test.mjs'],
  });
  const allTests = Object.keys(map.tests);
  const sel = (rustCrates, changes = [change('packages/x/src/lib.rs')]) => selectAffected({ map, changes, allTests, rustCrates }).selected;
  assert.deepEqual(sel(['fgos']), ['test/host.test.mjs', 'test/cargo.test.mjs'], 'a change reaching only the host skips the addon tests');
  assert.deepEqual(sel(['fgos-node-addon']), ['test/addon.test.mjs', 'test/cargo.test.mjs']);
  assert.deepEqual(sel(['unrelated']), ['test/cargo.test.mjs'], 'a test that builds with cargo reruns on any Rust change');
  assert.deepEqual(sel([], [change('src/a.mjs')]), ['test/pure.test.mjs'], 'no Rust change selects no Rust test');
  assert.deepEqual(sel(null, [change('Cargo.lock')]), ['test/host.test.mjs', 'test/addon.test.mjs', 'test/cargo.test.mjs'], 'the whole workspace reaches every Rust user');
});

test('a crate change reaches the crates that link it into their artifact, and the crates whose tests link it', () => {
  const crates = [
    { name: 'base', dir: 'packages/base', deps: [], devDeps: [] },
    { name: 'mid', dir: 'packages/mid', deps: ['base'], devDeps: [] },
    { name: 'app', dir: 'apps/app', deps: ['mid'], devDeps: [] },
    { name: 'other', dir: 'packages/other', deps: [], devDeps: [] },
    { name: 'harness', dir: 'packages/harness', deps: [], devDeps: ['mid'] },
    { name: 'user-of-harness', dir: 'packages/user', deps: ['harness'], devDeps: [] },
  ];
  assert.deepEqual(affectedCrates(['packages/base/src/lib.rs'], crates), {
    artifacts: ['app', 'base', 'mid'],
    tests: ['app', 'base', 'harness', 'mid'],
  }, 'a dev-dependency adds its crate to the tests to run, not to the artifacts, and does not spread further');
  assert.deepEqual(affectedCrates(['packages/other/Cargo.toml'], crates), { artifacts: ['other'], tests: ['other'] });
  assert.equal(affectedCrates(['Cargo.lock'], crates), null);
  assert.equal(changedCrateDirs(['packages/unknown/src/x.rs'], ['packages/base']), null, 'a Rust path owned by no known crate widens to the workspace');
  const gateway = (dir) => dir === 'apps/gateway';
  assert.deepEqual(changedCrateDirs(['apps/gateway/Cargo.toml', 'apps/gateway/Cargo.lock', 'apps/gateway/src/main.rs'], ['packages/base'], gateway), { source: [], testOnly: [] }, 'a Cargo workspace of its own reaches no crate of this one');
  assert.deepEqual(affectedCrates(['apps/gateway/src/main.rs', 'packages/other/src/lib.rs'], crates, gateway), { artifacts: ['other'], tests: ['other'] }, 'the other workspace does not widen a change beside it');
  assert.equal(changedCrateDirs(['packages/unknown/src/x.rs'], ['packages/base'], gateway), null, 'an unknown path outside the other workspace still widens');
  assert.deepEqual(changedCrateDirs(['packages/base/contracts/c.json'], ['packages/base/rust', 'packages/other/rust']), { source: ['packages/base/rust'], testOnly: [] }, 'a contract beside a crate belongs to that package');
  assert.deepEqual(changedCrateDirs(['domains/coding/rust/src/lib.rs', 'domains/coding/pack.yaml', 'domains/coding/skills/x/SKILL.md', 'domains/marketing/AGENTS.md'], ['domains/coding/rust', 'packages/base']), { source: ['domains/coding/rust'], testOnly: [] }, 'a domain pack crate and its pack.yaml select the pack; the rest of a domain is not Rust');
  assert.deepEqual(affectedCrates(['src/a.mjs'], crates), { artifacts: [], tests: [] });
});

test('a change only under a crate\'s tests/, benches/ or examples/ runs that crate\'s own tests and rebuilds no artifact', () => {
  const crates = [
    { name: 'base', dir: 'packages/base', deps: [], devDeps: [] },
    { name: 'app', dir: 'apps/app', deps: ['base'], devDeps: [] },
    { name: 'harness', dir: 'packages/harness', deps: [], devDeps: ['base'] },
  ];
  const dirs = ['packages/base', 'apps/app', 'packages/harness'];
  assert.deepEqual(changedCrateDirs(['packages/base/tests/land.rs', 'packages/base/benches/b.rs', 'packages/base/examples/e.rs'], dirs), { source: [], testOnly: ['packages/base'] });
  assert.deepEqual(affectedCrates(['packages/base/tests/land.rs'], crates), { artifacts: [], tests: ['base'] }, 'no dependent crate and no artifact');
  assert.deepEqual(changedCrateDirs(['packages/base/tests/a.rs', 'packages/base/src/lib.rs'], dirs), { source: ['packages/base'], testOnly: [] }, 'a source change beside it keeps the crate a source change');
  assert.deepEqual(affectedCrates(['packages/base/build.rs'], crates).artifacts, ['app', 'base'], 'build.rs is source');
  const map = mapOf({ 'test/host.test.mjs': ['rust:app', 'test/host.test.mjs'], 'test/cargo.test.mjs': ['rust:workspace', 'test/cargo.test.mjs'] });
  const out = selectAffected({ map, changes: [change('packages/base/tests/land.rs')], allTests: Object.keys(map.tests), rustCrates: [] });
  assert.deepEqual(out.selected, [], 'no Node test is selected through a rust: dependency');
});

test('an importer joins a change only through an import edge new since the map\'s commit; an edge that existed then is walked through, not added', () => {
  const now = {
    'src/leaf.mjs': 'export const x = 2;\n',
    'src/old.mjs': "import { x } from './leaf.mjs';\nimport './extra.mjs';\n",
    'src/grew.mjs': "import './old.mjs';\nimport './leaf';\n",
    'src/extra.mjs': '',
    'src/fresh.mjs': "import './leaf.mjs';\n",
    'src/top.mjs': "import './grew.mjs';\n",
  };
  // old.mjs gained an unrelated import; grew.mjs gained its edge to leaf; fresh.mjs did not exist.
  const then = { 'src/leaf.mjs': 'export const x = 1;\n', 'src/old.mjs': "import { x } from './leaf.mjs';\n", 'src/grew.mjs': "import './old.mjs';\n", 'src/extra.mjs': '', 'src/top.mjs': now['src/top.mjs'] };
  const graph = importerGraph('/nowhere', Object.keys(now), (rel) => now[rel]);
  const edgeIsNew = importEdgeNewSince({ root: '/nowhere', sha: 'S', readAt: (rel) => then[rel] ?? null });
  assert.deepEqual(withImporters(['src/leaf.mjs'], graph, edgeIsNew).sort(), ['src/fresh.mjs', 'src/grew.mjs', 'src/leaf.mjs'],
    'old.mjs and top.mjs held their edges then, so the tests that loaded them recorded leaf.mjs');
  assert.equal(importEdgeNewSince({ root: '/nowhere', sha: null })('src/old.mjs', 'src/leaf.mjs'), true, 'a map naming no commit follows every edge');
  const unreadable = importEdgeNewSince({ root: '/nowhere', sha: 'S', readAt: () => { throw new Error('bad revision'); } });
  assert.equal(unreadable('src/old.mjs', 'src/leaf.mjs'), true, 'a commit the port cannot read follows every edge');
});

test('a changed module also reaches the files that import it, directly or through others, by the current import graph', () => {
  const sources = {
    'src/leaf.mjs': 'export const x = 1;\n',
    'src/mid.mjs': "import { x } from './leaf.mjs';\nexport const y = x;\n",
    'src/top.mjs': "import('./mid');\n",
    'src/dir/index.mjs': "export * from '../leaf.mjs';\n",
    'src/consumer.mjs': "import './dir';\nconst fs = require('./absent.cjs');\n",
    'src/unrelated.mjs': 'export const z = 3;\n',
  };
  const files = Object.keys(sources);
  const graph = importerGraph('/nowhere', files, (rel) => sources[rel]);
  assert.deepEqual(withImporters(['src/leaf.mjs'], graph).sort(), ['src/consumer.mjs', 'src/dir/index.mjs', 'src/leaf.mjs', 'src/mid.mjs', 'src/top.mjs']);
  assert.deepEqual(withImporters(['src/unrelated.mjs'], graph), ['src/unrelated.mjs']);
});

test('a missing or foreign dependency map is reported, never read as an empty selection', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-'));
  try {
    assert.match(readDepMap(path.join(dir, 'absent.json')).error, /no readable dependency map/);
    fs.writeFileSync(path.join(dir, 'old.json'), '{"version":0,"tests":{}}');
    assert.match(readDepMap(path.join(dir, 'old.json')).error, /not a version 1/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a heavy test selected through a dependency is deferred, and a changed or never-seen test always runs', () => {
  const selected = ['test/heavy-dep.test.mjs', 'test/heavy-changed.test.mjs', 'test/heavy-new.test.mjs', 'test/light.test.mjs'];
  const reasons = {
    'test/heavy-dep.test.mjs': 'reads src/a.mjs, changed: src/a.mjs',
    'test/heavy-changed.test.mjs': 'the test file itself changed',
    'test/heavy-new.test.mjs': 'not in the dependency map',
    'test/light.test.mjs': 'reads src/a.mjs, changed: src/a.mjs',
  };
  const weights = { 'test/heavy-dep.test.mjs': 90, 'test/heavy-changed.test.mjs': 90, 'test/heavy-new.test.mjs': 90, 'test/light.test.mjs': 3 };
  assert.deepEqual(deferHeavy({ selected, reasons, weights, deferOverSeconds: 20 }), {
    run: ['test/heavy-changed.test.mjs', 'test/heavy-new.test.mjs', 'test/light.test.mjs'],
    deferred: ['test/heavy-dep.test.mjs'],
  });
  assert.deepEqual(deferHeavy({ selected, reasons, weights, deferOverSeconds: 0 }), { run: selected, deferred: [] }, 'a zero threshold defers nothing');
});

test('a release run measures the change against the commit the last release put in place, since in its checkout of the trunk tip main itself shows no change', () => {
  assert.equal(parseArgs(['run'], {}).base, 'main');
  assert.equal(parseArgs(['run'], { FGOS_RELEASE_BASE: 'abc123' }).base, 'abc123');
  assert.equal(parseArgs(['run', '--base', 'topic'], { FGOS_RELEASE_BASE: 'abc123' }).base, 'topic', 'an explicit base wins');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-base-'));
  try {
    const git = (...args) => spawnSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.test', ...args], { cwd: dir, encoding: 'utf8' }).stdout.trim();
    git('init', '-q', '-b', 'main');
    fs.writeFileSync(path.join(dir, 'a.txt'), 'one');
    git('add', '.');
    git('commit', '-q', '-m', 'released');
    const released = git('rev-parse', 'HEAD');
    fs.writeFileSync(path.join(dir, 'b.txt'), 'two');
    git('add', '.');
    git('commit', '-q', '-m', 'landed since');
    assert.deepEqual(collectChangedPaths({ cwd: dir, base: parseArgs(['run'], {}).base }).changes, [], 'main against the tip main is empty, which makes the plan run everything');
    const since = collectChangedPaths({ cwd: dir, base: parseArgs(['run'], { FGOS_RELEASE_BASE: released }).base });
    assert.deepEqual(since.changes.map((c) => c.path), ['b.txt']);
    assert.match(collectChangedPaths({ cwd: dir, base: parseArgs(['run'], { FGOS_RELEASE_BASE: '0'.repeat(40) }).base }).error, /unresolvable base/, 'an unknown base falls back to the whole suite');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the plan runs everything, and says why, when the base does not resolve, the map is missing, or nothing differs from the base', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-plan-'));
  try {
    const mapPath = path.join(dir, 'map.json');
    const some = [{ path: 'docs/x.md', status: 'M', source: 'committed' }];
    assert.match(plan({ base: 'main', mapPath, collect: () => ({ error: 'invalid or unresolvable base "main"' }) }).why, /unresolvable base/);
    assert.match(plan({ base: 'main', mapPath, collect: () => ({ mergeBase: 'a', changes: some }) }).why, /no readable dependency map/);
    const every = plan({ base: 'main', mapPath, collect: () => ({ error: 'x' }) }).allTests;
    fs.writeFileSync(mapPath, JSON.stringify(buildDepMap(every.map((owner, i) => ({ owner, deps: i === 0 ? ['docs/x.md'] : [] })))));
    const trunkTip = plan({ base: 'main', mapPath, collect: () => ({ mergeBase: 'a', changes: [] }) });
    assert.equal(trunkTip.full, true);
    assert.match(trunkTip.why, /no change against main: the trunk tip itself/);
    const docsOnly = plan({ base: 'main', mapPath, collect: () => ({ mergeBase: 'a', changes: some }) });
    assert.equal(docsOnly.full, false);
    assert.deepEqual(docsOnly.selected, [every[0]], 'a docs-only change selects only the test that reads that file');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the recorder writes the repository files a test process loads, reads, lists and starts, and nothing outside the root', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-'));
  try {
    fs.mkdirSync(path.join(dir, 'lib'));
    fs.mkdirSync(path.join(dir, 'data'));
    fs.mkdirSync(path.join(dir, '.fgos/runtime/git-addon/h1/h2'), { recursive: true });
    fs.mkdirSync(path.join(dir, 'apps/fgos'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'lib', 'helper.mjs'), 'export const h = 1;\n');
    fs.writeFileSync(path.join(dir, 'data', 'note.txt'), 'n');
    fs.writeFileSync(path.join(dir, 'data', 'listed.txt'), 'l');
    fs.writeFileSync(path.join(dir, 'tool.mjs'), 'process.exit(0);\n');
    const stagedHost = path.join(dir, '.fgos/runtime/git-addon/h1/h2/fgos');
    const stagedAddon = path.join(dir, '.fgos/runtime/git-addon/h1/h2/fgos.node');
    fs.writeFileSync(stagedHost, '#!/bin/sh\nexit 0\n', { mode: 0o755 });
    fs.writeFileSync(stagedAddon, '');
    fs.writeFileSync(path.join(dir, 'x.test.mjs'), [
      "import fs from 'node:fs';",
      "import { spawnSync } from 'node:child_process';",
      "import './lib/helper.mjs';",
      "fs.readFileSync(new URL('./data/note.txt', import.meta.url));",
      "fs.readdirSync(new URL('./data/', import.meta.url).pathname.replace(/\\/$/, ''));",
      "fs.existsSync(new URL('./absent.json', import.meta.url));",
      "fs.readFileSync('/etc/hostname');",
      "spawnSync(process.execPath, [new URL('./tool.mjs', import.meta.url).pathname]);",
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'probe.test.mjs'), [
      "import fs from 'node:fs';",
      "import { spawnSync } from 'node:child_process';",
      `const host = ${JSON.stringify(stagedHost)};`,
      `const addon = ${JSON.stringify(stagedAddon)};`,
      `const dirArg = ${JSON.stringify(path.join(dir, 'apps/fgos'))};`,
      'fs.statSync(host);',
      'fs.accessSync(host);',
      'fs.realpathSync(host);',
      'fs.readFileSync(host);',
      'fs.statSync(addon);',
      'spawnSync(process.execPath, ["-e", "0", dirArg]);',
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'start.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync(${JSON.stringify(stagedHost)}, []);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'arg.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync(process.execPath, ["-e", "0", ${JSON.stringify(stagedHost)}]);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'shell.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync('bash', ['-c', ${JSON.stringify(stagedHost)}]);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'text.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync(process.execPath, ['-e', ${JSON.stringify(`JSON.stringify({ entries: { fgos: ${JSON.stringify(stagedHost)} } })`)}]);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'exec.test.mjs'), [
      "import assert from 'node:assert/strict';",
      "import { exec } from 'node:child_process';",
      "import { promisify } from 'node:util';",
      "const out = await promisify(exec)('printf ok');",
      "assert.deepEqual(out, { stdout: 'ok', stderr: '' });",
      '',
    ].join('\n'));
    const log = path.join(dir, 'deps.jsonl');
    const recordFile = (file) => spawnSync(process.execPath, [`--import=${pathToFileURL(RECORDER).href}`, path.join(dir, file)], {
      // Without the outer run's own recorder state: this process is a fresh test file, not a child of the one running here.
      cwd: dir, encoding: 'utf8', env: { ...process.env, NODE_OPTIONS: '', FGOS_TEST_DEP_OWNER: '', FGOS_TEST_DEP_LOG: log, FGOS_TEST_DEP_ROOT: dir },
    });
    for (const file of ['x.test.mjs', 'probe.test.mjs', 'start.test.mjs', 'arg.test.mjs', 'shell.test.mjs', 'text.test.mjs', 'exec.test.mjs']) {
      const run = recordFile(file);
      assert.equal(run.status, 0, `${file}: ${run.stderr}`);
    }
    const mapped = readFromMap(buildDepMap(readRecords(log)));
    const deps = mapped['x.test.mjs'];
    assert.ok(deps, 'the record is owned by the test file');
    for (const expected of ['lib/helper.mjs', 'data/note.txt', 'data/', 'absent.json', 'tool.mjs', 'x.test.mjs']) {
      assert.ok(deps.includes(expected), `${expected} recorded in ${JSON.stringify(deps)}`);
    }
    assert.ok(deps.every((d) => !d.startsWith('/') && !d.startsWith('..')), 'a path outside the root is never recorded');
    const child = readRecords(log).filter((r) => r.owner === 'x.test.mjs');
    assert.ok(child.length >= 2, 'the child process the test started records under the same test file');
    assert.ok(!mapped['probe.test.mjs'].includes('rust:fgos'), 'a probed staged host is no dependency');
    assert.ok(mapped['probe.test.mjs'].includes('rust:fgos-node-addon'), 'the staged addon stays a dependency');
    assert.ok(mapped['start.test.mjs'].includes('rust:fgos'), 'a started staged host is a dependency');
    assert.ok(mapped['arg.test.mjs'].includes('rust:fgos'), 'a staged host passed as an argument to a started process is a dependency');
    assert.ok(mapped['shell.test.mjs'].includes('rust:fgos'), 'a staged host started inside bash -c is a dependency');
    assert.ok(!mapped['text.test.mjs'].includes('rust:fgos'), 'a node -e source containing the host path as text is no dependency');
    assert.ok(!mapped['exec.test.mjs'].includes('rust:fgos'), 'promisify(exec) resolves to { stdout, stderr } without false host deps');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

const spelled = (tests, extra = {}) => ({ version: 1, sha: 'S', generatedAt: 'T0', tests, ...extra });
const allOf = (tests) => Object.keys(tests);

test('a test process whose env names the run\'s staged manifest for this checkout reuses it without fingerprinting the workspace, so its record never lists every crate', () => {
  // No Cargo.toml here: fingerprinting the sources would throw, so a returned stage proves no walk ran.
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-inherited-'));
  try {
    fs.mkdirSync(path.join(dir, 'staged'));
    fs.writeFileSync(path.join(dir, 'staged', 'fgos'), '');
    const manifest = path.join(dir, 'staged', 'manifest.json');
    fs.writeFileSync(manifest, JSON.stringify({ schemaVersion: 2, entries: { fgos: 'staged/fgos' }, components: { payload: { root: '.' } } }));
    fs.writeFileSync(path.join(dir, 'staged', 'native-addon.json'), JSON.stringify({ path: 'staged/fgos.node' }));
    const env = { FGOS_ACTIVE_MANIFEST_PATH: manifest, FGOS_ACTIVE_RELEASE_PATH: dir };
    assert.deepEqual(reuseGitAddon(env, dir), { manifest, hostBin: path.join(dir, 'staged', 'fgos'), addon: path.join(dir, 'staged', 'fgos.node') });
    assert.throws(() => reuseGitAddon({}, dir), /ENOENT/, 'without the inherited manifest the sources are fingerprinted');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the audit counts a failing file the old map would not have selected as a miss, and a file whose new dependencies reach a changed path as drift', () => {
  const oldMap = spelled({ 'test/a.test.mjs': ['src/a.mjs', 'test/a.test.mjs'], 'test/b.test.mjs': ['src/b.mjs', 'test/b.test.mjs'], 'test/c.test.mjs': ['src/c.mjs', 'test/c.test.mjs'] });
  const newMap = spelled({ 'test/a.test.mjs': ['src/a.mjs', 'test/a.test.mjs'], 'test/b.test.mjs': ['src/b.mjs', 'test/b.test.mjs'], 'test/c.test.mjs': ['src/c.mjs', 'src/a.mjs', 'test/c.test.mjs'] });
  const out = auditSelection({ oldMap, newMap, changes: [change('src/a.mjs')], allTests: allOf(oldMap.tests), rustCrates: [], failed: ['test/a.test.mjs', 'test/b.test.mjs'] });
  assert.deepEqual(out.selected, ['test/a.test.mjs']);
  assert.deepEqual(out.misses, ['test/b.test.mjs'], 'b failed and the old map would not have run it');
  assert.deepEqual(out.drift.map((d) => d.test), ['test/c.test.mjs']);
  assert.match(out.drift[0].via, /src\/a\.mjs/);
});

test('the audit judges the old map by the paths changed since its commit, importers and Rust crates included, and skips with a reason when it cannot', () => {
  const allTests = ['test/a.test.mjs'];
  const oldMap = spelled({ 'test/a.test.mjs': ['src/a.mjs', 'test/a.test.mjs'] }, { recorded: { 'test/a.test.mjs': 'T0' } });
  const empty = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-audit-'));
  after(() => fs.rmSync(empty, { recursive: true, force: true }));
  const base = { oldMap, newMap: oldMap, to: 'T', failed: ['test/a.test.mjs'], allTests, cwd: empty, crateGraph: () => [] };
  assert.equal(audit({ ...base, oldMap: null, readChanges: () => assert.fail('not read') }).skipped, 'no previous map');
  assert.match(audit({ ...base, readChanges: () => ({ error: 'cannot read the changes' }) }).skipped, /cannot read/);
  const hit = audit({ ...base, readChanges: ({ from, to }) => ({ changes: from === 'S' && to === 'T' ? [change('src/a.mjs')] : [] }) });
  assert.deepEqual([hit.changedPaths, hit.selected, hit.misses, hit.drift], [1, 1, [], []]);
  const none = audit({ ...base, readChanges: () => ({ changes: [change('docs/x.md')] }) });
  assert.deepEqual(none.misses, ['test/a.test.mjs'], 'a failure no change explains is a miss');
});

test('a merged map replaces the entries of passing files only, keeps its full-run commit, and stamps what it replaced', () => {
  const base = readFromMapSpelled(buildDepMap([
    { owner: 'test/a.test.mjs', deps: ['src/a.mjs'] }, { owner: 'test/b.test.mjs', deps: ['src/b.mjs'] }, { owner: 'test/c.test.mjs', deps: ['src/c.mjs'] },
  ], { sha: 'S', generatedAt: 'T0' }));
  const merged = mergeDepMap(base, [
    { owner: 'test/a.test.mjs', deps: ['src/a2.mjs'] }, { owner: 'test/b.test.mjs', deps: ['src/b2.mjs'] }, { owner: 'test/new.test.mjs', deps: ['src/n.mjs'] },
  ], { passed: ['test/a.test.mjs', 'test/new.test.mjs'], recordedAt: 'T1' });
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-merge-'));
  try {
    const mapPath = path.join(dir, 'map.json');
    writeDepMapAtomic(mapPath, merged);
    assert.deepEqual(fs.readdirSync(dir), ['map.json'], 'no temporary file is left');
    const { map } = readDepMap(mapPath);
    assert.deepEqual(map.tests['test/a.test.mjs'], ['src/a2.mjs', 'test/a.test.mjs']);
    assert.deepEqual(map.tests['test/b.test.mjs'], ['src/b.mjs', 'test/b.test.mjs'], 'a failing file keeps its old entry');
    assert.deepEqual(map.tests['test/c.test.mjs'], ['src/c.mjs', 'test/c.test.mjs']);
    assert.ok(map.tests['test/new.test.mjs']);
    assert.equal(map.sha, 'S');
    assert.deepEqual([map.recorded['test/a.test.mjs'], map.recorded['test/b.test.mjs'], map.recorded['test/new.test.mjs']], ['T1', 'T0', 'T1']);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
const readFromMapSpelled = (stored) => { const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-spell-')); try { writeDepMapAtomic(path.join(dir, 'm.json'), stored); return readDepMap(path.join(dir, 'm.json')).map; } finally { fs.rmSync(dir, { recursive: true, force: true }); } };

test('a map written before entries carried their own time reads with every entry at its full run', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-old-'));
  try {
    fs.writeFileSync(path.join(dir, 'old.json'), JSON.stringify({ version: 1, sha: 'S', generatedAt: 'T0', paths: ['a'], tests: { 't': [0] } }));
    assert.deepEqual(readDepMap(path.join(dir, 'old.json')).map.recorded, { t: 'T0' });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a second map writer waits for the lock, and a lock left by a process that is gone is taken over', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-lock-'));
  try {
    const mapPath = path.join(dir, 'map.json');
    const lock = `${mapPath}.lock`;
    fs.writeFileSync(lock, '2147483646');
    assert.equal(withDepMapLock(mapPath, () => 'ran'), 'ran', 'a dead owner does not block');
    assert.equal(fs.existsSync(lock), false, 'the lock is released');
    fs.writeFileSync(lock, String(process.pid));
    assert.throws(() => withDepMapLock(mapPath, () => 'ran', { waitMs: 100 }), /is held by process/, 'a live owner is waited for, then refused by name');
    assert.equal(fs.existsSync(lock), true, 'a lock held by another is never removed');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a full run names the test files that failed through the reporter, and a passing file is not named', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-failed-files-'));
  try {
    fs.writeFileSync(path.join(dir, 'bad.test.mjs'), "import test from 'node:test';\ntest('fails', () => { throw new Error('x'); });\n");
    fs.writeFileSync(path.join(dir, 'good.test.mjs'), "import test from 'node:test';\ntest('passes', () => {});\n");
    const log = path.join(dir, 'failed.txt');
    const reporter = pathToFileURL(path.resolve('scripts/run-tests.mjs')).href;
    const run = spawnSync(process.execPath, ['--test', `--test-reporter=${reporter}`, path.join(dir, 'bad.test.mjs'), path.join(dir, 'good.test.mjs')], {
      cwd: dir, encoding: 'utf8', env: { PATH: process.env.PATH, FGOS_TEST_FAILED_FILES_TO: log },
    });
    assert.notEqual(run.status, 0);
    const named = [...new Set(fs.readFileSync(log, 'utf8').split('\n').filter(Boolean))];
    assert.deepEqual(named, [path.join(dir, 'bad.test.mjs')]);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('run metrics are summarised into runs, full share and reasons, wall times, selected share and deferred files; a metrics write that fails only warns', () => {
  const full = (why) => ({ mode: 'full', why, counts: { all: 100, selected: 100, run: 100, deferred: 0, unmapped: 0 }, nodeSeconds: 100, cargoSeconds: 20 });
  const sel = (selected, deferred, nodeSeconds) => ({ mode: 'selected', counts: { all: 100, selected, run: selected - deferred, deferred, unmapped: 0 }, nodeSeconds, cargoSeconds: null });
  const out = summarizeRuns([full('no readable dependency map at /x/y.json: ENOENT'), full('no readable dependency map at /z.json: ENOENT'), sel(10, 2, 10), sel(30, 0, 30)]);
  assert.equal(out.runs, 4);
  assert.equal(out.fullShare, 0.5);
  assert.deepEqual(out.fullReasons, [{ why: 'no readable dependency map at <path>', count: 2 }]);
  assert.equal(out.deferredTotal, 2);
  assert.equal(out.wallMedian, 30);
  assert.equal(out.wallP90, 120);
  assert.equal(out.selectedShareMedian, 0.1);
  assert.equal(summarizeRuns([]).fullShare, null);

  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-deps-metrics-'));
  try {
    const file = path.join(dir, 'runs.jsonl');
    appendJsonLine(file, { a: 1 });
    fs.appendFileSync(file, 'torn{\n');
    appendJsonLine(file, { a: 2 });
    assert.deepEqual(readJsonLines(file), [{ a: 1 }, { a: 2 }]);
    const warnings = [];
    appendJsonLine(path.join(file, 'cannot', 'be-a-dir'), { a: 3 }, (m) => warnings.push(m));
    assert.equal(warnings.length, 1);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a red run reruns its named failing files once, alone, and a pass on that run is green but recorded as flaky', () => {
  const calls = [];
  const spawnWith = (status) => (cmd, args) => { calls.push(args.slice(1)); return { status }; };
  const flaky = rerunFailed({ failed: ['test/a.test.mjs'], rest: ['--test-concurrency=6'], spawn: spawnWith(0) });
  assert.deepEqual(calls.pop(), ['test/a.test.mjs', '--test-concurrency=6'], 'only the failing file runs, with the same runner arguments');
  assert.equal(flaky.status, 0);
  assert.deepEqual(flaky.flaky, ['test/a.test.mjs'], 'a file green only on the second run is named flaky');
  const broken = rerunFailed({ failed: ['test/a.test.mjs'], rest: [], spawn: spawnWith(1) });
  assert.equal(broken.status, 1, 'red twice stays red');
  assert.equal(broken.flaky, undefined);
  assert.equal(rerunFailed({ failed: [], rest: [], spawn: spawnWith(0) }), null, 'a red run that names no file is not rerun');
  const many = Array.from({ length: RERUN_LIMIT + 1 }, (_, i) => `test/f${i}.test.mjs`);
  assert.equal(rerunFailed({ failed: many, rest: [], spawn: spawnWith(0) }), null, 'more failing files than the limit is a broken change, not rerun');
  assert.equal(calls.length, 1, 'neither refused case spawned anything');
});
