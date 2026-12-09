import '../helpers/process-tmp-root.mjs';
import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { removeWorktree } from '../../src/runner/worktree.mjs';
import { activationFilePath } from '../../src/native/host-bin-path.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';
import { activateGitFixture } from '../helpers/git-fixture.mjs';
import { classifyMutant, classifyOneMutant, relatedFilesForRule, runNightlyMutations, runRelatedCaptured as realRunRelated, symlinkSharedDirs, headCheckouts, placeFreshCloneFence, mutationRunsParent, createMutationRunDir } from '../../scripts/test-select-mutate.mjs';

test('symlinkSharedDirs: symlinks node_modules always, target only when the repo root has one', () => {
  const repoRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'symlink-shared-repo-'));
  const worktreePath = fs.mkdtempSync(path.join(os.tmpdir(), 'symlink-shared-wt-'));
  fs.mkdirSync(path.join(repoRoot, 'node_modules'));
  try {
    // No `target` in the source repo root (Rust never built here): node_modules
    // still gets symlinked, target is silently skipped -- rust-host tests stay
    // red for their real reason (no binary), never crash the mutation run.
    symlinkSharedDirs(worktreePath, repoRoot);
    assert.equal(fs.existsSync(path.join(worktreePath, 'node_modules')), true);
    assert.equal(fs.lstatSync(path.join(worktreePath, 'node_modules')).isSymbolicLink(), true);
    assert.equal(fs.existsSync(path.join(worktreePath, 'target')), false);
  } finally {
    fs.rmSync(repoRoot, { recursive: true, force: true });
    fs.rmSync(worktreePath, { recursive: true, force: true });
  }
});

test('symlinkSharedDirs: symlinks target when the repo root has a built one, so rust-host tests find the real binary', () => {
  const repoRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'symlink-shared-repo-'));
  const worktreePath = fs.mkdtempSync(path.join(os.tmpdir(), 'symlink-shared-wt-'));
  fs.mkdirSync(path.join(repoRoot, 'node_modules'));
  fs.mkdirSync(path.join(repoRoot, 'target', 'release'), { recursive: true });
  fs.writeFileSync(path.join(repoRoot, 'target', 'release', 'fgctl'), 'fake-binary');
  try {
    symlinkSharedDirs(worktreePath, repoRoot);
    assert.equal(fs.lstatSync(path.join(worktreePath, 'target')).isSymbolicLink(), true);
    // The symlink genuinely resolves to the real, already-built binary.
    assert.equal(fs.readFileSync(path.join(worktreePath, 'target', 'release', 'fgctl'), 'utf8'), 'fake-binary');
  } finally {
    fs.rmSync(repoRoot, { recursive: true, force: true });
    fs.rmSync(worktreePath, { recursive: true, force: true });
  }
});

test('C2 Mutant Classifier Tests', async (t) => {
  await t.test('infra-error', () => {
    assert.equal(classifyMutant({ infraError: true }), 'infra-error');
  });
  await t.test('timeout', () => {
    assert.equal(classifyMutant({ timeout: true }), 'timeout');
  });
  await t.test('invalid-syntax', () => {
    assert.equal(classifyMutant({ syntaxError: true }), 'invalid-syntax');
  });
  await t.test('caught (related fails)', () => {
    assert.equal(classifyMutant({ relatedPassed: false }), 'caught');
  });
  await t.test('equivalent-or-missing-test (both pass)', () => {
    assert.equal(classifyMutant({ relatedPassed: true, fullPassed: true }), 'equivalent-or-missing-test');
  });
  await t.test('confirmed-miss (related passes, full fails)', () => {
    assert.equal(classifyMutant({ relatedPassed: true, fullPassed: false }), 'confirmed-miss');
  });
});

test('AC 5: Registry mutant metadata generator injects ruleHash and boundary', async (t) => {
  const crypto = await import('node:crypto');
  const { generateMutantPayload, generateMutantPayloads, computeRuleHash } = await import('../../scripts/test-select-mutate.mjs');
  const { mutants } = await import('../test-ownership-mutants.mjs');
  const { MANIFEST } = await import('../test-ownership.mjs');

  await t.test('computeRuleHash calculates sha256 of normalized rule and is invariant to status', () => {
    const sampleRule1 = { id: 'sample', status: 'shadow', pattern: 'src/sample.mjs', directTests: ['test/b.mjs', 'test/a.mjs'], boundaryTests: [] };
    const sampleRule2 = { pattern: 'src/sample.mjs', status: 'live', id: 'sample', boundaryTests: [], directTests: ['test/a.mjs', 'test/b.mjs'] };
    const hash1 = computeRuleHash(sampleRule1);
    const hash2 = computeRuleHash(sampleRule2);
    assert.equal(hash1, hash2, 'Hash must be identical regardless of status or key ordering');
    assert.match(hash1, /^[a-f0-9]{64}$/);
    assert.equal(computeRuleHash(null), null);
  });

  await t.test('generateMutantPayload rejects mutant lacking boundary and rule lacking boundary', () => {
    const mutantWithoutBoundary = {
      id: 'm-bad-1',
      ruleId: 'intake-classify',
      file: 'src/intake/classify.mjs',
      find: 'foo',
      replace: 'bar'
    };
    // intake-classify in MANIFEST has no boundary property, and mutant has no boundary -> must return null
    const payload = generateMutantPayload(mutantWithoutBoundary, MANIFEST);
    assert.equal(payload, null, 'Must reject mutant without boundary metadata instead of fabricating defaults');
  });

  await t.test('generateMutantPayload preserves explicit boundary when provided', () => {
    const rawMutant = {
      id: 'm-test-2',
      ruleId: 'intake-classify',
      file: 'src/intake/classify.mjs',
      boundary: 'custom-boundary-1',
      find: 'foo',
      replace: 'bar'
    };

    const payload = generateMutantPayload(rawMutant, MANIFEST);
    assert.ok(payload);
    assert.equal(payload.boundary, 'custom-boundary-1');
    assert.ok(payload.ruleHash);
    assert.match(payload.ruleHash, /^[a-f0-9]{64}$/);
  });

  await t.test('generateMutantPayloads successfully enriches all registry mutants with ruleHash and boundary', () => {
    const payloads = generateMutantPayloads(mutants, MANIFEST);
    assert.ok(payloads.length > 0);
    for (const p of payloads) {
      assert.ok(p.id, 'Mutant must have id');
      assert.ok(p.ruleHash, `Mutant ${p.id} must have ruleHash`);
      assert.match(p.ruleHash, /^[a-f0-9]{64}$/, `Mutant ${p.id} ruleHash must be sha256`);
      assert.ok(p.boundary, `Mutant ${p.id} must have boundary`);
      assert.notEqual(p.boundary.trim(), '');
    }
  });
});

// --- C2 classification rows against classifyOneMutant, via a fake runner --
// (the pure classifyMutant() switch above proves the 6 branches individually;
// these prove the surrounding baseline/mutate/run wiring actually reaches
// each branch correctly, without spawning a real worktree or test process.)

const createdDirs = [];
after(() => {
  for (const dir of createdDirs) fs.rmSync(dir, { recursive: true, force: true });
});

function tmpWorktree() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mutate-fake-'));
  createdDirs.push(dir);
  return dir;
}

function writeMutantFixture(worktreePath, relFile, content) {
  const full = path.join(worktreePath, relFile);
  fs.mkdirSync(path.dirname(full), { recursive: true });
  fs.writeFileSync(full, content);
}

test('classifyOneMutant: the 6 classification rows via a fake runner', async (t) => {
  const rule = { id: 'fake-rule', directTests: ['test/fake.test.mjs'], boundaryTests: [] };
  const mutant = { id: 'm-fake', ruleId: 'fake-rule', file: 'src/fake.mjs', find: 'ORIGINAL', replace: 'MUTATED' };

  function setup() {
    const worktreePath = tmpWorktree();
    writeMutantFixture(worktreePath, mutant.file, 'const x = "ORIGINAL";\n');
    return worktreePath;
  }

  await t.test('caught: baseline green, mutated related run red', () => {
    const worktreePath = setup();
    let call = 0;
    const runRelated = () => {
      call++;
      return call === 1 ? { status: 0, signal: null, stderr: '' } : { status: 1, signal: null, stderr: '' };
    };
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated });
    assert.equal(classification, 'caught');
  });

  const green = () => ({ status: 0, signal: null, stderr: '' });

  await t.test('equivalent-or-missing-test: baseline green, related green, full also green', () => {
    const worktreePath = setup();
    const runFull = () => ({ ran: true, failed: new Set() });
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated: green, runFull });
    assert.equal(classification, 'equivalent-or-missing-test');
  });

  await t.test('confirmed-miss: baseline green, related green, full has a NEW failure', () => {
    const worktreePath = setup();
    const runFull = () => ({ ran: true, failed: new Set(['already red', 'caught only by the full suite']) });
    const fullBaseline = () => new Set(['already red']);
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated: green, runFull, fullBaseline });
    assert.equal(classification, 'confirmed-miss');
  });

  await t.test('a full suite that is red only where the clean HEAD is already red is not a miss', () => {
    const worktreePath = setup();
    const runFull = () => ({ ran: true, failed: new Set(['rust binary not built']) });
    const fullBaseline = () => new Set(['rust binary not built']);
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated: green, runFull, fullBaseline });
    assert.equal(classification, 'equivalent-or-missing-test');
  });

  await t.test('infra-error when the full-suite baseline itself has no usable answer', () => {
    const worktreePath = setup();
    let fullRuns = 0;
    const runFull = () => { fullRuns++; return { ran: true, failed: new Set(['x']) }; };
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated: green, runFull, fullBaseline: () => null });
    assert.equal(classification, 'infra-error');
    assert.equal(fullRuns, 0, 'no mutated full run is spent once the baseline is known to be unusable');
  });

  await t.test('infra-error when the mutated full run produced no report (timeout/crash)', () => {
    const worktreePath = setup();
    const runFull = () => ({ ran: false, failed: new Set() });
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated: green, runFull });
    assert.equal(classification, 'infra-error');
  });

  await t.test('timeout: mutated related run killed by signal', () => {
    const worktreePath = setup();
    let call = 0;
    const runRelated = () => {
      call++;
      return call === 1 ? { status: 0, signal: null, stderr: '' } : { status: null, signal: 'SIGTERM', stderr: '' };
    };
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated });
    assert.equal(classification, 'timeout');
  });

  await t.test('invalid-syntax: mutated related run red with a SyntaxError in stderr', () => {
    const worktreePath = setup();
    let call = 0;
    const runRelated = () => {
      call++;
      return call === 1
        ? { status: 0, signal: null, stderr: '' }
        : { status: 1, signal: null, stderr: 'SyntaxError: Unexpected token' };
    };
    const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated });
    assert.equal(classification, 'invalid-syntax');
  });

  await t.test('infra-error: baseline (unmutated) related run is already red', () => {
    const worktreePath = setup();
    const runRelated = () => ({ status: 1, signal: null, stderr: '' });
    const { classification, reason } = classifyOneMutant({ mutant, rule, worktreePath, runRelated });
    assert.equal(classification, 'infra-error');
    assert.match(reason, /baseline/);
  });
});

test('classifyOneMutant: invalid when the rule has no related test files at all', () => {
  const worktreePath = tmpWorktree();
  const mutant = { id: 'm-empty', ruleId: 'no-tests-rule', file: 'src/fake.mjs', find: 'x', replace: 'y' };
  writeMutantFixture(worktreePath, mutant.file, 'x');
  const { classification, reason } = classifyOneMutant({
    mutant,
    rule: { id: 'no-tests-rule', directTests: [], boundaryTests: [] },
    worktreePath,
  });
  assert.equal(classification, 'invalid');
  assert.match(reason, /no related test files/);
});

test('classifyOneMutant: invalid when the mutant find string is not present in the target file', () => {
  const worktreePath = tmpWorktree();
  const rule = { id: 'fake-rule-2', directTests: ['test/fake.test.mjs'], boundaryTests: [] };
  const mutant = { id: 'm-nomatch', ruleId: 'fake-rule-2', file: 'src/fake.mjs', find: 'DOES_NOT_EXIST', replace: 'y' };
  writeMutantFixture(worktreePath, mutant.file, 'const x = "ORIGINAL";\n');
  const runRelated = () => ({ status: 0, signal: null, stderr: '' });
  const { classification } = classifyOneMutant({ mutant, rule, worktreePath, runRelated });
  assert.equal(classification, 'invalid');
});

test('runs from two worktrees with different cargo targets get distinct directories under one parent, outside both targets', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-mutate-target-'));
  try {
    const main = path.join(root, 'main');
    fs.mkdirSync(path.join(main, '.git'), { recursive: true });
    const worktree = (name) => {
      const dir = path.join(root, name);
      const gitDir = path.join(main, '.git', 'worktrees', name);
      fs.mkdirSync(dir, { recursive: true });
      fs.mkdirSync(gitDir, { recursive: true });
      fs.writeFileSync(path.join(dir, '.git'), `gitdir: ${gitDir}\n`);
      fs.writeFileSync(path.join(gitDir, 'commondir'), '../..\n');
      return dir;
    };
    const a = worktree('wt-a');
    const b = worktree('wt-b');
    const targetA = path.join(root, 'cargo-a');
    const targetB = path.join(root, 'cargo-b');
    const parent = mutationRunsParent({ CARGO_TARGET_DIR: targetA }, a);
    assert.equal(parent, mutationRunsParent({ CARGO_TARGET_DIR: targetB }, b), 'both worktrees resolve one parent');
    const dirA = createMutationRunDir({ CARGO_TARGET_DIR: targetA }, a);
    const dirB = createMutationRunDir({ CARGO_TARGET_DIR: targetB }, b);
    assert.notEqual(dirA, dirB, 'two runs never share a directory');
    for (const dir of [dirA, dirB]) {
      assert.equal(path.dirname(dir), parent);
      assert.ok(fs.statSync(dir).isDirectory());
      for (const targetDir of [targetA, targetB, path.join(a, 'target'), path.join(b, 'target')]) {
        assert.ok(!dir.startsWith(targetDir + path.sep), `${dir} must not sit inside ${targetDir}`);
      }
    }

    // A git dir that cannot hold the shared parent (here: `fgos` is a file) falls back to the tree's own target.
    const locked = path.join(root, 'locked');
    fs.mkdirSync(path.join(locked, '.git'), { recursive: true });
    fs.writeFileSync(path.join(locked, '.git', 'fgos'), '');
    assert.equal(mutationRunsParent({ CARGO_TARGET_DIR: targetA }, locked), path.join(targetA, 'mutation-runs'));
    assert.equal(mutationRunsParent({}, locked), path.join(locked, 'target', 'mutation-runs'));
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('runNightlyMutations builds in its own run directory and removes it at the end, also when the run throws', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-mutate-run-'));
  try {
    const env = { CARGO_TARGET_DIR: path.join(root, 'cargo') };
    // A stub layout whose git dir cannot hold the shared parent (`fgos` is a file), so the run falls back to the
    // tree's own target whatever repository the temp directory happens to sit in.
    const repoRoot = path.join(root, 'stub-repo');
    fs.mkdirSync(path.join(repoRoot, '.git'), { recursive: true });
    fs.writeFileSync(path.join(repoRoot, '.git', 'fgos'), '');
    const manifest = [{ id: 'fake-rule', pattern: 'src/fake.mjs', directTests: ['test/fake.test.mjs'], boundaryTests: [] }];
    const mutants = [{ id: 'm-a', ruleId: 'fake-rule', file: 'src/fake.mjs', boundary: 'b', find: 'ORIGINAL', replace: 'MUTATED' }];
    const seen = [];
    const run = () => runNightlyMutations({
      env, repoRoot, manifest, mutants, ledgerOut: path.join(root, 'ledger.json'),
      checkouts: {
        create: () => {
          const wt = fs.mkdtempSync(path.join(root, 'wt-'));
          fs.mkdirSync(path.join(wt, 'src'));
          fs.writeFileSync(path.join(wt, 'src/fake.mjs'), 'const x = "ORIGINAL";\n');
          return wt;
        },
        remove: () => {},
      },
      runRelated: (files, opts) => {
        fs.writeFileSync(path.join(opts.cargoTarget, 'artifact'), 'built');
        seen.push(opts.cargoTarget);
        return { status: 1, signal: null, stderr: '' };
      },
    });
    run();
    assert.equal(seen.length, 1);
    assert.equal(fs.existsSync(seen[0]), false, 'the run directory is removed after the run');
    assert.ok(seen[0].startsWith(env.CARGO_TARGET_DIR + path.sep), 'built under the resolved parent');

    // A failure at the checkout door (not classified as a mutant outcome) escapes the run.
    assert.throws(() => runNightlyMutations({
      env, repoRoot, manifest, mutants, ledgerOut: path.join(root, 'ledger.json'),
      checkouts: { create: () => { throw new Error('boom'); }, remove: () => {} },
    }), /boom/);
    assert.deepEqual(fs.readdirSync(path.join(env.CARGO_TARGET_DIR, 'mutation-runs')), [], 'no run directory is left after a run that threw');
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('relatedFilesForRule dedupes directTests + boundaryTests and returns [] for a missing rule', () => {
  assert.deepEqual(relatedFilesForRule(null), []);
  assert.deepEqual(
    relatedFilesForRule({ directTests: ['a.mjs', 'b.mjs'], boundaryTests: ['b.mjs', 'c.mjs'] }).sort(),
    ['a.mjs', 'b.mjs', 'c.mjs'],
  );
});

// --- Integration: a real mutant, real detached git worktree, real spawns --

test('integration: a real mutant (m-edit-1) is applied and classified inside a real detached git worktree', { skip: process.platform === 'win32' }, async (t) => {
  const { mutants } = await import('../test-ownership-mutants.mjs');
  const { MANIFEST } = await import('../test-ownership.mjs');
  const mutant = mutants.find((m) => m.id === 'm-edit-1');
  assert.ok(mutant, 'fixture mutant m-edit-1 must exist in the registry');
  const rule = MANIFEST.find((r) => r.id === mutant.ruleId);
  assert.ok(rule, 'rule for m-edit-1 must exist in the manifest');

  const repoRoot = process.cwd();
  // The checkout is registered in a shared clone, never in this repository: a run killed mid-test then
  // leaves a registration only in the clone, not one that blocks every later worktree add here.
  const clone = fs.mkdtempSync(path.join(os.tmpdir(), 'mutate-clone-'));
  t.after(() => fs.rmSync(clone, { recursive: true, force: true }));
  execFileSync('git', ['clone', '-q', '--shared', '--no-checkout', repoRoot, clone]);
  assert.equal(execFileSync('git', ['-C', clone, 'rev-parse', 'HEAD'], { encoding: 'utf8' }), execFileSync('git', ['-C', repoRoot, 'rev-parse', 'HEAD'], { encoding: 'utf8' }));
  // Removing a verify checkout refuses while its commit is on no local branch; a gate runs on a detached merge.
  execFileSync('git', ['-C', clone, 'branch', '-f', 'mutate-head', 'HEAD']);
  activateGitFixture(clone);
  const checkouts = headCheckouts(clone);
  let preserved = false;
  const worktreePath = checkouts.create();
  try {
    fs.symlinkSync(path.join(repoRoot, 'node_modules'), path.join(worktreePath, 'node_modules'), 'dir');
    // The related runs are real processes in a real worktree. The full-suite
    // step is stubbed: running `npm test` from inside `npm test` would recurse
    // into this very test; runFullSuite's own contract is covered by the
    // runNightlyMutations test above and exercised for real by the nightly job.
    // The rule's own file (direct/fgos-edit, about 14 s a run) is swapped for a
    // one-second file that imports the same module: this test proves the wiring,
    // and any real classification outcome is accepted below.
    let relatedRuns = 0;
    const requested = [];
    const cargoTarget = createMutationRunDir(process.env, repoRoot);
    t.after(() => fs.rmSync(cargoTarget, { recursive: true, force: true }));
    const runRelated = (files, opts) => {
      relatedRuns++;
      requested.push(...files.map((f) => path.relative(worktreePath, f)));
      return realRunRelated([path.join(worktreePath, 'test/state/work-size-rigor.test.mjs')], { ...opts, cargoTarget });
    };
    const { classification } = classifyOneMutant({
      mutant, rule, worktreePath, runRelated,
      runFull: () => ({ ran: true, failed: new Set() }),
    });
    assert.equal(relatedRuns, 2, 'baseline and mutated related runs both really executed');
    assert.deepEqual([...new Set(requested)], rule.directTests, 'the related runs ask for the rule\'s own files');
    // A real mutant against real code: any outcome other than 'invalid'/'infra-error'
    // proves the wire-up (baseline, mutation, related run) executed real processes.
    assert.ok(
      ['caught', 'confirmed-miss', 'equivalent-or-missing-test'].includes(classification),
      `expected a real classification outcome, got "${classification}"`,
    );
    assert.equal(fs.readFileSync(path.join(worktreePath, mutant.file), 'utf8'), fs.readFileSync(path.join(repoRoot, mutant.file), 'utf8'), 'the mutated file is restored after classification');
  } finally {
    checkouts.remove(worktreePath);
    preserved = fs.existsSync(worktreePath);
    if (preserved) removeWorktree(clone, worktreePath, { force: true });
  }
  assert.equal(preserved, false, 'the guarded removal took the restored checkout away');
});


test('runNightlyMutations: the full-suite baseline runs once on a clean HEAD and every surviving mutant is judged against it', () => {
  const manifest = [{ id: 'fake-rule', pattern: 'src/fake.mjs', directTests: ['test/fake.test.mjs'], boundaryTests: [] }];
  const fakeMutants = ['m-a', 'm-b'].map((id) => ({
    id, ruleId: 'fake-rule', file: 'src/fake.mjs', boundary: 'b', find: 'ORIGINAL', replace: 'MUTATED',
  }));
  const worktreesAdded = [];
  // Fake checkouts: each one materialises the one source file a mutant edits.
  const checkoutsRoot = tmpWorktree();
  const checkouts = {
    create: (label) => {
      const wt = fs.mkdtempSync(path.join(checkoutsRoot, `${label}-`));
      worktreesAdded.push(path.basename(wt));
      fs.mkdirSync(path.join(wt, 'src'), { recursive: true });
      fs.writeFileSync(path.join(wt, 'src/fake.mjs'), 'const x = "ORIGINAL";\n');
      return wt;
    },
    remove: () => {},
  };
  const fullRunDirs = [];
  const runFull = ({ cwd }) => {
    fullRunDirs.push(path.basename(cwd));
    // Clean HEAD already has one red test; m-b's worktree adds a new one.
    const mutated = fs.readFileSync(path.join(cwd, 'src/fake.mjs'), 'utf8').includes('MUTATED');
    const failed = new Set(['already red']);
    if (mutated && cwd.includes('mutant-m-b-')) failed.add('only the full suite sees this');
    return { ran: true, failed };
  };
  const ledgerOut = path.join(tmpWorktree(), 'ledger.json');
  const runRoot = tmpWorktree();
  const runRepo = path.join(runRoot, 'stub-repo');
  fs.mkdirSync(path.join(runRepo, '.git'), { recursive: true });
  fs.writeFileSync(path.join(runRepo, '.git', 'fgos'), '');
  const ledger = runNightlyMutations({
    env: { CARGO_TARGET_DIR: path.join(runRoot, 'cargo') }, repoRoot: runRepo,
    manifest, mutants: fakeMutants, ledgerOut, checkouts,
    runRelated: () => ({ status: 0, signal: null, stderr: '' }),
    runFull,
  });
  assert.deepEqual(ledger.map((l) => [l.id, l.classification]), [
    ['m-a', 'equivalent-or-missing-test'],
    ['m-b', 'confirmed-miss'],
  ]);
  assert.equal(worktreesAdded.filter((n) => n.startsWith('baseline-')).length, 1, 'one baseline worktree for the whole run');
  assert.equal(fullRunDirs.filter((n) => n.startsWith('baseline-')).length, 1, 'the baseline full suite runs exactly once');
  assert.equal(fullRunDirs.length, 3, 'baseline + one full run per surviving mutant');
});

test('placeFreshCloneFence: fences only a fresh main clone, never a linked worktree, a fenced checkout or an activated checkout', () => {
  const fence = (repo) => path.join(repo, '.fgos/locks/activation.lock');
  const freshClone = () => {
    const repo = fs.realpathSync(makeFixtureDir('fresh-clone-fence-'));
    execFileSync('git', ['init', '-q'], { cwd: repo });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: repo });
    execFileSync('git', ['config', 'user.name', 'Test'], { cwd: repo });
    execFileSync('git', ['commit', '-q', '--allow-empty', '-m', 'seed'], { cwd: repo });
    return repo;
  };

  const activated = freshClone();
  fs.mkdirSync(path.dirname(activationFilePath(activated)), { recursive: true });
  fs.writeFileSync(activationFilePath(activated), '{}');
  assert.equal(placeFreshCloneFence(activated), false);
  assert.equal(fs.existsSync(fence(activated)), false);

  const fenced = freshClone();
  fs.mkdirSync(fence(fenced), { recursive: true });
  assert.equal(placeFreshCloneFence(fenced), false);

  const main = freshClone();
  const linked = path.join(main, '..', `${path.basename(main)}-linked`);
  execFileSync('git', ['worktree', 'add', '-q', '--detach', linked], { cwd: main });
  assert.equal(placeFreshCloneFence(fs.realpathSync(linked)), false);
  assert.equal(fs.existsSync(fence(linked)), false);
  fs.rmSync(linked, { recursive: true, force: true });

  const fresh = freshClone();
  assert.equal(placeFreshCloneFence(fresh), true);
  assert.equal(fs.existsSync(fence(fresh)), true);
});
