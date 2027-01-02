import '../helpers/process-tmp-root.mjs';
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { spawn, spawnSync, execFileSync } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';
import { cargoToolchainEnv } from '../../scripts/lib/git-addon-stage.mjs';
import { windowsGap } from '../cli/helpers/windows-gaps.mjs';
import { parseEtime, parsePs, treeOf, findOverdue, reapRunDirs, scopeMemoryFile } from '../../scripts/lib/test-file-watchdog.mjs';
import { UNNAMED_FAILURE_LINE, ensureReleaseArtifacts, withRunRoot, discoverTestFiles, buildTestArgv, TEST_DEP_RECORDER_PATH, GIT_CONFIG_GUARD_PATH, GIT_SPAWN_SPY_PATH, FGOS_WRITE_WITNESS_PATH, snapshotGitIdentity, diffGitIdentity, buildTestEnv, runTests as runTestsRaw, runChosenTests as runChosenTestsRaw, takeTestSeats, runSelectedTests as runSelectedTestsRaw, refusedByName, KEEP_TMP_ENV, REPO_ROOT, DEFAULT_TEST_ROOT, diffFgosWrites, SENSITIVE_FGOS_FILES, leftoverTempPrefixes, describeLeftoverTemps, strayFgosAbove, RUN_OWNER_MARKER, sweepDeadRunTemps, runOwnerRecord, RUNNER_OWN_FILES, declaredTestCases, vanishedCases, cappedRunCommand, configuredMemoryPercent, sizeConcurrency, readRunMemory, recordRunMemory, readMeminfo, exitStatus, GUARD_FAILURE_EXIT } from '../../scripts/run-tests.mjs';
import { observe, selfRecord } from '../../scripts/lib/native-door.mjs';
import { asWitnessedSpawn } from '../../scripts/lib/fgos-write-witness.mjs';
import { HEAVY_NODE_FILES, QUEUE_HELD_ENV } from '../../scripts/lib/full-suite-queue.mjs';
import { writeRawProjectConfig } from '../helpers/config-fixture.mjs';

// A fake `spawn` stands for a test process that loaded the `.fgos` write witness (its argv preloads it):
// it leaves the load record the real preload writes, so the run is not failed for a missing witness.
// The leak-check section drives the real preload and a spawn that never loads it through the raw runners.
const withWitnessedSpawn = (options = {}) => (options.spawn ? { ...options, spawn: asWitnessedSpawn(options.spawn) } : options);
const runTests = (options) => runTestsRaw(withWitnessedSpawn(options));
const runChosenTests = (files, options) => runChosenTestsRaw(files, withWitnessedSpawn(options));
const runSelectedTests = (files, options) => runSelectedTestsRaw(files, withWitnessedSpawn(options));

function tmpFixtureRoot() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'run-tests-fixture-'));
}

function write(root, relPath, content = '// fixture\n') {
  const full = path.join(root, relPath);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  fs.writeFileSync(full, content);
  return full;
}

// --- R1/R2: recursive discovery, sorted, de-duplicated ---------------------

test('discovers every *.test.mjs nested under the root, sorted and de-duplicated', () => {
  const root = tmpFixtureRoot();
  const b = write(root, 'b.test.mjs');
  const nested = write(root, 'nested/deep/c.test.mjs');
  const a = write(root, 'a.test.mjs');
  // Decoys R1/adversarial: contains ".test.mjs" but is not that exact
  // suffix, or is a wrong extension entirely -- neither should be picked up.
  write(root, 'a.test.mjs.bak');
  write(root, 'not-a-test.mjs');
  write(root, 'test.mjs.test.mjsx');

  const files = discoverTestFiles(root);
  assert.deepEqual(files, [a, b, nested].sort());
  // Idempotent / de-duplicated: calling twice never doubles anything.
  assert.deepEqual(discoverTestFiles(root), files);
});

test('a path containing spaces and a decoy directory named like a test file are both handled correctly', () => {
  const root = tmpFixtureRoot();
  const spaced = write(root, 'has space/weird name.test.mjs');
  // A directory literally named "looks-like.test.mjs" must never be treated
  // as a file match (adversarial: name-based checks alone could conflate
  // the two without an isDirectory/isFile split).
  fs.mkdirSync(path.join(root, 'looks-like.test.mjs'));

  const files = discoverTestFiles(root);
  assert.deepEqual(files, [spaced]);
});

test('does not follow a symlinked directory (no traversal cycle, no escaping the root)', () => {
  const root = tmpFixtureRoot();
  const real = write(root, 'real/x.test.mjs');
  const outside = tmpFixtureRoot();
  write(outside, 'outside.test.mjs');
  fs.symlinkSync(outside, path.join(root, 'linked-dir'), 'dir');
  // A self-referential symlink would recurse forever if directories were
  // followed -- proves the guard actually short-circuits, not just happens
  // to avoid this particular fixture's shape.
  fs.symlinkSync(root, path.join(root, 'self'), 'dir');

  const files = discoverTestFiles(root);
  assert.deepEqual(files, [real]);
});

test('a symlinked FILE ending in .test.mjs is still discovered', () => {
  const root = tmpFixtureRoot();
  const real = write(root, 'real.test.mjs');
  const linkPath = path.join(root, 'linked.test.mjs');
  fs.symlinkSync(real, linkPath, 'file');

  const files = discoverTestFiles(root);
  assert.deepEqual(files, [real, linkPath].sort());
});

// --- R7: discovered count matches a fixture tree AND the real repo ---------

test('discovered count matches an independently-built manual inventory of the same fixture tree', () => {
  const root = tmpFixtureRoot();
  const expected = [];
  for (const rel of ['one.test.mjs', 'group/two.test.mjs', 'group/sub/three.test.mjs', 'group/sub/four.test.mjs']) {
    expected.push(write(root, rel));
  }
  expected.sort();

  assert.deepEqual(discoverTestFiles(root), expected);
  assert.equal(discoverTestFiles(root).length, expected.length);
});

test('discovered count against the real repository inventory matches an independent fs walk', () => {
  // Independently re-implemented (never imports discoverTestFiles' own
  // walk) so this proves the two agree instead of trivially matching
  // itself.
  function manualWalk(dir) {
    const out = [];
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        if (entry.isSymbolicLink()) continue;
        out.push(...manualWalk(full));
      } else if (entry.name.endsWith('.test.mjs')) {
        out.push(full);
      }
    }
    return out;
  }

  const expected = manualWalk(DEFAULT_TEST_ROOT).sort();
  const actual = discoverTestFiles(DEFAULT_TEST_ROOT);
  assert.deepEqual(actual, expected);
  assert.ok(actual.length > 0, 'expected at least one real test file under test/');
});

test('DEFAULT_TEST_ROOT resolves to <repo>/test', () => {
  assert.equal(DEFAULT_TEST_ROOT, path.join(REPO_ROOT, 'test'));
  assert.ok(fs.existsSync(DEFAULT_TEST_ROOT));
});

const REPORTER_ARG = `--test-reporter=${new URL('../../scripts/run-tests.mjs', import.meta.url).href}`;
const GUARD_ARG =`--import=${pathToFileURL(GIT_CONFIG_GUARD_PATH).href}`;
const SPY_ARG = `--import=${pathToFileURL(GIT_SPAWN_SPY_PATH).href}`;
const WITNESS_ARG = `--import=${pathToFileURL(FGOS_WRITE_WITNESS_PATH).href}`;

// --- buildTestArgv: ordering ------------------------------------------------

test('buildTestArgv places forwarded flags before the full file list, both after --test', () => {
  const argv = buildTestArgv(['test/a.test.mjs', 'test/b.test.mjs'], ['--test-reporter=tap', '--test-concurrency=1']);
  assert.deepEqual(argv, ['--test', GUARD_ARG, SPY_ARG, WITNESS_ARG, '--test-reporter=tap', '--test-concurrency=1', 'test/a.test.mjs', 'test/b.test.mjs']);
});

test('buildTestArgv with no forwarded args is just --test plus the files', () => {
  assert.deepEqual(buildTestArgv(['x.test.mjs']), ['--test', REPORTER_ARG, GUARD_ARG, SPY_ARG, WITNESS_ARG, 'x.test.mjs']);
});

test('buildTestArgv loads the dependency recorder before the git spawn spy only when a run records dependencies', () => {
  const recorder = `--import=${pathToFileURL(TEST_DEP_RECORDER_PATH).href}`;
  assert.deepEqual(buildTestArgv(['x.test.mjs'], [], { recordDeps: true }), ['--test', REPORTER_ARG, recorder, GUARD_ARG, SPY_ARG, WITNESS_ARG, 'x.test.mjs']);
  assert.equal(buildTestArgv(['x.test.mjs']).includes(recorder), false);
});

// --- runTests: env merge, argv shape, zero-file refusal ---------------------

test('runTests refuses with a non-zero status and an actionable message when zero files are discovered (R4)', () => {
  const emptyRoot = tmpFixtureRoot();
  let spawnCalled = false;
  const result = runTests({
    root: emptyRoot,
    spawn: () => {
      spawnCalled = true;
      return { status: 0 };
    },
  });
  assert.equal(spawnCalled, false, 'must never spawn node --test over an empty selection');
  assert.equal(result.status, 1);
  assert.match(result.message, /discovered 0 test files/);
  assert.match(result.message, new RegExp(emptyRoot.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
});

test('runTests spawns node --test with the discovered files as argv elements and the suite env built from the caller env', () => {
  const root = tmpFixtureRoot();
  const f = write(root, 'x.test.mjs');
  let captured = null;
  const fakeEnv = { PATH: process.env.PATH, UNRELATED: 'dropped' };

  const result = runTests({
    root,
    cwd: root,
    execPath: '/fake/node',
    env: fakeEnv,
    spawn: (execPath, argv, opts) => {
      captured = { execPath, argv, opts };
      return { status: 0 };
    },
  });

  assert.equal(result.status, 0);
  assert.equal(captured.execPath, '/fake/node');
  assert.deepEqual(captured.argv, ['--test', REPORTER_ARG, GUARD_ARG, SPY_ARG, WITNESS_ARG, path.relative(root, f)]);
  assert.equal(captured.opts.env.PATH, fakeEnv.PATH);
  assert.equal('UNRELATED' in captured.opts.env, false);
});

test('the test run starts inside a memory-capped systemd scope when one can be made, at the configured release.gate.memoryPercent, and plain otherwise', () => {
  assert.equal(configuredMemoryPercent(() => 35), 35);
  assert.equal(configuredMemoryPercent(() => { throw new Error('unreadable'); }), null);
  assert.equal(configuredMemoryPercent(() => undefined), null);
  const argv = ['--test', 'a.test.mjs'];
  assert.deepEqual(cappedRunCommand('/fake/node', argv), ['/fake/node', argv]);
  assert.deepEqual(cappedRunCommand('/fake/node', argv, { systemdRun: '/usr/bin/systemd-run' }), ['/fake/node', argv]);
  const [command, args] = cappedRunCommand('/fake/node', argv, { systemdRun: '/usr/bin/systemd-run', percent: 35, unit: 'fgos-test-1' });
  assert.equal(command, '/usr/bin/systemd-run');
  assert.ok(args.includes('--scope') && args.includes('--user') && args.includes('--unit=fgos-test-1'));
  assert.equal(args[args.indexOf('MemoryMax=35%') - 1], '-p');
  assert.deepEqual(args.slice(args.indexOf('--') + 1), ['/fake/node', ...argv]);

  const root = tmpFixtureRoot();
  write(root, 'x.test.mjs');
  let captured = null;
  runTests({ root, cwd: root, execPath: '/fake/node', env: { PATH: process.env.PATH }, systemdRun: '/usr/bin/systemd-run', memoryPercent: 35, spawn: (execPath, spawnArgs) => { captured = { execPath, spawnArgs }; return { status: 0 }; } });
  assert.equal(captured.execPath, '/usr/bin/systemd-run');
  assert.ok(captured.spawnArgs.includes('MemoryMax=35%'));
  assert.equal(captured.spawnArgs[captured.spawnArgs.indexOf('--') + 1], '/fake/node');
});

test('with no --test-concurrency the run sizes its concurrency from the recorded memory peak per slot, the cap and the available memory; an explicit value wins and no record keeps Node\'s default', () => {
  const GiB = 1024 ** 3;
  const memory = { totalBytes: 30 * GiB, availableBytes: 28 * GiB };
  const record = { peakBytes: 9 * GiB, concurrency: 6 };
  const sized = sizeConcurrency({ record, percent: 60, memory, cores: 24 });
  assert.equal(sized.concurrency, 12, '18 GiB cap over a 1.5 GiB slot');
  assert.match(sized.line, /test concurrency 12 from memory: per-slot peak 1536 MiB .*cap 60% of 30720 MiB, available 28672 MiB/);
  assert.equal(sizeConcurrency({ record, percent: 60, memory: { ...memory, availableBytes: 6 * GiB }, cores: 24 }).concurrency, 4, 'less available than the cap: the available memory is the budget');
  assert.equal(sizeConcurrency({ record, percent: null, memory, cores: 8 }).concurrency, 7, 'never more than one fewer than the cores');
  assert.equal(sizeConcurrency({ record: { peakBytes: 40 * GiB, concurrency: 1 }, percent: 60, memory, cores: 24 }).concurrency, 1, 'at least one');
  assert.equal(sizeConcurrency({ record: null, percent: 60, memory, cores: 24 }).concurrency, null);
  assert.equal(sizeConcurrency({ record, percent: 60, memory: null, cores: 24 }).concurrency, null);
  assert.deepEqual(readMeminfo(() => 'MemTotal:       1024 kB\nMemFree: 1 kB\nMemAvailable:    512 kB\n'), { totalBytes: 1024 * 1024, availableBytes: 512 * 1024 });

  const root = tmpFixtureRoot();
  write(root, 'a.test.mjs');
  const recordPath = path.join(root, 'memory.json');
  assert.equal(recordRunMemory(recordPath, { peakBytes: GiB, concurrency: 4, files: 4 }), false, 'a run that never filled every slot is no measure');
  assert.equal(readRunMemory(recordPath), null);
  assert.equal(recordRunMemory(recordPath, { ...record, files: 40 }), true);
  const argvOf = (forwardedArgs, recordFile = recordPath) => {
    let argv = null;
    const logs = [];
    runSelectedTests([path.join(root, 'a.test.mjs')], { cwd: root, env: { PATH: process.env.PATH }, forwardedArgs, memoryRecordPath: recordFile, memoryPercent: 60, readMemory: () => memory, cores: 24, log: (m) => logs.push(m), spawn: (_, args) => { argv = args; return { status: 0 }; } });
    return { concurrency: argv.filter((a) => a.startsWith('--test-concurrency')), logs };
  };
  const derived = argvOf([]);
  assert.deepEqual(derived.concurrency, ['--test-concurrency=12']);
  assert.ok(derived.logs.some((line) => /test concurrency 12 from memory/.test(line)), 'the chosen value and its inputs are printed');
  assert.deepEqual(argvOf(['--test-concurrency=3']).concurrency, ['--test-concurrency=3'], 'an explicit value wins');
  assert.deepEqual(argvOf([], path.join(root, 'absent.json')).concurrency, [], 'no record: Node\'s default');

  const procs = [{ pid: 10, ppid: 1, args: 'runner' }, { pid: 11, ppid: 10, args: 'node --test' }, { pid: 12, ppid: 10, args: 'watchdog' }];
  const cgroups = { 10: '0::/user.slice/session-3.scope\n', 11: '0::/user.slice/user@1000.service/app.slice/fgos-test-7-0.scope\n', 12: '0::/user.slice/session-3.scope\n' };
  assert.equal(scopeMemoryFile(procs, 10, 'fgos-test-7-0', (pid) => cgroups[pid]), '/sys/fs/cgroup/user.slice/user@1000.service/app.slice/fgos-test-7-0.scope/memory.peak', 'the watchdog samples the run\'s own scope');
  assert.equal(scopeMemoryFile(procs, 10, 'fgos-test-9-0', (pid) => cgroups[pid]), null);
});

test('a shard runs only the files its partition gives, split by the weights given, and an unusable --shard refuses before anything is staged or spawned', () => {
  const root = tmpFixtureRoot();
  const names = ['a', 'b', 'c', 'd'].map((n) => `${n}.test.mjs`);
  for (const name of names) write(root, name);
  const weights = { 'a.test.mjs': 9, 'b.test.mjs': 1, 'c.test.mjs': 1, 'd.test.mjs': 1 };
  const argvOf = (index) => {
    let argv = null;
    const result = runTests({ root, cwd: root, shard: { index, total: 2 }, weights, forwardedArgs: ['--test-name-pattern=x'], env: { PATH: process.env.PATH }, spawn: (_, args) => { argv = args; return { status: 0 }; } });
    assert.equal(result.shard.index, index);
    assert.equal(result.allFiles.length, 4);
    return argv.slice(argv.indexOf('--test-name-pattern=x') + 1);
  };
  assert.deepEqual(argvOf(1), ['a.test.mjs']);
  assert.deepEqual(argvOf(2), ['b.test.mjs', 'c.test.mjs', 'd.test.mjs']);

  const cli = (...args) => spawnSync(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), ...args], { encoding: 'utf8' });
  for (const bad of ['--shard=0/3', '--shard=x']) {
    const refused = cli(bad);
    assert.equal(refused.status, 1);
    assert.match(refused.stderr, new RegExp(`invalid shard "${bad.slice(8)}"`));
  }
  for (const spaced of [['--shard', '2/5'], ['--shard']]) {
    const refused = cli(...spaced);
    assert.equal(refused.status, 1, `${spaced.join(' ')} is refused, not passed to node --test`);
    assert.match(refused.stderr, /invalid shard ".*": expected --shard=k\/n/);
  }
  const combined = cli('--shard=1/2', 'test/scripts/run-tests.test.mjs');
  assert.equal(combined.status, 1);
  assert.match(combined.stderr, /cannot be combined with chosen test files/);
});

test('a positional path that is not a test file is refused by name before any child starts', () => {
  const refused = spawnSync(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), 'test/scripts/run-tests.test.mjs', 'apps/fgos/tests/cli_tests.rs'], { encoding: 'utf8' });
  assert.equal(refused.status, 1);
  assert.equal(refused.stderr.trim(), 'run-tests: apps/fgos/tests/cli_tests.rs is not a *.test.mjs file the runner can run (cargo tests run under cargo test, not through --test)');
  assert.equal(refused.stdout, '', 'nothing was built or run');
  const valued = spawnSync(process.execPath, [path.join(REPO_ROOT, 'scripts', 'run-tests.mjs'), '--test-name-pattern', 'x', 'test/scripts/gone-nowhere.test.mjs'], { encoding: 'utf8' });
  assert.match(valued.stderr, /no such test file/, 'a flag value and a missing test file keep their own behaviour');
});

// The suite's own staged door, so a run given it never restages (and rebuilds) the checkout's addon mid-suite.
const STAGED_ENV = { PATH: process.env.PATH, FGOS_HOST_BIN: process.env.FGOS_HOST_BIN, FGOS_ACTIVE_MANIFEST_PATH: process.env.FGOS_ACTIVE_MANIFEST_PATH };

test('chosen test files run alone in the staged environment, and a path that is not a file fails by name before anything spawns', () => {
  const root = tmpFixtureRoot();
  const f = write(root, 'x.test.mjs');
  let captured = null;
  const ran = runChosenTests(['x.test.mjs'], {
    cwd: root, forwardedArgs: ['--test-reporter=tap'],
    env: STAGED_ENV,
    spawn: (execPath, argv, opts) => { captured = { argv, env: opts.env }; return { status: 0 }; },
  });
  assert.equal(ran.status, 0);
  assert.deepEqual(captured.argv, ['--test', GUARD_ARG, SPY_ARG, WITNESS_ARG, '--test-reporter=tap', path.relative(root, f)]);
  assert.ok(captured.env.FGOS_ACTIVE_MANIFEST_PATH && fs.existsSync(captured.env.FGOS_ACTIVE_MANIFEST_PATH), 'the addon manifest is staged for the child');
  assert.ok(captured.env.FGOS_HOST_BIN, 'the host binary is staged for the child');

  let spawned = false;
  const missing = runChosenTests(['x.test.mjs', 'gone.test.mjs'], { cwd: root, spawn: () => { spawned = true; return { status: 0 }; } });
  assert.equal(spawned, false);
  assert.equal(missing.status, 1);
  assert.match(missing.message, /gone\.test\.mjs/);
  assert.doesNotMatch(missing.message, /x\.test\.mjs/);
});

test('a chosen run builds the release artifacts only when it names a release-tree test', () => {
  const root = tmpFixtureRoot();
  write(root, 'plain.test.mjs');
  const owner = "import { releaseOutputDir } from './scripts/build-rust-distribution.mjs';\n";
  fs.writeFileSync(path.join(root, 'tree.test.mjs'), `import { test } from 'node:test';\n${owner}test('t', () => { releaseOutputDir(); });\n`);
  fs.writeFileSync(path.join(root, 'helper.mjs'), "export { dir } from './helper-inner.mjs';\n");
  fs.writeFileSync(path.join(root, 'helper-inner.mjs'), `${owner}export const dir = releaseOutputDir();\n`);
  fs.writeFileSync(path.join(root, 'via-helper.test.mjs'), "import { dir } from './helper.mjs';\n");
  fs.writeFileSync(path.join(root, 'cycle.mjs'), "import './cycle.test.mjs';\n");
  fs.writeFileSync(path.join(root, 'cycle.test.mjs'), "import './cycle.mjs';\n");
  fs.writeFileSync(path.join(root, 'string-only.test.mjs'), "// releaseOutputDir in a comment\nconst body = 'releaseOutputDir()';\n");
  const run = (files) => {
    let built = 0;
    runChosenTests(files, { cwd: root, artifacts: () => { built += 1; }, spawn: () => ({ status: 0 }) });
    return built;
  };
  assert.equal(run(['plain.test.mjs']), 0, 'no release-tree test, no build');
  assert.equal(run(['plain.test.mjs', 'tree.test.mjs']), 1, 'a release-tree test builds once, before the run');
  assert.equal(run(['via-helper.test.mjs']), 1, 'a test reaching it through helper modules is release-tree');
  assert.equal(run(['string-only.test.mjs']), 0, 'the word in a string or comment is not a read');
  assert.equal(run(['cycle.test.mjs']), 0, 'an import cycle terminates and reads nothing');

  // Staging a release tree reads the artifacts too, even when the file never names their directory.
  fs.writeFileSync(path.join(root, 'stages.test.mjs'), "import { buildRustDistribution } from './scripts/build-rust-distribution.mjs';\nbuildRustDistribution({ outDir: 'x' });\n");
  assert.equal(run(['stages.test.mjs']), 1, 'a test that stages a release tree is release-tree');
  const real = (name) => path.join(REPO_ROOT, 'test', 'rust-host', name);
  for (const name of ['help-routes.test.mjs', 'release-targets.test.mjs']) {
    assert.equal(run([real(name)]), 1, `${name} alone builds`);
    assert.equal(run(['plain.test.mjs', real(name)]), 1, `${name} with a plain file builds once`);
  }
  assert.equal(run([real('dev-host.test.mjs')]), 0, 'importing only the payload file list stages nothing');
  const order = [];
  runChosenTests([real('help-routes.test.mjs')], { cwd: root, env: STAGED_ENV, artifacts: () => order.push('build'), spawn: () => { order.push('spawn'); return { status: 0 }; } });
  assert.deepEqual(order, ['build', 'spawn'], 'the artifacts are built before the files run');
});

test('a heavy chosen run waits on the full-suite lock and a light one does not', () => {
  const root = tmpFixtureRoot();
  const heavy = Array.from({ length: HEAVY_NODE_FILES }, (_, i) => path.relative(root, write(root, `chosen/heavy-${i}.test.mjs`)));
  const light = path.relative(root, write(root, 'light.test.mjs'));
  const order = [];
  let childEnv = null;
  const queue = () => { order.push('queue'); return () => order.push('release'); };
  const run = (files) => {
    order.length = 0;
    const result = runChosenTests(files, {
      cwd: root,
      env: STAGED_ENV,
      queue,
      // Staging is a cargo build, so a run that never queues must never stage either.
      stage: () => order.push('stage'),
      spawn: (_exec, _argv, opts) => { order.push('run'); childEnv = opts.env; return { status: 0 }; },
    });
    return result.status;
  };
  assert.equal(run(heavy), 0);
  assert.deepEqual(order, ['stage', 'queue', 'run', 'release'], 'the lock driver is staged, then the queue is taken, and the run happens inside it');
  assert.equal(childEnv[QUEUE_HELD_ENV], '1', 'the child never waits on the queue its own parent holds');

  assert.equal(run([light]), 0);
  assert.deepEqual(order, ['run'], 'a light chosen run takes no queue and stages nothing');
  assert.equal(QUEUE_HELD_ENV in childEnv, false, 'nothing claims a hold a light run never took');
});

test('a run holding test seats hands their number down and runs no more files at once than it has seats', () => {
  const root = tmpFixtureRoot();
  const file = path.relative(root, write(root, 'light.test.mjs'));
  let released = 0;
  let seen = null;
  const run = (forwardedArgs) => runChosenTests([file], {
    cwd: root,
    env: {},
    forwardedArgs,
    stage: () => {},
    takeSeats: () => ({ count: 3, handDown: true, release: () => { released += 1; } }),
    spawn: (_exec, argv, opts) => { seen = { argv, env: opts.env }; return { status: 0 }; },
  });
  const concurrency = () => seen.argv.filter((arg) => arg.startsWith('--test-concurrency'));

  assert.equal(run([]).status, 0);
  assert.deepEqual(concurrency(), ['--test-concurrency=3']);
  assert.equal(seen.env.FGOS_TEST_PARALLEL, '3');
  assert.equal(released, 1);

  assert.equal(run(['--test-concurrency=24']).status, 0);
  assert.deepEqual(concurrency(), ['--test-concurrency=3'], 'a caller may only lower it');
  assert.equal(run(['--test-concurrency=2']).status, 0);
  assert.deepEqual(concurrency(), ['--test-concurrency=2']);
});

test('a light run inside a run that holds seats stages nothing', () => {
  const root = tmpFixtureRoot();
  const file = path.relative(root, write(root, 'light.test.mjs'));
  let staged = 0;
  const status = (env) => runChosenTests([file], {
    cwd: root,
    env,
    stage: () => { staged += 1; },
    takeSeats: () => ({ count: 3, handDown: true, release: () => {} }),
    spawn: () => ({ status: 0 }),
  }).status;

  assert.equal(status({ FGOS_TEST_PARALLEL: '3' }), 0);
  assert.equal(staged, 0);
  assert.equal(status({}), 0);
  assert.equal(staged, 1, 'an outer run takes seats through the staged driver');
});

test('a handed-down seat number that is no number of tests is no seat: the run reads its own limits', () => {
  const limits = { ceiling: 4, wanted: 3 };
  const asked = (value) => takeTestSeats({ FGOS_TEST_PARALLEL: value }, { readLimits: () => limits, acquire: (given) => given });
  for (const value of ['0', 'x', '-2', '1.5']) assert.equal(asked(value).wanted, 3, value);
  assert.equal(asked('5').wanted, undefined);
});

test('runTests forwards extra runner args without letting them replace the full file list (R5)', () => {
  const root = tmpFixtureRoot();
  write(root, 'one.test.mjs');
  write(root, 'nested/two.test.mjs');
  let captured = null;

  const result = runTests({
    root,
    cwd: root,
    // Simulates a caller trying to pass a single file path as an "extra
    // arg", the way `npm test -- test/one.test.mjs` would forward it --
    // it must land ALONGSIDE the full discovered set, never replace it.
    forwardedArgs: ['--test-only', 'one.test.mjs'],
    spawn: (execPath, argv) => {
      captured = argv;
      return { status: 0 };
    },
  });

  assert.equal(result.status, 0);
  assert.equal(result.files.length, 2, 'the full discovered set must still be present');
  for (const f of result.files) {
    assert.ok(captured.includes(f), `expected forwarded argv to still include ${f}`);
  }
  assert.ok(captured.includes('--test-only'));
});

test('runTests propagates a real child exit status', () => {
  const root = tmpFixtureRoot();
  write(root, 'x.test.mjs');
  const result = runTests({ root, cwd: root, spawn: () => ({ status: 7 }) });
  assert.equal(result.status, 7);
});

// --- Integration: the script's own CLI entrypoint, spawned for real -------

test('the script itself, spawned as a real process against a tiny fixture tree with a rewritten test root, actually runs node --test and exits 0', () => {
  const root = tmpFixtureRoot();
  write(root, 'ok.test.mjs', "import { test } from 'node:test';\nimport assert from 'node:assert/strict';\ntest('ok', () => assert.ok(true));\n");

  const scriptUrl = new URL('../../scripts/run-tests.mjs', import.meta.url).href;
  const driver = path.join(root, 'drive.mjs');
  fs.writeFileSync(
    driver,
    `import { runTests } from ${JSON.stringify(scriptUrl)};\n` +
      'const lines = [];\n' +
      `const { status } = runTests({ root: ${JSON.stringify(root)}, cwd: ${JSON.stringify(root)}, stdio: 'ignore', log: (m) => lines.push(m) });\n` +
      'for (const l of lines) console.error(l);\n' +
      'process.exitCode = status;\n',
  );

  const result = spawnSyncNode(driver);
  assert.equal(result.status, 0, `nested runner log: ${result.stderr}`);
});

test('a real run measures its CPU and each test file\'s, counting the children a file waited for', { skip: process.platform !== 'linux' }, () => {
  const root = tmpFixtureRoot();
  // The file itself is idle; a fixed amount of work (not a wall-clock wait, which load would shorten) runs in a child it waits for.
  write(root, 'busy.test.mjs', "import { test } from 'node:test';\nimport { spawnSync } from 'node:child_process';\ntest('busy', () => { spawnSync(process.execPath, ['-e', 'let x = 0; for (let i = 0; i < 5e7; i++) x += i; console.log(x)']); });\n");
  write(root, 'idle.test.mjs', "import { test } from 'node:test';\ntest('idle', () => {});\n");
  const scriptUrl = new URL('../../scripts/run-tests.mjs', import.meta.url).href;
  const driver = path.join(root, 'drive.mjs');
  fs.writeFileSync(
    driver,
    `import { runTests } from ${JSON.stringify(scriptUrl)};\n` +
      'const lines = [];\n' +
      `const { status, cpuSeconds, fileCpu } = runTests({ root: ${JSON.stringify(root)}, cwd: ${JSON.stringify(root)}, stdio: 'ignore', log: (m) => lines.push(m) });\n` +
      'console.log(JSON.stringify({ status, cpuSeconds, fileCpu, lines }));\n',
  );

  const result = spawnSyncNode(driver);
  const { status, cpuSeconds, fileCpu, lines } = JSON.parse(result.stdout.trim().split('\n').at(-1));
  const why = JSON.stringify({ status, fileCpu, lines, stderr: result.stderr }, null, 1);
  assert.equal(status, 0, why);
  assert.deepEqual(Object.keys(fileCpu).sort(), ['busy.test.mjs', 'idle.test.mjs'], why);
  assert.ok(fileCpu['busy.test.mjs'] > fileCpu['idle.test.mjs'] + 0.1, why);
  assert.ok(cpuSeconds >= fileCpu['busy.test.mjs'] + fileCpu['idle.test.mjs'], why);
});

test('a test file that exits after its first case fails the run, naming the file and both counts', () => {
  const root = tmpFixtureRoot();
  write(root, 'cut.test.mjs', "import { test } from 'node:test';\ntest('one', () => {});\ntest('two', () => { process.exit(0); });\ntest('three', () => {});\n");
  write(root, 'whole.test.mjs', "import { test } from 'node:test';\ntest('only', () => {});\n");
  const scriptUrl = new URL('../../scripts/run-tests.mjs', import.meta.url).href;
  const driver = path.join(root, 'drive.mjs');
  fs.writeFileSync(
    driver,
    "import fs from 'node:fs';\n" +
      `import { runTests } from ${JSON.stringify(scriptUrl)};\n` +
      'const lines = [];\n' +
      `const { status, vanishedCases } = runTests({ root: ${JSON.stringify(root)}, cwd: ${JSON.stringify(root)}, stdio: 'ignore', log: (m) => lines.push(m), env: { ...process.env, FGOS_TEST_KEEP_TMP: '1' } });\n` +
      // The inner run keeps its temp dir (FGOS_TEST_KEEP_TMP) so the test can say whether its count log was written, and what it held.
      "const keptDir = lines.map((l) => /kept this run's temp dir[^:]*: (.+)$/.exec(l)?.[1]).find(Boolean);\n" +
      "const countLog = keptDir && fs.existsSync(`${keptDir}/case-counts.json`) ? fs.readFileSync(`${keptDir}/case-counts.json`, 'utf8') : null;\n" +
      'if (keptDir) fs.rmSync(keptDir, { recursive: true, force: true });\n' +
      'console.log(JSON.stringify({ status, vanishedCases, lines, keptDir, countLog }));\n',
  );
  const result = spawnSyncNode(driver);
  const { status, vanishedCases, lines, keptDir, countLog } = JSON.parse(result.stdout.trim().split('\n').at(-1));
  const why = JSON.stringify({ status, vanishedCases, keptDir, countLog, lines, stderr: result.stderr }, null, 1);
  assert.notEqual(status, 0, why);
  assert.equal(vanishedCases.length, 1, why);
  assert.equal(vanishedCases[0].file, 'cut.test.mjs', why);
  assert.equal(vanishedCases[0].declared, 3, why);
  assert.ok(vanishedCases[0].reported < 3, why);
  // No failing test file stands for a guard's red, so the run says its failing names are not the whole of it.
  assert.ok(lines.includes('check failure without test names: run-tests guard'), why);
});

test('a real run writes the verify report with the cases that ran, skipped ones left out', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'run-tests-report-'));
  fs.writeFileSync(path.join(root, 'two.test.mjs'), "import { test } from 'node:test';\ntest('a', () => {});\ntest('b', () => {});\ntest.skip('c', () => {});\n");
  const report = path.join(root, 'report');
  const { status } = runTestsRaw({ root, cwd: root, stdio: 'ignore', log: () => {}, env: { ...process.env, FGOS_VERIFY_REPORT: report } });
  assert.equal(status, 0);
  assert.equal(fs.readFileSync(report, 'utf8'), '{"testsRun":2}\n');
});

test('declaredTestCases counts statement-level and describe-level cases and calls a generated one dynamic', () => {
  const head = "import { test, it, describe } from 'node:test';\n";
  assert.deepEqual(declaredTestCases(`${head}test('a', () => {});\ntest.skip('b', () => {});\n// test('c', () => {});\nconst s = "test('d')";\n`), { declared: 2, dynamic: false });
  assert.deepEqual(declaredTestCases(`${head}describe('g', () => {\n  it('a', () => {});\n  it('b', () => {});\n});\n`), { declared: 2, dynamic: false });
  assert.deepEqual(declaredTestCases(`${head}for (const n of [1, 2]) {\n  test(String(n), () => {});\n}\ntest('x', () => {});\n`), { declared: 1, dynamic: true });
  assert.deepEqual(declaredTestCases(`${head}[1, 2].forEach((n) => test(String(n), () => {}));\n`), { declared: 0, dynamic: true });
  assert.deepEqual(declaredTestCases(`${head}test('a', async (t) => {\n  await t.test('sub', () => {});\n});\n`), { declared: 1, dynamic: false });
  assert.deepEqual(declaredTestCases("test('a', () => {});\n"), { declared: 0, dynamic: true }, 'a file that does not import node:test declares nothing');
  assert.equal(declaredTestCases(`${head}describe('g', { skip: cond ? 'why' : false }, () => {\n  it('a', () => {});\n});\n`).dynamic, true, 'a suite skipped by option never reports its cases');
  assert.equal(declaredTestCases(`${head}describe.skip('g', () => {\n  it('a', () => {});\n});\n`).dynamic, true, 'a skipped suite never reports its cases');
});

test('vanishedCases ignores a run filtered by name and a file with no recorded count log', () => {
  const root = tmpFixtureRoot();
  write(root, 'a.test.mjs', "import { test } from 'node:test';\ntest('x', () => {});\n");
  const log = path.join(root, 'counts.json');
  fs.writeFileSync(log, '{}');
  assert.deepEqual(vanishedCases(['a.test.mjs'], root, log), [{ file: 'a.test.mjs', declared: 1, reported: 0 }]);
  assert.deepEqual(vanishedCases(['a.test.mjs'], root, log, ['--test-name-pattern=y']), []);
  assert.deepEqual(vanishedCases(['a.test.mjs'], root, path.join(root, 'missing.json')), []);
});

test('the script itself, spawned for real, refuses (non-zero, no crash) over an empty tree', () => {
  const root = tmpFixtureRoot();
  const scriptUrl = new URL('../../scripts/run-tests.mjs', import.meta.url).href;
  const driver = path.join(root, 'drive.mjs');
  fs.writeFileSync(
    driver,
    `import { runTests } from ${JSON.stringify(scriptUrl)};\n` +
      `const { status, message } = runTests({ root: ${JSON.stringify(path.join(root, 'empty'))}, stdio: 'ignore' });\n` +
      'if (message) console.error(message);\n' +
      'process.exitCode = status;\n',
  );
  fs.mkdirSync(path.join(root, 'empty'));

  const result = spawnSyncNode(driver);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /discovered 0 test files/);
});

function spawnSyncNode(scriptPath) {
  return spawnSync(process.execPath, [scriptPath], { encoding: 'utf8' });
}

// --- Integration: the real CLI entrypoint guard, proven by actually --------
// running `node scripts/run-tests.mjs` as its own process (never importing
// its exports) against a faithfully-mirrored "scripts/ + test/" layout. A
// broken `import.meta.url === \`file://${process.argv[1]}\`` guard makes the
// whole top-level `if` block silently never run: the process would exit 0
// with no stderr at all instead of refusing loudly, which is exactly the
// failure the tests above (driving `runTests` through an imported driver)
// can never catch.

const realScriptPath = fileURLToPath(new URL('../../scripts/run-tests.mjs', import.meta.url));
const realLibPath = fileURLToPath(new URL('../../scripts/lib/is-main-module.mjs', import.meta.url));
const realQueueLibPath = fileURLToPath(new URL('../../scripts/lib/full-suite-queue.mjs', import.meta.url));
const mirroredRoots = [];

after(() => {
  for (const root of mirroredRoots) fs.rmSync(root, { recursive: true, force: true });
});

function mirroredRepoRoot(prefix) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  mirroredRoots.push(root);
  fs.mkdirSync(path.join(root, 'scripts', 'lib'), { recursive: true });
  fs.mkdirSync(path.join(root, 'test'), { recursive: true }); // empty: zero test files
  fs.copyFileSync(realScriptPath, path.join(root, 'scripts', 'run-tests.mjs'));
  fs.copyFileSync(realLibPath, path.join(root, 'scripts', 'lib', 'is-main-module.mjs'));
  fs.copyFileSync(realQueueLibPath, path.join(root, 'scripts', 'lib', 'full-suite-queue.mjs'));
  // ...and the libraries run-tests.mjs and the addon stager import.
  for (const rel of ['lib/dev-host-manifest.mjs', 'lib/release-artifact.mjs', 'lib/release-targets.mjs', 'lib/test-file-cpu.mjs', 'lib/git-addon-stage.mjs', 'lib/git-dir-layout.mjs', 'lib/git-ports.mjs', 'git-addon.mjs', 'lib/js-source-lexer.mjs', 'lib/test-file-watchdog.mjs', 'lib/test-shards.mjs', 'lib/native-door.mjs', 'lib/host-bin.mjs', 'lib/fs-safe.mjs', 'ort-static.mjs']) {
    fs.copyFileSync(fileURLToPath(new URL(`../../scripts/${rel}`, import.meta.url)), path.join(root, 'scripts', rel));
  }
  // The contracts the stager reads live under packages/: link the tree in whole.
  fs.symlinkSync(path.join(REPO_ROOT, 'packages'), path.join(root, 'packages'), 'dir');
  return root;
}

test('the real entrypoint, run directly as `node scripts/run-tests.mjs` against an empty test/ dir, refuses with exit 1 and a message', () => {
  const root = mirroredRepoRoot('run-tests-cli-');
  const result = spawnSync(process.execPath, [path.join(root, 'scripts', 'run-tests.mjs')], {
    cwd: root,
    encoding: 'utf8',
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /discovered 0 test files/);
});

test('the real entrypoint still fires when its own absolute path contains a space (URL-encoding mismatch, not just a Windows-only bug)', () => {
  const root = mirroredRepoRoot('run tests cli-');
  assert.match(root, / /, 'fixture root must actually contain a space to exercise this case');
  const result = spawnSync(process.execPath, [path.join(root, 'scripts', 'run-tests.mjs')], {
    cwd: root,
    encoding: 'utf8',
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /discovered 0 test files/);
});

test('the real entrypoint still fires when invoked through a symlink pointing at it (import.meta.url resolves to the symlink\'s real target, argv[1] stays the symlink path)', () => {
  const root = mirroredRepoRoot('run-tests-symlink-cli-');
  const link = path.join(root, 'run-tests-link.mjs');
  fs.symlinkSync(path.join(root, 'scripts', 'run-tests.mjs'), link);
  const result = spawnSync(process.execPath, [link], { cwd: root, encoding: 'utf8' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /discovered 0 test files/);
});

test('buildTestEnv passes on only the OS, toolchain and suite variables of the shell that started the run', () => {
  const env = buildTestEnv({
    PATH: '/usr/bin', HOME: '/home/u', LC_ALL: 'C', CARGO_TARGET_DIR: '/t', RUSTUP_HOME: '/r', ORT_LIB_LOCATION: '/ort', FGOS_TEST_KEEP_TMP: '1', SystemRoot: 'C:\\Windows',
    // An enclosing node --test, the host's pinned state root, a herdr pane and an agent CLI's session.
    NODE_TEST_CONTEXT: 'child-v8', FGOS_STATE_ROOT: '/real/state/fgos', FGOS_STATE_HOME: '/real/state',
    HERDR_ENV: '1', HERDR_SOCKET_PATH: '/run/herdr.sock', FGOS_HERDR_BIN: '/usr/bin/herdr', CLAUDE_CODE_SESSION_ID: 's1', CODEX_THREAD_ID: 't1',
    // A caller's Git repository selection would send every fixture's git at the real checkout.
    GIT_DIR: '/real/.git', GIT_WORK_TREE: '/real', GIT_INDEX_FILE: '/real/.git/index',
  });
  for (const key of ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_INDEX_FILE']) assert.equal(key in env, false, key);
  for (const key of ['PATH', 'HOME', 'LC_ALL', 'CARGO_TARGET_DIR', 'RUSTUP_HOME', 'ORT_LIB_LOCATION', 'FGOS_TEST_KEEP_TMP', 'SystemRoot']) assert.ok(key in env, key);
  for (const key of ['NODE_TEST_CONTEXT', 'FGOS_STATE_ROOT', 'FGOS_STATE_HOME', 'HERDR_ENV', 'HERDR_SOCKET_PATH', 'FGOS_HERDR_BIN', 'CLAUDE_CODE_SESSION_ID', 'CODEX_THREAD_ID']) assert.equal(key in env, false, key);
});

test('buildTestEnv points the claude CLI at a missing binary unless the caller names one, so no test reaches the real claude', () => {
  assert.equal(buildTestEnv({ PATH: '/usr/bin' }).FGOS_CLAUDE_COMMAND, '/nonexistent/fgos-test-claude-binary');
  assert.equal(buildTestEnv({ PATH: '/usr/bin', FGOS_CLAUDE_COMMAND: '/fixture/claude' }).FGOS_CLAUDE_COMMAND, '/fixture/claude');
});

test('buildTestEnv turns off the agy self-updater, so a fixture that reaches agy leaves no detached process', () => {
  assert.equal(buildTestEnv({ PATH: '/usr/bin' }).AGY_CLI_DISABLE_AUTO_UPDATE, 'true');
});

// --- per-run temp dir: every fixture the suite mkdtemps lands under one
// directory that is removed when the run ends, so leaked fixtures can never
// pile up in the OS temp dir across runs.

function tempBase() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'run-tests-tmpbase-'));
}

test('runSelectedTests points the child at a fresh per-run temp dir, fails a run that leaks into it naming the prefix, and still removes the dir', () => {
  const base = tempBase();
  let seen;
  const logs = [];
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base },
    log: (msg) => logs.push(msg),
    spawn: (_exec, _argv, opts) => {
      seen = opts.env;
      fs.writeFileSync(path.join(opts.env.TMPDIR, 'fgos-leaked-abc123'), 'x'); // a test that never cleans up
      return { status: 0 };
    },
  });
  assert.equal(result.status, 1, 'a child that exits 0 but leaves a temp entry fails the run');
  assert.deepEqual(result.tempLeftovers, { 'fgos-leaked-': 1 });
  assert.ok(logs.some((line) => line.includes('fgos-leaked-*: 1')), 'the leftover prefix is named');
  assert.equal(path.dirname(seen.TMPDIR), fs.realpathSync(base));
  assert.match(path.basename(seen.TMPDIR), /^fgos-test-run-/);
  assert.equal(seen.TMP, seen.TMPDIR);
  assert.equal(seen.TEMP, seen.TMPDIR);
  assert.equal(fs.existsSync(seen.TMPDIR), false, 'the per-run dir and everything leaked into it is gone');
  fs.rmSync(base, { recursive: true, force: true });
});

test('a run that was killed leaves no fgos-test-run dir once the next run starts, and a live run\'s dir is never removed', async () => {
  const base = tempBase();
  const child = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { stdio: 'ignore' });
  await delay(100);
  const seen = observe(child.pid);
  assert.equal(seen.kind, 'live');
  const { kind: _kind, ...deadOwner } = seen;
  const killedRun = path.join(base, 'fgos-test-run-killed1');
  const liveRun = path.join(base, 'fgos-test-run-alive01');
  const unmarkedRun = path.join(base, 'fgos-test-run-legacy');
  for (const dir of [killedRun, liveRun, unmarkedRun]) fs.mkdirSync(dir);
  fs.writeFileSync(path.join(killedRun, RUN_OWNER_MARKER), JSON.stringify({ owner: deadOwner }));
  fs.writeFileSync(path.join(liveRun, RUN_OWNER_MARKER), JSON.stringify({ owner: selfRecord() }));
  child.kill('SIGKILL');
  await new Promise((resolve) => child.once('exit', resolve));

  let seenTmp;
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base },
    spawn: (_exec, _argv, opts) => {
      seenTmp = opts.env.TMPDIR;
      assert.equal(fs.existsSync(path.join(seenTmp, RUN_OWNER_MARKER)), true, 'the run records its owner');
      return { status: 0 };
    },
  });
  assert.equal(result.status, 0);
  assert.equal(fs.existsSync(killedRun), false, 'the dead run\'s dir was swept');
  assert.equal(fs.existsSync(liveRun), true, 'a live run\'s dir stays');
  assert.equal(fs.existsSync(unmarkedRun), true, 'a dir with no owner recorded stays');
  assert.equal(fs.existsSync(seenTmp), false, 'this run\'s own dir is removed when it ends');
  fs.rmSync(base, { recursive: true, force: true });
});

test('a run inside another pid namespace records the gate\'s anchor, so a sweeper outside the namespace judges its dir dead once the anchor is dead', async () => {
  const child = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { stdio: 'ignore' });
  await delay(100);
  const seen = observe(child.pid);
  assert.equal(seen.kind, 'live');
  const { kind: _kind, ...anchor } = seen;
  const own = selfRecord();
  assert.equal(runOwnerRecord({}).anchor, undefined, 'no anchor in the env, none recorded');
  assert.equal(runOwnerRecord({ FGOS_PIDNS_ANCHOR: 'stale' }).anchor, undefined, 'an unreadable anchor is not recorded');
  const inside = runOwnerRecord({ FGOS_PIDNS_ANCHOR: JSON.stringify(anchor) });
  assert.deepEqual(inside, { ...own, anchor });

  const base = tempBase();
  const dir = path.join(base, 'fgos-test-run-inns001');
  fs.mkdirSync(dir);
  const otherNamespace = { ...inside, pidNs: `${own.pidNs}-inner`, pid: 1 };
  fs.writeFileSync(path.join(dir, RUN_OWNER_MARKER), JSON.stringify({ owner: otherNamespace }));
  assert.deepEqual(sweepDeadRunTemps(base).removed, [], 'the anchor is alive: the dir stays');
  child.kill('SIGKILL');
  await new Promise((resolve) => child.once('exit', resolve));
  assert.deepEqual(sweepDeadRunTemps(base).removed, [dir], 'the anchor is dead: the namespace died with it');
  fs.rmSync(base, { recursive: true, force: true });
});

test('sweepDeadRunTemps leaves a dir whose owner the door cannot judge, naming why', () => {
  const base = tempBase();
  const dir = path.join(base, 'fgos-test-run-unsure1');
  fs.mkdirSync(dir);
  fs.writeFileSync(path.join(dir, RUN_OWNER_MARKER), JSON.stringify({ owner: { pid: 1 } }));
  const { removed, kept } = sweepDeadRunTemps(base, { judge: () => 'unknown' });
  assert.deepEqual(removed, []);
  assert.deepEqual(kept, [{ dir, reason: 'owner is unknown' }]);
  fs.rmSync(base, { recursive: true, force: true });
});

test('runSelectedTests refuses to start when a .fgos directory sits above the temp root, naming it', () => {
  const outer = tempBase();
  try {
    const stray = path.join(outer, '.fgos');
    fs.mkdirSync(stray);
    const tempRoot = path.join(outer, 'nested', 'tmp');
    fs.mkdirSync(tempRoot, { recursive: true });
    assert.equal(strayFgosAbove(tempRoot), stray);
    let spawned = false;
    const result = runSelectedTests(['a.test.mjs'], { cwd: outer, env: { TMPDIR: tempRoot }, spawn: () => { spawned = true; return { status: 0 }; } });
    assert.equal(result.status, 1);
    assert.equal(spawned, false);
    assert.ok(result.message.includes(stray), 'the message names the stray directory');
    assert.match(result.message, /Remove /);
    assert.deepEqual(fs.readdirSync(tempRoot), [], 'no per-run directory was created');
  } finally {
    fs.rmSync(outer, { recursive: true, force: true });
  }
});

test('runSelectedTests keeps the per-run temp dir when FGOS_TEST_KEEP_TMP=1, and says where', () => {
  const base = tempBase();
  const logs = [];
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base, [KEEP_TMP_ENV]: '1' },
    spawn: () => ({ status: 0 }),
    log: (msg) => logs.push(msg),
  });
  assert.equal(fs.existsSync(result.runTemp), true);
  assert.match(logs.join('\n'), new RegExp(result.runTemp.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
  fs.rmSync(base, { recursive: true, force: true });
});

test('runSelectedTests fails a run that leaves temp dirs behind under any prefix, not only fgos-, and names their prefixes', () => {
  const base = tempBase();
  const logs = [];
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base },
    spawn: (_exec, _argv, opts) => {
      for (const name of ['fgos-leaky-test-Ab12Cd', 'fgos-leaky-test-Zy98Xw', 'fgos-other-q1w2e3', 'rot-a1B2c3', 'srhX9y8Z7']) fs.mkdirSync(path.join(opts.env.TMPDIR, name));
      return { status: 0 };
    },
    log: (msg) => logs.push(msg),
  });
  assert.equal(result.status, 1);
  assert.deepEqual(result.tempLeftovers, { 'fgos-leaky-test-': 2, 'fgos-other-': 1, 'rot-': 1, srh: 1 });
  assert.match(logs.join('\n'), /fgos-leaky-test-\*: 2/);
  assert.match(logs.join('\n'), /rot-\*: 1/);
  assert.equal(fs.existsSync(result.runTemp), false, 'the run dir is still removed');
  fs.rmSync(base, { recursive: true, force: true });
});

test('runSelectedTests passes a run whose temp root holds no fgos-* leftovers', () => {
  const base = tempBase();
  const result = runSelectedTests(['a.test.mjs'], { cwd: base, env: { TMPDIR: base }, spawn: () => ({ status: 0 }) });
  assert.equal(result.status, 0);
  assert.deepEqual(result.tempLeftovers, {});
  fs.rmSync(base, { recursive: true, force: true });
});

// The suite runs inside a checkout of the real repository: a test that registers a linked checkout there
// and keeps it leaves a registration that outlives the run's temp dir and blocks every later worktree add
// on the machine. The run fails, names it and takes it back through the Worktree port's prune (injected
// here; the port's own refusal rules are the Git crate's proof); a registration the port refuses stays named.
test('a run fails when it leaves a linked-checkout registration in its temp dir, names it and prunes it once the checkout is gone', () => {
  const base = tempBase();
  const registrations = path.join(base, '.git', 'worktrees');
  const register = (name, checkout) => {
    fs.mkdirSync(path.join(registrations, name), { recursive: true });
    fs.writeFileSync(path.join(registrations, name, 'gitdir'), `${path.join(checkout, '.git')}\n`);
  };
  register('kept-by-a-person', path.join(base, 'elsewhere'));
  const pruned = [];
  const run = (prune) => {
    const logs = [];
    const result = runSelectedTests(['a.test.mjs'], {
      cwd: base,
      env: { TMPDIR: base },
      log: (msg) => logs.push(msg),
      pruneCheckout: prune,
      spawn: (_exec, _argv, { env }) => {
        const checkout = path.join(env.TMPDIR, 'fgos-worktrees', 'verify-AbCdEf');
        fs.mkdirSync(checkout, { recursive: true });
        register('verify-AbCdEf', checkout);
        return { status: 0 };
      },
    });
    return { result, logs };
  };

  const removed = run((checkout) => {
    assert.equal(fs.existsSync(checkout), false, 'pruned only after the run dir and the checkout in it are gone');
    pruned.push(checkout);
    fs.rmSync(path.join(registrations, 'verify-AbCdEf'), { recursive: true });
  });
  assert.equal(removed.result.status, 1);
  assert.deepEqual(removed.result.strayWorktrees.map((w) => [w.name, w.removed]), [['verify-AbCdEf', true]]);
  assert.deepEqual(pruned.map((c) => path.basename(c)), ['verify-AbCdEf']);
  assert.ok(removed.logs.some((line) => line.includes('verify-AbCdEf') && line.includes('removed now')), 'the ERROR names the registration and says it went');
  assert.ok(fs.existsSync(path.join(registrations, 'kept-by-a-person')), "a registration outside the run's dirs is never touched");

  const refused = run(() => { throw Object.assign(new Error('not ours'), { code: 'worktree-prune-registration-unproven' }); });
  assert.equal(refused.result.status, 1);
  assert.deepEqual(refused.result.strayWorktrees.map((w) => [w.name, w.removed, w.reason]), [['verify-AbCdEf', false, 'worktree-prune-registration-unproven']]);
  assert.ok(refused.logs.some((line) => line.includes('still registered: worktree-prune-registration-unproven')));
  assert.ok(refused.logs.some((line) => line.includes('git worktree prune')), 'what still stands comes with the manual step');
  fs.rmSync(base, { recursive: true, force: true });
});

// The launcher of a killed run cannot clean up; its watchdog sibling removes the run's dirs. A linked
// checkout a test registered in them would outlive them and block every later worktree add, so the
// watchdog prunes it too, and only after the dirs are gone.
test("a killed run's watchdog prunes the registrations of linked checkouts that were in the run dirs it removed", () => {
  const base = tempBase();
  const registrations = path.join(base, '.git', 'worktrees');
  const runDir = path.join(base, 'fgos-test-run-XyZ');
  const checkout = path.join(runDir, 'fgos-worktrees', 'verify-Killed');
  fs.mkdirSync(checkout, { recursive: true });
  fs.mkdirSync(path.join(registrations, 'verify-Killed'), { recursive: true });
  fs.writeFileSync(path.join(registrations, 'verify-Killed', 'gitdir'), `${path.join(checkout, '.git')}\n`);
  const pruned = [];
  const reaped = reapRunDirs([runDir], {
    repo: base,
    prune: (target) => { assert.equal(fs.existsSync(runDir), false, 'the dirs go first'); pruned.push(target); },
  });
  assert.equal(fs.existsSync(runDir), false);
  assert.deepEqual(reaped.map((r) => [r.name, r.removed]), [['verify-Killed', true]]);
  assert.deepEqual(pruned.map((c) => path.basename(c)), ['verify-Killed']);
  fs.rmSync(base, { recursive: true, force: true });
});

// A fixture's child that outlives its test keeps running in a directory the run then deletes (a blocked git hook
// lived on for days that way); the run stops it and fails.
test('a run fails when a process it started still runs in its temp dir, names it and stops it', { skip: windowsGap('stray-scan') }, async () => {
  const base = tempBase();
  const logs = [];
  let straggler;
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base },
    log: (msg) => logs.push(msg),
    spawn: (_exec, _argv, { env }) => {
      // A fixture's child inherits the run's temp root, which is how the run finds it.
      straggler = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { detached: true, stdio: 'ignore', env: { ...process.env, TMPDIR: env.TMPDIR } });
      straggler.unref();
      return { status: 0 };
    },
  });
  assert.equal(result.status, 1);
  assert.deepEqual(result.strayProcesses.map((p) => p.pid), [straggler.pid]);
  assert.ok(logs.some((line) => line.includes(String(straggler.pid))), 'the ERROR names the process');
  const deadline = Date.now() + 5000;
  const alive = () => { try { process.kill(straggler.pid, 0); return true; } catch { return false; } };
  while (alive() && Date.now() < deadline) await delay(20);
  assert.equal(alive(), false, 'the run stopped it');
  fs.rmSync(base, { recursive: true, force: true });
});

// A stray the door cannot stop (identity unreadable, signal refused) leaves a process running; counting it as
// "killed now" or skipping it silently would let a leak pass, so the run fails and names a next step.
test('a run fails when a stray cannot be stopped, and names the process with a next step', { skip: windowsGap('stray-scan') }, async () => {
  const base = tempBase();
  const logs = [];
  let straggler;
  try {
    const result = runSelectedTests(['a.test.mjs'], {
      cwd: base,
      env: { TMPDIR: base },
      log: (msg) => logs.push(msg),
      stopInside: (_dir, { views }) => ({ left: views.filter((view) => view.pid === straggler.pid).map((view) => ({ ...view, tuple: null })) }),
      spawn: (_exec, _argv, { env }) => {
        straggler = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { stdio: 'ignore', env: { ...process.env, TMPDIR: env.TMPDIR } });
        return { status: 0 };
      },
    });
    assert.equal(result.status, 1);
    assert.equal(result.strayRefusals.length, 1);
    assert.ok(result.strayRefusals[0].includes(`ps -o pid,lstart,args -p ${straggler.pid}`) && result.strayRefusals[0].includes('identity could not be read'));
    assert.ok(logs.some((line) => line.includes('could not be stopped')), 'the run says it is refusing, not that the stray was killed');
    assert.equal(straggler.signalCode, null, 'nothing was sent');
  } finally {
    straggler?.kill('SIGKILL');
    fs.rmSync(base, { recursive: true, force: true });
  }
});

// The watchdog polls the process table by spawning `ps`; a child that inherited the run's temp roots would be
// counted as a stray of the run while it is still alive.
test("the run's watchdog does not carry the run's temp roots into the processes it spawns", () => {
  const base = tempBase();
  const seen = path.join(base, 'watchdog-env.json');
  const preload = path.join(base, 'record-watchdog-env.mjs');
  const watchdogPath = fileURLToPath(new URL('../../scripts/lib/test-file-watchdog.mjs', import.meta.url));
  fs.writeFileSync(preload, `import fs from 'node:fs';\nif (process.argv[1] === ${JSON.stringify(watchdogPath)}) fs.writeFileSync(${JSON.stringify(seen)}, JSON.stringify({ tmp: process.env.TMPDIR ?? null, fixture: process.env.FGOS_TEST_FIXTURE_ROOT ?? null }));\n`);
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { ...process.env, TMPDIR: base, NODE_OPTIONS: `--import=${pathToFileURL(preload).href}` },
    log: () => {},
    watchdog: true,
    spawn: () => ({ status: 0 }),
  });
  assert.deepEqual(JSON.parse(fs.readFileSync(seen, 'utf8')), { tmp: null, fixture: null });
  assert.deepEqual(result.strayProcesses, []);
  fs.rmSync(base, { recursive: true, force: true });
});

// Without a time limit one hung file holds the run for hours; there is no safe way to run on, so no test starts.
test('a run refuses before running any test when the per-file time limit cannot start', () => {
  const base = tempBase();
  const logs = [];
  let spawned = false;
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base },
    log: (msg) => logs.push(msg),
    watchdog: true,
    startWatchdog: () => ({ stop: () => [], failure: () => 'the process door is unavailable: not shipped' }),
    spawn: () => { spawned = true; return { status: 0 }; },
  });
  assert.equal(spawned, false);
  assert.equal(result.status, 1);
  assert.ok(logs.some((line) => line.includes('no test was run') && line.includes('not shipped')));
  fs.rmSync(base, { recursive: true, force: true });
});

// The secretary's confined run of 2026-12-08 ended 0 after "no test was run": a run whose addon and host cannot be
// staged (no cargo, a cage that refuses the write) is a failed run that names the cause, never a green one.
test('a run whose native addon and host cannot be staged exits non-zero, names it and spawns no test; a throw before any test is one such line', () => {
  const base = tempBase();
  // A fresh process: staging is cached per process, so only a new one meets an empty target dir and no cargo.
  const script = `import { runSelectedTests } from ${JSON.stringify(pathToFileURL(path.join(REPO_ROOT, 'scripts/run-tests.mjs')).href)};
let spawned = false;
const r = runSelectedTests(['a.test.mjs'], { cwd: ${JSON.stringify(base)}, env: { PATH: ${JSON.stringify(path.join(base, 'no-bin'))}, TMPDIR: ${JSON.stringify(base)}, CARGO_TARGET_DIR: ${JSON.stringify(path.join(base, 'target'))} }, log: () => {}, watchdog: false, spawn: () => { spawned = true; return { status: 0 }; } });
console.log(JSON.stringify({ spawned, status: r.status, message: r.message }));`;
  const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], { encoding: 'utf8', env: { PATH: process.env.PATH } });
  const out = JSON.parse(run.stdout.trim().split('\n').at(-1));
  assert.equal(out.spawned, false);
  assert.equal(out.status, 1);
  assert.match(out.message, /no test was run: the native addon and host binary could not be staged: /);
  assert.deepEqual(refusedByName(() => { throw new Error('boom'); }), { status: 1, guardFailed: true, files: [], message: 'run-tests: ERROR: no test was run: boom\ncheck failure without test names: run-tests threw' });
  fs.rmSync(base, { recursive: true, force: true });
});

// The watchdog proves it can kill before it says ready; a door it cannot load is reported in its journal.
test('the watchdog reports failed in its journal, and exits, when the process door cannot load', () => {
  const base = tempBase();
  const out = path.join(base, 'journal.jsonl');
  const limits = path.join(base, 'limits.json');
  fs.writeFileSync(limits, '{}');
  fs.writeFileSync(out, '');
  const watchdogPath = fileURLToPath(new URL('../../scripts/lib/test-file-watchdog.mjs', import.meta.url));
  const record = { host: 'h', pid: process.pid, startTime: '1', pidNs: 'x' };
  const result = spawnSync(process.execPath, [watchdogPath, `--parent=${process.pid}`, `--parent-record=${JSON.stringify(record)}`, '--poll-ms=1000', `--limits=${limits}`, `--out=${out}`], {
    // Windows finds PowerShell and taskkill on PATH: an empty PATH is the unavailable tool there.
    cwd: base, encoding: 'utf8', env: { PATH: process.platform === 'win32' ? base : process.env.PATH, FGOS_HOST_BIN: path.join(base, 'no-such-host') },
  });
  assert.equal(result.status, 2);
  const entries = fs.readFileSync(out, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line));
  assert.deepEqual(entries.map((entry) => Object.keys(entry)), [['failed']]);
  assert.ok(entries[0].failed.includes('no time limit would hold'));
  fs.rmSync(base, { recursive: true, force: true });
});

test('leftoverTempPrefixes groups by prefix without the random suffix and tolerates a missing root', () => {
  assert.deepEqual(leftoverTempPrefixes('/nope', () => ['fgos-cli-AAAAAA', 'fgos-cli-BBBBBB', 'hcQ1w2E3', RUN_OWNER_MARKER]), { 'fgos-cli-': 2, hc: 1 });
  assert.deepEqual(leftoverTempPrefixes('/nope', () => [...RUNNER_OWN_FILES]), {}, 'a run root holding only the runner\'s own files has no leftover');
  assert.deepEqual(leftoverTempPrefixes('/nope', () => [...RUNNER_OWN_FILES, 'rot-AbC123', 'srhXyZ789']), { 'rot-': 1, srh: 1 });
  assert.deepEqual(leftoverTempPrefixes('/nope', () => ['__PSScriptPolicyTest_9a8b7c6d.ps1', '__PSScriptPolicyTest_0f1e2d3c.psm1']), {}, 'the files Windows PowerShell writes to probe its execution policy are not a test\'s leftover');
  assert.deepEqual(leftoverTempPrefixes('/nope', () => ['__PSScriptPolicyTest_9a8b7c6d.txt']), { '__PSScriptPolicyTest_9a8b7c6d.txt': 1 }, 'only the policy probe names are passed over');
  assert.deepEqual(leftoverTempPrefixes('/nope', () => { throw new Error('ENOENT'); }), {});
});

// A leftover count alone cannot say which file left the tree; no other test reads the owner marker.
test('a leftover process temp root names the test file that owns it and its top-level entries', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-describe-'));
  try {
    const owned = path.join(root, 'fgos-tp-AAAAAA');
    fs.mkdirSync(path.join(owned, 'repo'), { recursive: true });
    fs.writeFileSync(path.join(owned, '.owner'), '/x/test/a.test.mjs\n');
    fs.mkdirSync(path.join(root, 'fgos-tp-BBBBBB'));
    fs.mkdirSync(path.join(root, 'fgos-cli-CCCCCC'));
    const described = describeLeftoverTemps(root).sort((a, b) => a.name.localeCompare(b.name));
    assert.deepEqual(described.map(({ name, owner }) => [name, owner]), [['fgos-tp-AAAAAA', '/x/test/a.test.mjs'], ['fgos-tp-BBBBBB', null]]);
    assert.match(described[0].entries.join(), /^repo@\d{4}-/);
    assert.deepEqual(described[1].entries, []);
    assert.deepEqual(describeLeftoverTemps(path.join(root, 'missing')), []);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('a test process that imports process-tmp-root.mjs keeps its temp files in a private dir and removes it at exit', () => {
  const helper = new URL('../helpers/process-tmp-root.mjs', import.meta.url).href;
  const script = `import { PROCESS_TEMP_ROOT } from ${JSON.stringify(helper)};
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path';
fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-never-cleaned-'));
console.log(JSON.stringify({ root: PROCESS_TEMP_ROOT, tmpdir: os.tmpdir() }));`;
  const base = tempBase();
  const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], { encoding: 'utf8', // os.tmpdir() reads TMP and TEMP on Windows, TMPDIR elsewhere.
  env: { ...process.env, TMPDIR: base, TMP: base, TEMP: base, FGOS_KEEP_TEST_FIXTURES: '' } });
  assert.equal(run.status, 0, run.stderr);
  const { root, tmpdir } = JSON.parse(run.stdout);
  assert.equal(tmpdir, root);
  assert.equal(path.dirname(root), fs.realpathSync(base));
  assert.deepEqual(fs.readdirSync(base), [], 'nothing survives the process, including the dir the script never removed');
  fs.rmSync(base, { recursive: true, force: true });
});

test('a test process waits at exit for a detached seal child that names its private root or a watched fixture dir', { skip: process.platform === 'win32' }, () => {
  const helper = new URL('../helpers/process-tmp-root.mjs', import.meta.url).href;
  const base = tempBase();
  const fixture = fs.mkdtempSync(path.join(base, 'fixture-'));
  const marker = (name) => path.join(base, name);
  // The parent ends at once; each child is a real process whose command line names a directory and ` store seal `,
  // and which writes its marker only after the parent's exit hook has had to wait for it (the watched one outlives the other, so it cannot be covered by waiting for the first).
  const script = `import { PROCESS_TEMP_ROOT, watchSealChildrenOf } from ${JSON.stringify(helper)};
import { spawn } from 'node:child_process';
import path from 'node:path';
watchSealChildrenOf(${JSON.stringify(fixture)});
const child = (named, file, ms) => spawn(process.execPath, ['-e', 'setTimeout(() => require("node:fs").writeFileSync(process.argv[1], "done"), ' + ms + ')', file, 'store', 'seal', path.join(named, 'repo')], { detached: true, stdio: 'ignore' }).unref();
child(PROCESS_TEMP_ROOT, ${JSON.stringify(marker('own'))}, 100);
child(${JSON.stringify(fixture)}, ${JSON.stringify(marker('watched'))}, 1200);`;
  const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], { encoding: 'utf8', env: { ...process.env, TMPDIR: base, FGOS_KEEP_TEST_FIXTURES: '' } });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(fs.readFileSync(marker('own'), 'utf8'), 'done', 'the exit hook waited for the child naming the private root');
  assert.equal(fs.readFileSync(marker('watched'), 'utf8'), 'done', 'and for the child naming a watched fixture dir');
  fs.rmSync(base, { recursive: true, force: true });
});

test('a test process ended by SIGTERM still removes its private temp dir', { skip: windowsGap('signal-delivery') }, async () => {
  const helper = new URL('../helpers/process-tmp-root.mjs', import.meta.url).href;
  const script = `import ${JSON.stringify(helper)};
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path';
fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-never-cleaned-'));
console.log('ready'); setInterval(() => {}, 1000);`;
  const base = tempBase();
  const child = spawn(process.execPath, ['--input-type=module', '-e', script], { env: { ...process.env, TMPDIR: base, FGOS_KEEP_TEST_FIXTURES: '' }, stdio: ['ignore', 'pipe', 'inherit'] });
  await new Promise((resolve) => child.stdout.once('data', resolve));
  const closed = new Promise((resolve) => child.once('close', resolve));
  child.kill('SIGTERM');
  await closed;
  assert.deepEqual(fs.readdirSync(base), []);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a SIGTERM kill keeps its signal status: the helper cleans up and re-raises instead of exiting with a code', { skip: windowsGap('signal-delivery') }, async () => {
  const helper = new URL('../helpers/process-tmp-root.mjs', import.meta.url).href;
  const script = `import ${JSON.stringify(helper)};
console.log('ready'); setInterval(() => {}, 1000);`;
  const child = spawn(process.execPath, ['--input-type=module', '-e', script], { env: { ...process.env, FGOS_KEEP_TEST_FIXTURES: '' }, stdio: ['ignore', 'pipe', 'inherit'] });
  await new Promise((resolve) => child.stdout.once('data', resolve));
  const closed = new Promise((resolve) => child.once('close', (code, signal) => resolve({ code, signal })));
  child.kill('SIGTERM');
  assert.deepEqual(await closed, { code: null, signal: 'SIGTERM' });
});

test('a test process that installs its own SIGINT handler keeps full ownership of the signal and carries on', { skip: windowsGap('signal-delivery') }, () => {
  const helper = new URL('../helpers/process-tmp-root.mjs', import.meta.url).href;
  const script = `import { PROCESS_TEMP_ROOT } from ${JSON.stringify(helper)};
import fs from 'node:fs';
let seen = 0;
process.on('SIGINT', () => { seen += 1; });
process.emit('SIGINT');
process.kill(process.pid, 'SIGINT');
await new Promise((resolve) => setTimeout(resolve, 100));
console.log(JSON.stringify({ seen, rootExists: fs.existsSync(PROCESS_TEMP_ROOT) }));`;
  const base = tempBase();
  const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], { encoding: 'utf8', env: { ...process.env, TMPDIR: base, FGOS_KEEP_TEST_FIXTURES: '' } });
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(JSON.parse(run.stdout), { seen: 2, rootExists: true });
  assert.deepEqual(fs.readdirSync(base), [], 'the private dir is still removed at normal exit');
  fs.rmSync(base, { recursive: true, force: true });
});

test('runSelectedTests removes the per-run temp dir even when spawning the suite throws', () => {
  const base = tempBase();
  let runTemp;
  assert.throws(() => runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base },
    spawn: (_exec, _argv, opts) => { runTemp = opts.env.TMPDIR; throw new Error('spawn blew up'); },
  }), /spawn blew up/);
  assert.equal(fs.existsSync(runTemp), false);
  fs.rmSync(base, { recursive: true, force: true });
});

test('one per-run root covers the builds and the child, and is removed after a failing child; a missing TMPDIR falls back to the system temp dir', () => {
  const base = tempBase();
  const env = { TMPDIR: base, PATH: process.env.PATH };
  let buildTemp;
  let childTemp;
  assert.throws(() => withRunRoot(() => {
    ensureReleaseArtifacts(env, base, (_cmd, _args, opts) => {
      buildTemp = opts.env.TMPDIR;
      fs.writeFileSync(path.join(buildTemp, 'cc12345.o'), 'x');
    });
    runSelectedTests(['a.test.mjs'], { cwd: base, env, spawn: (_e, _a, opts) => { childTemp = opts.env.TMPDIR; return { status: 1 }; } });
    throw new Error('child failed');
  }, { env }), /child failed/);
  assert.notEqual(buildTemp, base, 'the build gets the run root, not the shared temp directory');
  assert.equal(path.dirname(buildTemp), base);
  assert.equal(path.dirname(childTemp), buildTemp, 'the child runs under the same root');
  assert.deepEqual(fs.readdirSync(base), [], 'the root and the compiler file in it are gone');
  assert.equal(env.TMPDIR, base, 'the caller env is restored');
  const fallback = { TMPDIR: path.join(base, 'does-not-exist') };
  withRunRoot((root) => assert.equal(path.dirname(root), path.resolve(os.tmpdir())), { env: fallback });
  fs.rmSync(base, { recursive: true, force: true });
});

test('a cargo build gets the account\'s own toolchain homes and, on Windows, its profile folders, only where the caller env has none', () => {
  const home = tempBase();
  fs.mkdirSync(path.join(home, '.cargo'));
  assert.deepEqual(cargoToolchainEnv({ PATH: 'p' }, { home, platform: 'linux' }), {}, 'off Windows the build keeps its own defaults');
  const added = cargoToolchainEnv({ PATH: 'p' }, { home, platform: 'win32' });
  assert.equal(added.CARGO_HOME, path.join(home, '.cargo'));
  assert.equal('RUSTUP_HOME' in added, false, 'a toolchain home that does not exist is not named');
  assert.equal('CARGO_HOME' in cargoToolchainEnv({ CARGO_HOME: '/mine' }, { home, platform: 'win32' }), false, 'the caller\'s value wins');
  if (process.platform === 'win32') {
    for (const name of ['USERPROFILE', 'HOMEDRIVE', 'HOMEPATH', 'APPDATA', 'LOCALAPPDATA', 'SystemRoot']) assert.ok(added[name], `${name} is given`);
    assert.deepEqual(Object.keys(cargoToolchainEnv({ userprofile: 'x', systemroot: 'y' }, { home, platform: 'win32' })).filter((name) => /^(USERPROFILE|SYSTEMROOT)$/i.test(name)), [], 'names compare without case');
  }
  fs.rmSync(home, { recursive: true, force: true });
});

test('runSelectedTests gives the suite a fixture root and removes it with whatever a killed file left in it', { skip: windowsGap('confinement') }, () => {
  const base = tempBase();
  let fixtureRoot;
  runSelectedTests(['a.test.mjs'], {
    cwd: base,
    env: { TMPDIR: base },
    spawn: (_exec, _argv, opts) => {
      fixtureRoot = opts.env.FGOS_TEST_FIXTURE_ROOT;
      fs.mkdirSync(path.join(fixtureRoot, 'left-by-a-killed-file'));
      return { status: 0 };
    },
  });
  assert.ok(fixtureRoot, 'the suite is told where to put its fixtures');
  assert.equal(fs.existsSync(fixtureRoot), false);
  fs.rmSync(base, { recursive: true, force: true });
});

// ─── .fgos Store Leak Guardrail Tests ─────────────────────────────────────────

// The leak check judges only the `.fgos` paths the witnessed test processes touched. These cases own
// that behavior: the classification of one touched path, then the runner end to end, with a real node
// child that loads the real witness, a writer the witness never saw, and a run with no witness at all.

/** Runs one real `node --test` file (the argv and env the runner builds) in `base` through the raw runner. */
function runRealTestFile(base, source, options = {}) {
  fs.writeFileSync(path.join(base, 'a.test.mjs'), source);
  const logs = [];
  const result = runSelectedTestsRaw([path.join(base, 'a.test.mjs')], {
    cwd: base,
    stdio: 'pipe',
    log: (msg) => logs.push(msg),
    spawn: (execPath, argv, opts) => spawnSync(execPath, argv, { ...opts, encoding: 'utf8' }),
    ...options,
  });
  return { result, logs: logs.join('\n') };
}

test('the dependency record the caller asked for may sit in .fgos; a file beside it is still a leak', () => {
  const base = tempBase();
  const tmp = path.join(fs.realpathSync(base), '.fgos', 'runtime', 'tmp');
  fs.mkdirSync(tmp, { recursive: true });
  const record = path.join(tmp, 'test-deps-1.jsonl');
  const run = (...files) => runRealTestFile(base, [
    "import fs from 'node:fs';",
    ...files.map((file) => `fs.appendFileSync(${JSON.stringify(file)}, '{}\\n');`),
  ].join('\n'), { env: { ...process.env, FGOS_TEST_DEP_RECORD_TO: record } });

  const recording = run(record);
  assert.equal(recording.result.status, 0, recording.logs);
  assert.equal(recording.result.fgosDiff.leaked, false);

  const beside = run(path.join(tmp, 'other.jsonl'));
  assert.equal(beside.result.status, 1, beside.logs);
  assert.deepEqual(beside.result.fgosDiff.added, [path.join('runtime', 'tmp', 'other.jsonl')]);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a touched .fgos path is added, modified or deleted only when it differs from its state at first touch, secrets and allowed paths aside', () => {
  const base = tempBase();
  const fgosDir = path.join(base, '.fgos');
  fs.mkdirSync(path.join(fgosDir, 'keep-dir'), { recursive: true });
  fs.writeFileSync(path.join(fgosDir, 'same.json'), 'one');
  fs.writeFileSync(path.join(fgosDir, 'grown.json'), 'one');
  fs.writeFileSync(path.join(fgosDir, 'secrets.env'), 'KEY=xyz');
  fs.writeFileSync(path.join(fgosDir, 'allowed.log'), 'ok');
  const sizeOf = (rel) => ({ exists: true, isDir: false, size: fs.statSync(path.join(fgosDir, rel)).size, mtimeMs: fs.statSync(path.join(fgosDir, rel)).mtimeMs });
  const touched = new Map([
    ['same.json', sizeOf('same.json')],
    ['grown.json', { ...sizeOf('grown.json'), size: 1 }], // was smaller at first touch
    ['new-run.json', { exists: false }], // created by the test and still there
    ['made-and-removed.json', { exists: false }], // created by the test and removed again
    ['gone.json', { exists: true, isDir: false, size: 3, mtimeMs: 1 }], // removed by the test
    ['keep-dir', { exists: true, isDir: true, size: 0, mtimeMs: 1 }], // a directory stays a directory
    ['secrets.env', { exists: false }], // secret file: never reported
    ['allowed.log', { exists: false }], // allowed path: never reported
  ]);
  fs.writeFileSync(path.join(fgosDir, 'new-run.json'), '{}');

  const diff = diffFgosWrites(touched, fgosDir, new Set(['allowed.log']));

  assert.equal(diff.leaked, true);
  assert.deepEqual(diff.added, ['new-run.json']);
  assert.deepEqual(diff.modified, ['grown.json']);
  assert.deepEqual(diff.deleted, ['gone.json']);
  assert.equal(SENSITIVE_FGOS_FILES.has('secrets.env'), true);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a dev door run directory under .fgos/runtime/dev-host is not a .fgos leak, while another new .fgos path still is', () => {
  const base = tempBase();
  const fgosDir = path.join(base, '.fgos');
  fs.mkdirSync(path.join(fgosDir, 'runtime', 'dev-host', 'run-AbC123'), { recursive: true });
  fs.writeFileSync(path.join(fgosDir, 'runtime', 'dev-host', 'run-AbC123', 'fgos'), 'bin');
  fs.writeFileSync(path.join(fgosDir, 'runtime', 'other.json'), '{}');
  const touched = new Map([
    ['runtime/dev-host/run-AbC123', { exists: false }],
    ['runtime/dev-host/run-AbC123/fgos', { exists: false }],
    ['runtime/other.json', { exists: false }],
  ]);
  const diff = diffFgosWrites(touched, fgosDir);
  assert.deepEqual(diff.added, ['runtime/other.json']);
  fs.rmSync(base, { recursive: true, force: true });
});

test('runSelectedTests passes cleanly with status 0 when no .fgos store leak occurs', () => {
  const base = tempBase();
  const fgosDir = path.join(base, '.fgos');
  fs.mkdirSync(fgosDir, { recursive: true });
  writeRawProjectConfig(base, '{"runner":{}}');

  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    spawn: () => ({ status: 0 }),
  });

  assert.equal(result.status, 0);
  assert.equal(result.fgosDiff.leaked, false);
  assert.deepEqual(result.fgosDiff.added, []);
  assert.deepEqual(result.fgosDiff.modified, []);
  assert.deepEqual(result.fgosDiff.deleted, []);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a file a test process leaves in .fgos fails the run and is named, wherever in .fgos it sits; one it writes and removes again passes', () => {
  const base = tempBase();
  const fgosDir = path.join(fs.realpathSync(base), '.fgos');
  fs.mkdirSync(path.join(fgosDir, 'runtime'), { recursive: true });
  fs.mkdirSync(path.join(fgosDir, 'observe', 'friction'), { recursive: true });
  const dir = JSON.stringify(fgosDir);

  const leaking = runRealTestFile(base, [
    "import fs from 'node:fs';",
    "import path from 'node:path';",
    `const fgos = ${dir};`,
    "fs.mkdirSync(path.join(fgos, 'runtime', 'x'), { recursive: true });",
    "fs.writeFileSync(path.join(fgos, 'runtime', 'x', 'leak.json'), '{}');",
    "fs.mkdirSync(path.join(fgos, 'other'), { recursive: true });",
    "fs.writeFileSync(path.join(fgos, 'other', 'leak.json'), '{}');",
    "fs.writeFileSync(path.join(fgos, 'observe', 'friction', 'leak.json'), '{}');",
    "fs.writeFileSync(path.join(fgos, 'secrets.env'), 'KEY=1');",
  ].join('\n'));

  assert.equal(leaking.result.status, 1, 'the suite fails when a test leaves a file in .fgos');
  assert.equal(leaking.result.fgosDiff.leaked, true);
  for (const rel of [path.join('runtime', 'x', 'leak.json'), path.join('other', 'leak.json'), path.join('observe', 'friction', 'leak.json')]) {
    assert.ok(leaking.result.fgosDiff.added.includes(rel), `${rel} is reported as added`);
    assert.match(leaking.logs, new RegExp(`\\+ \\.fgos/${rel.replace(/[.\\/]/g, '\\$&')}`));
  }
  assert.equal(leaking.result.fgosDiff.added.includes('secrets.env'), false, 'a secret file is never reported');
  assert.match(leaking.logs, /leaked unexpected files/);

  fs.rmSync(path.join(fgosDir, 'runtime', 'x'), { recursive: true, force: true });
  fs.rmSync(path.join(fgosDir, 'other'), { recursive: true, force: true });
  fs.rmSync(path.join(fgosDir, 'observe', 'friction', 'leak.json'), { force: true });
  fs.rmSync(path.join(fgosDir, 'secrets.env'), { force: true });

  const tidy = runRealTestFile(base, [
    "import fs from 'node:fs';",
    "import path from 'node:path';",
    `const file = path.join(${dir}, 'runtime', 'scratch.json');`,
    "fs.writeFileSync(file, '{}');",
    'fs.rmSync(file);',
  ].join('\n'));
  assert.equal(tidy.result.status, 0, tidy.logs);
  assert.equal(tidy.result.fgosDiff.leaked, false);

  fs.rmSync(base, { recursive: true, force: true });
});

test('a test process that removes a directory which existed in .fgos before the run fails the run and names it', () => {
  const base = tempBase();
  const fgosDir = path.join(fs.realpathSync(base), '.fgos');
  fs.mkdirSync(path.join(fgosDir, 'cache', 'sub'), { recursive: true });
  fs.writeFileSync(path.join(fgosDir, 'cache', 'sub', 'state.json'), '{}');

  const { result, logs } = runRealTestFile(base, [
    "import fs from 'node:fs';",
    "import path from 'node:path';",
    `fs.rmSync(path.join(${JSON.stringify(fgosDir)}, 'cache'), { recursive: true, force: true });`,
  ].join('\n'));

  assert.equal(result.status, 1, logs);
  assert.ok(result.fgosDiff.deleted.includes('cache'));
  assert.match(logs, /- \.fgos\/cache/);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a test process that removes the whole .fgos store fails the run', () => {
  const base = tempBase();
  const fgosDir = path.join(fs.realpathSync(base), '.fgos');
  fs.mkdirSync(path.join(fgosDir, 'runtime'), { recursive: true });

  const { result, logs } = runRealTestFile(base, [
    "import fs from 'node:fs';",
    `fs.rmSync(${JSON.stringify(fgosDir)}, { recursive: true, force: true });`,
  ].join('\n'));

  assert.equal(result.status, 1, logs);
  assert.deepEqual(result.fgosDiff.deleted, ['.']);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a directory tree a test process creates in .fgos and removes again passes, even when the tree was made with one recursive mkdir or named by mkdtemp', () => {
  const base = tempBase();
  const fgosDir = path.join(fs.realpathSync(base), '.fgos');
  fs.mkdirSync(fgosDir, { recursive: true });

  const { result, logs } = runRealTestFile(base, [
    "import fs from 'node:fs';",
    "import path from 'node:path';",
    `const fgos = ${JSON.stringify(fgosDir)};`,
    "fs.mkdirSync(path.join(fgos, 'a', 'b'), { recursive: true });",
    "fs.rmSync(path.join(fgos, 'a'), { recursive: true });",
    "const made = fs.mkdtempSync(path.join(fgos, 'run-'));",
    "fs.writeFileSync(path.join(made, 'f'), 'x');",
    "fs.rmSync(made, { recursive: true });",
  ].join('\n'));

  assert.equal(result.status, 0, logs);
  assert.equal(result.fgosDiff.leaked, false);
  fs.rmSync(base, { recursive: true, force: true });
});

test('an empty directory a test process leaves in .fgos passes, while a directory holding a file fails the run', () => {
  const base = tempBase();
  const fgosDir = path.join(fs.realpathSync(base), '.fgos');
  fs.mkdirSync(fgosDir, { recursive: true });
  const dir = JSON.stringify(fgosDir);

  const empty = runRealTestFile(base, [
    "import fs from 'node:fs';",
    "import path from 'node:path';",
    `fs.mkdirSync(path.join(${dir}, 'runtime', 'tmp'), { recursive: true });`,
  ].join('\n'));
  assert.equal(empty.result.status, 0, empty.logs);
  assert.equal(empty.result.fgosDiff.leaked, false);

  const holding = runRealTestFile(base, [
    "import fs from 'node:fs';",
    "import path from 'node:path';",
    `fs.mkdirSync(path.join(${dir}, 'fresh', 'inner'), { recursive: true });`,
    `fs.writeFileSync(path.join(${dir}, 'fresh', 'inner', 'f.json'), '{}');`,
  ].join('\n'));
  assert.equal(holding.result.status, 1, holding.logs);
  assert.ok(holding.result.fgosDiff.added.includes('fresh'), 'the added directory that holds a file is named');
  fs.rmSync(base, { recursive: true, force: true });
});

test('a path a test process was allowed to change in .fgos does not fail the run', () => {
  const base = tempBase();
  const fgosDir = path.join(fs.realpathSync(base), '.fgos');
  fs.mkdirSync(fgosDir, { recursive: true });

  const { result, logs } = runRealTestFile(base, [
    "import fs from 'node:fs';",
    "import path from 'node:path';",
    `fs.writeFileSync(path.join(${JSON.stringify(fgosDir)}, 'allowed.log'), 'ok');`,
  ].join('\n'), { allowedFgosMutations: new Set(['allowed.log']) });

  assert.equal(result.status, 0, logs);
  assert.equal(result.fgosDiff.leaked, false);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a runner that dies by a signal or leaves no case counts fails as a guard, naming no failing test', () => {
  const base = tempBase();
  fs.mkdirSync(path.join(base, '.fgos'), { recursive: true });
  const dies = [
    ['killed by a signal', () => ({ status: null, signal: 'SIGKILL' })],
    ['no case counts, red', (_exec, _argv, { env }) => { fs.rmSync(env.FGOS_TEST_CASE_COUNT_LOG, { force: true }); return { status: 1 }; }],
    ['no case counts, green', (_exec, _argv, { env }) => { fs.rmSync(env.FGOS_TEST_CASE_COUNT_LOG, { force: true }); return { status: 0 }; }],
  ];
  for (const [how, spawn] of dies) {
    const logs = [];
    const result = runSelectedTests(['a.test.mjs'], { cwd: base, spawn, log: (msg) => logs.push(msg) });
    assert.equal(result.status, 1, how);
    assert.ok(logs.includes('check failure without test names: run-tests guard'), `${how}: ${logs.join('\n')}`);
    // The process exits apart from "tests failed" (1), so no caller clears a guard by rerunning the named files.
    assert.equal(exitStatus(result), GUARD_FAILURE_EXIT, how);
  }
  assert.equal(exitStatus({ status: 1 }), 1, 'failing tests alone');
  assert.equal(exitStatus({ status: 0 }, 1), GUARD_FAILURE_EXIT, 'the suite report fails a run by no test file');
  fs.rmSync(base, { recursive: true, force: true });
});

test('a run whose test processes never load the .fgos write witness fails closed and names the witness', () => {
  const base = tempBase();
  fs.mkdirSync(path.join(base, '.fgos'), { recursive: true });
  const logs = [];

  const result = runSelectedTestsRaw(['a.test.mjs'], { cwd: base, spawn: () => ({ status: 0 }), log: (msg) => logs.push(msg) });

  assert.equal(result.status, 1);
  assert.equal(result.fgosDiff.leaked, true);
  assert.match(logs.join('\n'), /the \.fgos write witness did not load in the test processes/);
  assert.match(logs.join('\n'), /scripts\/lib\/fgos-write-witness\.mjs/);
  fs.rmSync(base, { recursive: true, force: true });
});

test('a write into any .fgos path by a process that is not one of the witnessed test processes does not fail the run', () => {
  const base = tempBase();
  const fgosDir = path.join(base, '.fgos');
  fs.mkdirSync(path.join(fgosDir, 'cache'), { recursive: true });
  fs.writeFileSync(path.join(fgosDir, 'cache', 'state.json'), '{}');

  // The fake spawn writes from the runner's own process: a live head, the watcher or the land, not a test.
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    spawn: () => {
      for (const dir of ['runtime/watcher', 'runtime/head-tickets', 'assignments/unit-run-1', 'locks', 'observe/friction', 'observe/records', 'logs', 'other']) {
        fs.mkdirSync(path.join(fgosDir, dir), { recursive: true });
        fs.writeFileSync(path.join(fgosDir, dir, 'live.json'), '{"tick":1}');
      }
      fs.writeFileSync(path.join(fgosDir, 'cache', 'state.json'), '{"refreshed":true}');
      return { status: 0 };
    },
  });

  assert.equal(result.status, 0);
  assert.equal(result.fgosDiff.leaked, false);
  assert.deepEqual(result.fgosDiff.added, []);
  assert.deepEqual(result.fgosDiff.modified, []);
  assert.deepEqual(result.fgosDiff.deleted, []);
  fs.rmSync(base, { recursive: true, force: true });
});

// --- Per-file time limit ----------------------------------------------------

test('parseEtime reads ps elapsed-time formats', () => {
  assert.equal(parseEtime('00:07'), 7000);
  assert.equal(parseEtime('12:34'), (12 * 60 + 34) * 1000);
  assert.equal(parseEtime('01:02:03'), ((1 * 60 + 2) * 60 + 3) * 1000);
  assert.equal(parseEtime('2-03:04:05'), (((2 * 24 + 3) * 60 + 4) * 60 + 5) * 1000);
  assert.ok(Number.isNaN(parseEtime('garbage')));
});

test('findOverdue picks only in-tree test-file processes past their own limit; treeOf lists children first', () => {
  const procs = parsePs([
    '  100     1    10:00 node run-tests.mjs',
    '  200   100    10:00 node --test test/a.test.mjs test/b.test.mjs',
    '  300   200    09:00 /usr/bin/node test/a.test.mjs',
    '  400   300    08:59 sleep 99999',
    '  500   200    00:05 /usr/bin/node test/b.test.mjs',
    '  600     1    99:00 /usr/bin/node test/a.test.mjs',
  ].join('\n'));
  const limits = { 'test/a.test.mjs': 60_000, 'test/b.test.mjs': 60_000 };
  const overdue = findOverdue(procs, 100, limits);
  assert.deepEqual(overdue.map((o) => [o.pid, o.file]), [[300, 'test/a.test.mjs']]);
  assert.deepEqual(treeOf(procs, 300), [400, 300]);
});

test('findOverdue reads a Windows command line, where the file path is quoted and written with backslashes', () => {
  const procs = parsePs([
    '100 4 10:0 "C:\\node\\node.exe" scripts\\run-tests.mjs',
    '200 100 10:0 "C:\\node\\node.exe" --test test\\a.test.mjs',
    '300 200 9:0 "C:\\node\\node.exe" "test\\a.test.mjs"',
    '500 200 0:5 "C:\\node\\node.exe" "test\\b.test.mjs"',
  ].join('\n'));
  const limits = { 'test\\a.test.mjs': 60_000, 'test\\b.test.mjs': 60_000 };
  assert.deepEqual(findOverdue(procs, 100, limits, true).map((o) => [o.pid, o.file]), [[300, 'test\\a.test.mjs']]);
});

test('findOverdue skips a process whose elapsed time is implausible for the run it belongs to', () => {
  // A ps race on a just-forked process can report a start time near the epoch,
  // which prints as an etime of hundreds of millions of days.
  const procs = parsePs([
    '  100     1    10:00 node run-tests.mjs',
    '  200   100    10:00 node --test test/a.test.mjs',
    '  300   200 441077234-00:18:40 /usr/bin/node test/a.test.mjs',
    '  310   200    09:00 /usr/bin/node test/b.test.mjs',
  ].join('\n'));
  const limits = { 'test/a.test.mjs': 600_000, 'test/b.test.mjs': 60_000 };
  assert.deepEqual(findOverdue(procs, 100, limits).map((o) => o.pid), [310]);
  // Without the root's own elapsed time the absolute ceiling still applies.
  const noRoot = parsePs('  300   100 441077234-00:18:40 /usr/bin/node test/a.test.mjs');
  assert.deepEqual(findOverdue(noRoot, 100, limits), []);
});

for (const pauseAfterKill of [false, true]) {
  test(pauseAfterKill
    ? 'timeout evidence survives the nested runner finishing while the watchdog is paused after killing a file'
    : 'a hung test file is killed with its whole process tree, named, and the rest of the suite still runs', { skip: pauseAfterKill && windowsGap('door-kill') }, async (t) => {
    const root = tmpFixtureRoot();
    const runnerPidFile = path.join(root, 'runner.pid');
    const grandchildPidFile = path.join(root, 'grandchild.pid');
    const okMarker = path.join(root, 'ok.ran');
    const acknowledged = path.join(root, 'parent-read');
    const killGapMarker = path.join(root, 'kill-gap');
    const supervisorPidFile = path.join(root, 'supervisor.pid');
    const supervisorExited = path.join(root, 'supervisor.exited');
    const env = { ...process.env };
    t.after(async () => {
      try {
        // Release the real supervisor even if an assertion or spawn failed.
        fs.writeFileSync(acknowledged, '1');
        for (const pidFile of [grandchildPidFile, runnerPidFile]) {
          if (!fs.existsSync(pidFile)) continue;
          const pid = Number(fs.readFileSync(pidFile, 'utf8'));
          if (Number.isInteger(pid) && pid > 0) {
            try { process.kill(pid, 'SIGKILL'); } catch (err) {
              if (err.code !== 'ESRCH') throw err;
            }
          }
        }
        if (fs.existsSync(supervisorPidFile)) {
          const deadline = Date.now() + 60_000;
          while (!fs.existsSync(supervisorExited) && Date.now() < deadline) await delay(10);
          if (!fs.existsSync(supervisorExited)) {
            const pid = Number(fs.readFileSync(supervisorPidFile, 'utf8'));
            try { process.kill(pid, 'SIGKILL'); } catch (err) {
              if (err.code !== 'ESRCH') throw err;
            }
            assert.fail('the watchdog must exit after the parent acknowledges its result');
          }
        }
      } finally {
        fs.rmSync(root, { recursive: true, force: true });
      }
    });
    if (pauseAfterKill) {
      // Hold the real SIGKILL boundary until runTests has read the journal.
      // No fake process table, source pin, or production-only testing seam:
      // the nested runner, supervisor, and detached child all run for real.
      const watchdogPath = fileURLToPath(new URL('../../scripts/lib/test-file-watchdog.mjs', import.meta.url));
      const doorUrl = new URL('../../scripts/lib/native-door.mjs', import.meta.url).href;
      const preload = write(root, 'pause-watchdog.mjs', `
import fs from 'node:fs';
if (process.argv[1] === ${JSON.stringify(watchdogPath)}) {
  fs.writeFileSync(${JSON.stringify(supervisorPidFile)}, String(process.pid));
  process.on('exit', () => fs.writeFileSync(${JSON.stringify(supervisorExited)}, '1'));
  const { nativeDoor } = await import(${JSON.stringify(doorUrl)});
  const facts = nativeDoor().process;
  const signal = facts.signalByIdentity;
  facts.signalByIdentity = function(record, name) {
    const isRunner = name === 'kill'
      && fs.existsSync(${JSON.stringify(runnerPidFile)})
      && record.pid === Number(fs.readFileSync(${JSON.stringify(runnerPidFile)}, 'utf8'));
    const result = signal.call(facts, record, name);
    if (isRunner) {
      fs.writeFileSync(${JSON.stringify(killGapMarker)}, '1');
      const deadline = Date.now() + 60_000;
      while (!fs.existsSync(${JSON.stringify(acknowledged)}) && Date.now() < deadline) {
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 10);
      }
      if (!fs.existsSync(${JSON.stringify(acknowledged)})) throw new Error('parent never acknowledged the journal read');
    }
    return result;
  };
}
`);
      env.NODE_OPTIONS = `${env.NODE_OPTIONS || ''} --import=${JSON.stringify(pathToFileURL(preload).href)}`.trim();
    }
    write(
      root,
      'a-hang.test.mjs',
      "import { test } from 'node:test';\nimport { spawn } from 'node:child_process';\nimport fs from 'node:fs';\n" +
        `fs.writeFileSync(${JSON.stringify(runnerPidFile)}, String(process.pid));\n` +
        "const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { detached: true, stdio: 'ignore' });\n" +
        `fs.writeFileSync(${JSON.stringify(grandchildPidFile)}, String(child.pid));\n` +
        "test('passes, then the process never exits', () => {});\nsetInterval(() => {}, 1000);\n",
    );
    write(
      root,
      'b-ok.test.mjs',
      `import { test } from 'node:test';\nimport fs from 'node:fs';\ntest('ok', () => fs.writeFileSync(${JSON.stringify(okMarker)}, '1'));\n`,
    );
    const logs = [];
    const started = Date.now();
    let nested;
    let invocation;
    let result;
    try {
      try {
        result = runTests({
          root,
          cwd: root,
          env,
          stdio: 'pipe',
          fileTimeoutMs: 2000,
          watchdogPollMs: 300,
          watchdog: true,
          spawn(execPath, argv, opts) {
            invocation = {
              execPath, argv, cwd: opts.cwd,
              env: Object.fromEntries(['NODE_TEST_CONTEXT', 'NODE_OPTIONS', 'UV_THREADPOOL_SIZE', 'TMPDIR', 'FGOS_HOST_BIN']
                .map((key) => [key, opts.env[key] ?? null])),
            };
            nested = spawnSync(execPath, argv, { ...opts, encoding: 'utf8' });
            return nested;
          },
          log: (m) => logs.push(m),
        });
      } finally {
        fs.writeFileSync(acknowledged, '1');
      }
      assert.equal(nested.error, undefined, 'the nested runner must spawn successfully');
      assert.equal(nested.signal, null, 'the nested runner itself must not be killed');
      assert.notEqual(result.status, 0);
      assert.ok(Date.now() - started < 60_000, 'a hung file must not hold the run');
      assert.deepEqual(result.timedOut.map((hit) => hit.file), ['a-hang.test.mjs']);
      assert.match(logs.join('\n'), /a-hang\.test\.mjs: timed out/);
      assert.ok(fs.existsSync(okMarker), 'the other file still ran');
      const grandchildPid = Number(fs.readFileSync(grandchildPidFile, 'utf8'));
      assert.throws(() => process.kill(grandchildPid, 0), { code: 'ESRCH' }, 'the detached grandchild was killed too');
      if (pauseAfterKill) assert.ok(fs.existsSync(killGapMarker), 'the post-kill scheduling gap was exercised');
      assert.equal(fs.existsSync(result.runTemp), false, 'the run temp dir was cleaned up');
    } catch (err) {
      t.diagnostic(JSON.stringify({
        node: process.version, platform: process.platform, parallelism: os.availableParallelism(),
        loadavg: os.loadavg(), freeMemory: os.freemem(), durationMs: Date.now() - started,
        invocation, status: nested?.status, signal: nested?.signal, pid: nested?.pid,
        error: nested?.error && { message: nested.error.message, code: nested.error.code, syscall: nested.error.syscall },
        timedOut: result?.timedOut, logs, otherFileRan: fs.existsSync(okMarker),
      }));
      t.diagnostic(`nested stdout:\n${nested?.stdout ?? '(not captured)'}`);
      t.diagnostic(`nested stderr:\n${nested?.stderr ?? '(not captured)'}`);
      throw err;
    }
  });
}

// --- identity guard: the checkout's own repository must keep its identity -------------------------

function identityRepo() {
  const base = tempBase();
  execFileSync('git', ['init', '-q'], { cwd: base });
  return base;
}

test('snapshotGitIdentity lists only user, author and committer keys of the repository config', () => {
  const base = identityRepo();
  execFileSync('git', ['config', 'user.name', 'Owner Name'], { cwd: base });
  execFileSync('git', ['config', 'core.editor', 'true'], { cwd: base });
  assert.deepEqual(snapshotGitIdentity(base), ['local: user.name Owner Name']);
  fs.rmSync(base, { recursive: true, force: true });
});

test('snapshotGitIdentity is empty outside a repository', () => {
  const base = tempBase();
  assert.deepEqual(snapshotGitIdentity(base), []);
  fs.rmSync(base, { recursive: true, force: true });
});

test('diffGitIdentity reports an added, removed and rewritten identity key', () => {
  const diff = diffGitIdentity(['local: user.name Owner', 'local: user.email a@b'], ['local: user.name Test', 'local: committer.name X']);
  assert.deepEqual(diff.added, ['local: committer.name X']);
  assert.deepEqual(diff.removed, ['local: user.email a@b']);
  assert.deepEqual(diff.changed, ['local: user.name Owner -> local: user.name Test']);
  assert.equal(diff.leaked, true);
  assert.equal(diffGitIdentity(['local: user.name Owner'], ['local: user.name Owner']).leaked, false);
});

test('runSelectedTests fails the run when a test file rewrites the checkout identity, and names the keys', () => {
  const base = identityRepo();
  execFileSync('git', ['config', 'user.name', 'Owner Name'], { cwd: base });
  const logs = [];
  const result = runSelectedTests(['a.test.mjs'], {
    cwd: base,
    log: (m) => logs.push(m),
    spawn: () => {
      execFileSync('git', ['config', 'user.name', 'Test'], { cwd: base });
      execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: base });
      return { status: 0 };
    },
  });
  assert.equal(result.status, 1, 'a suite that rewrote the identity must not pass');
  assert.equal(result.gitIdentityDiff.leaked, true);
  assert.match(logs.join('\n'), /changed the git identity/);
  assert.match(logs.join('\n'), /\+ local: user\.email test@example\.com/);
  assert.match(logs.join('\n'), /\* local: user\.name Owner Name -> local: user\.name Test/);
  fs.rmSync(base, { recursive: true, force: true });
});

test('runSelectedTests leaves the run green when the identity keys are untouched', () => {
  const base = identityRepo();
  execFileSync('git', ['config', 'user.name', 'Owner Name'], { cwd: base });
  const result = runSelectedTests(['a.test.mjs'], { cwd: base, spawn: () => ({ status: 0 }) });
  assert.equal(result.status, 0);
  assert.equal(result.gitIdentityDiff.leaked, false);
  fs.rmSync(base, { recursive: true, force: true });
});

// run-tests.mjs awaits `import('./test-proof-inventory.mjs')` at its top level to print the suite
// report. A module of that graph that imports run-tests.mjs back waits for the launcher's own
// evaluation, which waits for the report: the process then ends with exit 13 (unsettled top-level
// await) before any suite line. No other test starts the launcher as the main module, so the graph is
// what proves it.
function staticImportClosure(entry) {
  const seen = new Set();
  const visit = (file) => {
    if (seen.has(file)) return;
    seen.add(file);
    const source = fs.readFileSync(file, 'utf8');
    for (const match of source.matchAll(/^\s*(?:import|export)\b[^'"\n;]*?from\s*['"](\.{1,2}\/[^'"]+)['"]|^\s*import\s*['"](\.{1,2}\/[^'"]+)['"]/gm)) {
      visit(path.resolve(path.dirname(file), match[1] ?? match[2]));
    }
  };
  visit(entry);
  return seen;
}

test('the suite report module does not import the launcher back, or the launcher cannot print it', () => {
  const launcher = path.join(REPO_ROOT, 'scripts', 'run-tests.mjs');
  const report = staticImportClosure(path.join(REPO_ROOT, 'scripts', 'test-proof-inventory.mjs'));
  assert.equal(report.has(launcher), false, 'test-proof-inventory.mjs reaches run-tests.mjs through static imports');
  // The check sees a cycle when there is one: merge-test-shards.mjs imports the launcher directly.
  assert.equal(staticImportClosure(path.join(REPO_ROOT, 'scripts', 'merge-test-shards.mjs')).has(launcher), true);
});

for (const signal of ['SIGTERM', 'SIGINT', 'SIGHUP']) {
  test(`a gate killed by ${signal} still removes its own run dirs and stops the processes running in them, and leaves another live run's dirs alone`, { skip: windowsGap('signal-delivery') }, async (t) => {
    const root = tmpFixtureRoot();
    const dirsFile = path.join(root, 'dirs.json');
    const runnerPidFile = path.join(root, 'runner.pid');
    // A live run's dir that this gate does not own: it must survive.
    const neighbour = fs.mkdtempSync('/var/tmp/fgos-test-fixtures-');
    const alive = (pid) => { try { process.kill(pid, 0); return true; } catch { return false; } };
    let gatePid;
    t.after(() => {
      fs.rmSync(neighbour, { recursive: true, force: true });
      for (const file of [runnerPidFile]) {
        try { process.kill(Number(fs.readFileSync(file, 'utf8')), 'SIGKILL'); } catch { /* gone */ }
      }
      try { if (gatePid) process.kill(gatePid, 'SIGKILL'); } catch { /* gone */ }
      fs.rmSync(root, { recursive: true, force: true });
    });
    write(root, 'wait.test.mjs',
      "import { test } from 'node:test';\nimport fs from 'node:fs';\n" +
      `fs.writeFileSync(${JSON.stringify(runnerPidFile)}, String(process.pid));\n` +
      `fs.writeFileSync(${JSON.stringify(dirsFile)}, JSON.stringify([process.env.TMPDIR, process.env.FGOS_TEST_FIXTURE_ROOT]));\n` +
      "test('waits to be killed', () => new Promise(() => setInterval(() => {}, 1000)));\n");
    const scriptUrl = pathToFileURL(path.join(REPO_ROOT, 'scripts', 'run-tests.mjs')).href;
    const driver = write(root, 'gate.mjs',
      `import { runChosenTests } from ${JSON.stringify(scriptUrl)};\n` +
      `const r = runChosenTests([${JSON.stringify(path.join(root, 'wait.test.mjs'))}], { cwd: ${JSON.stringify(root)}, stdio: 'ignore', watchdogPollMs: 200, watchdog: true });\n` +
      'process.exit(r.status);\n');
    const gate = spawn(process.execPath, [driver], { stdio: 'ignore' });
    gatePid = gate.pid;
    const exited = new Promise((resolve) => gate.on('exit', (code, sig) => resolve({ code, sig })));
    const deadline = Date.now() + 60_000;
    while (!fs.existsSync(dirsFile) && Date.now() < deadline) await delay(50);
    assert.ok(fs.existsSync(dirsFile), 'the fixture test must start');
    const dirs = JSON.parse(fs.readFileSync(dirsFile, 'utf8'));
    const runnerPid = Number(fs.readFileSync(runnerPidFile, 'utf8'));
    for (const dir of dirs) assert.ok(fs.existsSync(dir), `${dir} exists while the gate runs`);

    gate.kill(signal);
    const { sig } = await exited;
    assert.equal(sig, signal, 'the gate dies by the signal it was sent, so its exit status stays truthful');

    const cleanupDeadline = Date.now() + 30_000;
    while ((dirs.some((dir) => fs.existsSync(dir)) || alive(runnerPid)) && Date.now() < cleanupDeadline) await delay(100);
    for (const dir of dirs) assert.equal(fs.existsSync(dir), false, `${dir} is removed after the gate was killed`);
    assert.equal(alive(runnerPid), false, 'the test run that was running in those dirs is stopped');
    assert.ok(fs.existsSync(neighbour), "another run's dir is untouched");
  });
}

test('a real run writes JUnit with the test file as the suite, a parent red after a green child, a failing suite hook and a file that stopped as a whole, and a failing todo names nothing', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'run-tests-junit-'));
  try {
    write(root, 'helpers/defines.mjs', "import { test } from 'node:test';\nexport const define = () => test('from a helper', () => {});\n");
    write(root, 'a.test.mjs', [
      "import { test, describe, it, after } from 'node:test';",
      "import { define } from './helpers/defines.mjs';",
      'define();',
      "test('parent <&\">', async (t) => { await t.test('child', () => {}); throw new Error('after the child'); });",
      "describe('suite', () => { after(() => { throw new Error('hook'); }); it('ok', () => {}); it.skip('off', () => {}); it.todo('later', () => { throw new Error('todo'); }); });",
      '',
    ].join('\n'));
    write(root, 'stops.test.mjs', "import { test } from 'node:test';\ntest('never reported', () => { process.exit(1); });\n");
    write(root, 'empty.test.mjs', "import 'node:test';\n");
    // Loop-declared cases of a file stopped halfway, by a signal and by a clean exit code, after a case was reported.
    const stopping = (first, stop) => [
      "import { test } from 'node:test';",
      `for (const n of [1, 2, 3]) test('case ' + n, async () => { await new Promise((done) => setTimeout(done, 500)); if (n === 1) { ${first} } if (n === 2) ${stop}; if (n === 3) throw new Error('never run'); });`,
      '',
    ].join('\n');
    write(root, 'killed.test.mjs', stopping("throw new Error('red');", "process.kill(process.pid, 'SIGKILL')"));
    write(root, 'quits.test.mjs', stopping('', 'process.exit(0)'));
    // Cases a helper declares, the file quitting before any of them has a result.
    write(root, 'helpers/loops.mjs', "import { test } from 'node:test';\nexport const loop = (body) => { for (const n of [1, 2]) test('looped ' + n, body); };\n");
    write(root, 'helped.test.mjs', "import { loop } from './helpers/loops.mjs';\nloop(async () => { await new Promise((done) => setTimeout(done, 500)); process.exit(0); });\n");
    const junit = path.join(root, 'junit.xml');
    const failed = path.join(root, 'failed.txt');
    const { status } = runTestsRaw({ root, cwd: root, stdio: 'ignore', log: () => {}, env: { ...process.env, FGOS_TEST_JUNIT_TO: junit, FGOS_TEST_FAILED_FILES_TO: failed } });
    assert.notEqual(status, 0);
    const xml = fs.readFileSync(junit, 'utf8');
    const cases = {};
    for (const [, file, name, rest] of xml.matchAll(/<testcase classname="([^"]*)" name="([^"]*)"(\/>|><\w+\/>)/g)) {
      (cases[file] ??= {})[name] = rest === '/>' ? 'passed' : /<(\w+)/.exec(rest)[1];
    }
    assert.deepEqual(cases, {
      'a.test.mjs': {
        'from a helper': 'passed',
        'parent &lt;&amp;&quot;&gt; child': 'passed',
        'parent &lt;&amp;&quot;&gt;': 'failure',
        'suite ok': 'passed',
        'suite off': 'skipped',
        'suite later': 'skipped',
        suite: 'failure',
      },
      'empty.test.mjs': { 'empty.test.mjs': 'skipped' },
      'stops.test.mjs': { 'stops.test.mjs': 'failure' },
      'killed.test.mjs': { 'case 1': 'failure', 'killed.test.mjs': 'failure' },
      'quits.test.mjs': { 'case 1': 'passed', 'quits.test.mjs': 'failure' },
      'helped.test.mjs': { 'helped.test.mjs': 'failure' },
    });
    assert.ok(xml.trimEnd().endsWith('</testsuites>'));
    const named = (file) => [...new Set(fs.readFileSync(file, 'utf8').trim().split('\n'))].sort();
    assert.deepEqual(named(failed), ['a.test.mjs', 'helped.test.mjs', 'killed.test.mjs', 'quits.test.mjs', 'stops.test.mjs'].map((file) => path.join(root, file)));

    // A file that quit before any event reached the runner is red too, on its own; files that never declare a case
    // with node:test are not.
    const quiet = path.join(root, 'quiet');
    write(quiet, 'quits.test.mjs', "import { test } from 'node:test';\nfor (const n of [1, 2]) test('case ' + n, () => { if (n === 1) process.exit(0); });\n");
    write(quiet, 'plain.test.mjs', "process.stdout.write('no node:test here');\n");
    write(quiet, 'mocks.test.mjs', "import { mock } from 'node:test';\nmock.fn()();\n");
    const alone = path.join(quiet, 'failed.txt');
    const run = runTestsRaw({ root: quiet, cwd: quiet, stdio: 'ignore', log: () => {}, env: { ...process.env, FGOS_TEST_FAILED_FILES_TO: alone } });
    assert.equal(run.status, 1);
    assert.deepEqual(named(alone), [path.join(quiet, 'quits.test.mjs')]);
    // The log says which files stopped, and that this red names no test.
    const reporter = pathToFileURL(path.join(REPO_ROOT, 'scripts/run-tests.mjs')).href;
    write(quiet, 'again.test.mjs', "import { test } from 'node:test';\nfor (const n of [1]) test('case ' + n, () => process.exit(0));\n");
    const logged = spawnSync(process.execPath, ['--test', `--test-reporter=${reporter}`, 'again.test.mjs', 'plain.test.mjs', 'quits.test.mjs'], { cwd: quiet, encoding: 'utf8', env: { PATH: process.env.PATH } });
    assert.equal(logged.status, 1, logged.stderr);
    const lines = logged.stdout.split('\n');
    const errors = lines.filter((line) => line.startsWith('run-tests: ERROR:'));
    assert.equal(errors.length, 1, logged.stdout);
    assert.match(errors[0], /again\.test\.mjs, quits\.test\.mjs.*`skip`/);
    assert.equal(lines.filter((line) => line.startsWith(UNNAMED_FAILURE_LINE)).length, 1, logged.stdout);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('a run asked for JUnit that leaves none is a guard red, a stale file is removed first, and no test process is handed the path', () => {
  const base = tempBase();
  fs.mkdirSync(path.join(base, '.fgos'), { recursive: true });
  const junit = write(base, 'junit.xml', '<testsuites></testsuites>\n');
  let childEnv;
  const logs = [];
  const result = runSelectedTests(['a.test.mjs'], { cwd: base, env: { ...process.env, FGOS_TEST_JUNIT_TO: junit }, log: (msg) => logs.push(msg), spawn: (_exec, _argv, { env }) => { childEnv = env; return { status: 0 }; } });
  assert.equal(fs.existsSync(junit), false);
  assert.equal(exitStatus(result), GUARD_FAILURE_EXIT);
  assert.ok(logs.some((line) => line.includes('wrote no JUnit file')), logs.join('\n'));
  assert.equal(childEnv.FGOS_TEST_JUNIT_TO, undefined, 'a run started by a test never writes over this run\'s report');
  assert.equal(buildTestEnv(childEnv).FGOS_RUNNER_JUNIT, undefined);
  fs.rmSync(base, { recursive: true, force: true });
});

test('on a terminal the reporter still prints each case and counts it', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'run-tests-tty-'));
  try {
    const counts = path.join(root, 'counts.json');
    const script = `process.stdout.isTTY = true;
const { default: reporter } = await import(${JSON.stringify(pathToFileURL(path.join(REPO_ROOT, 'scripts/run-tests.mjs')).href)});
async function* events() { yield { type: 'test:pass', data: { name: 'seen case', nesting: 0, file: '/x.test.mjs', testNumber: 1, details: { duration_ms: 1, type: 'test' } } }; }
for await (const chunk of reporter(events())) process.stdout.write(chunk);`;
    const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], { encoding: 'utf8', env: { PATH: process.env.PATH, FGOS_TEST_CASE_COUNT_LOG: counts }, timeout: 30_000 });
    assert.equal(run.status, 0, run.stderr);
    assert.match(run.stdout, /seen case/);
    assert.deepEqual(JSON.parse(fs.readFileSync(counts, 'utf8')), { '/x.test.mjs': 1 });
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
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

test('on a terminal the reporter still reads every event: the failing file is named, printed and counted', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-reporter-tty-'));
  try {
    const failed = path.join(dir, 'failed.txt');
    const counts = path.join(dir, 'counts.json');
    const script = `
      process.stdout.isTTY = true;
      const { default: reporter } = await import(${JSON.stringify(pathToFileURL(path.resolve('scripts/run-tests.mjs')).href)});
      const event = { type: 'test:fail', data: { name: 'fails', nesting: 0, testNumber: 1, file: 'bad.test.mjs', details: { duration_ms: 1, error: new Error('x') } } };
      for await (const chunk of reporter((async function* () { yield event; })())) process.stdout.write(chunk);
    `;
    const run = spawnSync(process.execPath, ['--input-type=module', '-e', script], {
      encoding: 'utf8', env: { PATH: process.env.PATH, FGOS_TEST_FAILED_FILES_TO: failed, FGOS_TEST_CASE_COUNT_LOG: counts },
    });
    assert.equal(run.status, 0, run.stderr);
    assert.match(run.stdout, /fails/);
    assert.equal(fs.readFileSync(failed, 'utf8').trim(), 'bad.test.mjs');
    assert.deepEqual(JSON.parse(fs.readFileSync(counts, 'utf8')), { 'bad.test.mjs': 1 });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
