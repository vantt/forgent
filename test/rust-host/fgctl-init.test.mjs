import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync, spawn, execFileSync } from 'node:child_process';
import { REPO_ROOT, releaseOutputDir } from '../../scripts/build-rust-distribution.mjs';
import { releaseBinaryPath } from '../../src/setup/release-binary-path.mjs';
import { holdLock } from './fgctl-lock-holder.mjs';
import { activated, pinInitTimers, useReleaseFixture, FGCTL_BIN, fixture, releaseDirName, runFgctl, runShim, waitForProcess, withoutActiveRelease, removeStateHome } from './fgctl-init-fixture.mjs';

useReleaseFixture();

test('R11 & R1-R8, R10: fgctl init in a fresh git project publishes shims, root.json, activation.json, and passes preflight/tail', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-init-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-init-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-init-proj-'));

  try {
    // 1. Fresh git init project
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    // 2. Run fgctl init --from <Phase-09 tree>
    const res = runFgctl(['init', '--from', fixture.releaseDir], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });

    assert.equal(res.status, 0, `fgctl init must exit 0: stdout=${res.stdout}, stderr=${res.stderr}`);

    // 3. Shims exist and are executable
    const shimFgos = path.join(tempProj, '.fgos', 'installation', 'bin', 'fgos');
    const shimRunner = path.join(tempProj, '.fgos', 'installation', 'bin', 'fgos-runner');

    assert.ok(fs.existsSync(shimFgos), 'bin/fgos shim must exist');
    assert.ok(fs.existsSync(shimRunner), 'bin/fgos-runner shim must exist');

    if (process.platform !== 'win32') {
      const fgosStat = fs.statSync(shimFgos);
      const runnerStat = fs.statSync(shimRunner);
      assert.ok((fgosStat.mode & 0o111) !== 0, 'bin/fgos must have executable bit set');
      assert.ok((runnerStat.mode & 0o111) !== 0, 'bin/fgos-runner must have executable bit set');
    }

    // 4. root.json exists and contains required fields
    const rootJsonPath = path.join(tempProj, '.fgos', 'installation', 'root.json');
    assert.ok(fs.existsSync(rootJsonPath), 'root.json must exist');
    const rootJson = JSON.parse(fs.readFileSync(rootJsonPath, 'utf8'));
    assert.equal(rootJson.schemaVersion, 1);
    assert.equal(rootJson.repositoryRoot, fs.realpathSync.native ? fs.realpathSync.native(tempProj) : fs.realpathSync(tempProj));
    assert.equal(rootJson.machineReleaseStore, tempState);
    assert.equal(rootJson.workspaceId.length, 16);
    assert.equal(rootJson.workStateId, rootJson.workspaceId);

    // 5. activation.json exists and status is ready
    const activationPath = path.join(tempProj, '.fgos', 'installation', 'activation.json');
    assert.ok(fs.existsSync(activationPath), 'activation.json must exist');
    const activation = JSON.parse(fs.readFileSync(activationPath, 'utf8'));
    assert.equal(activation.status, 'ready');
    assert.equal(activation.schemaVersion, 1);
    assert.equal(activation.artifactDigest, fixture.digest);
    assert.equal(activation.workspaceId, rootJson.workspaceId);
    assert.equal(activation.workStateId, rootJson.workStateId);
    assert.equal(activation.previousArtifactDigest, null);
    assert.equal(activation.shimVersion, '1');
    assert.ok(activation.resolvedDependencies?.node, 'resolvedDependencies.node must be present');
    assert.equal(activation.activatedBy?.tool, 'fgctl');

    // 6. Tracked .fgos/distribution.json was created with pin shape (R3)
    const distPinPath = path.join(tempProj, '.fgos', 'distribution.json');
    assert.ok(fs.existsSync(distPinPath), 'distribution.json must be created when absent');
    const distPin = JSON.parse(fs.readFileSync(distPinPath, 'utf8'));
    assert.equal(distPin.schemaVersion, 1);
    assert.equal(distPin.projectRuntime?.policy, 'exact-digest');
    assert.equal(distPin.projectRuntime?.artifactDigest, fixture.digest);

    // 7. Install transaction record exists and is complete (R7/R8)
    const txPath = path.join(tempState, 'installs', `${activation.activationId}.json`);
    assert.ok(fs.existsSync(txPath), `transaction file must exist at ${txPath}`);
    const txRecord = JSON.parse(fs.readFileSync(txPath, 'utf8'));
    assert.equal(txRecord.status, res.notReady ? 'ready-degraded' : 'complete');
    assert.equal(txRecord.artifactDigest, fixture.digest);
    const statuses = txRecord.history.map((h) => h.status);
    assert.ok(statuses.includes('staging'));
    assert.ok(statuses.includes('verified'));
    assert.ok(statuses.includes('preparing'));
    assert.ok(statuses.includes('ready-published'));
    assert.ok(statuses.includes(res.notReady ? 'ready-degraded' : 'complete'));

    // 8. version --runtime-json through the shim reports R10 fields with host: "rust"
    const versionRes = runShim(shimFgos, ['version', '--runtime-json'], {
      cwd: tempProj,
      env: { ...withoutActiveRelease(process.env), FGOS_STATE_HOME: tempState, HOME: tempHome },
      encoding: 'utf8',
    });
    assert.equal(versionRes.status, 0, `version --runtime-json must exit 0: ${versionRes.stderr}`);
    const versionEnv = JSON.parse(versionRes.stdout.trim());
    assert.equal(versionEnv.contract, 'fgos.v1');
    assert.equal(versionEnv.data.host, 'rust');
    assert.equal(versionEnv.data.artifactDigest, activation.artifactDigest);
    assert.equal(path.normalize(versionEnv.data.projectRoot), path.normalize(fs.realpathSync.native(tempProj)));
    assert.equal(versionEnv.data.workspaceId, rootJson.workspaceId);
    assert.equal(versionEnv.data.workStateId, rootJson.workStateId);
    assert.equal(
      path.normalize(versionEnv.data.workHistoryRoot),
      path.normalize(path.join(fs.realpathSync.native(tempProj), '.fgos', 'local', 'work-state', rootJson.workStateId))
    );
    assert.equal(path.normalize(versionEnv.data.machineReleaseStore), path.normalize(tempState));
    assert.equal(versionEnv.data.schemaVersion, 1);
    assert.ok(versionEnv.data.components?.legacyNode, 'components.legacyNode must be present');
    assert.equal(versionEnv.data.components.legacyNode.entry, 'bin/fgos.mjs');

    // 9. ready --json through the shim matches node bin/fgos.mjs ready --json
    const shimReadyRes = runShim(shimFgos, ['ready', '--json'], {
      cwd: tempProj,
      env: { ...withoutActiveRelease(process.env), FGOS_STATE_HOME: tempState, HOME: tempHome },
      encoding: 'utf8',
    });
    assert.equal(shimReadyRes.status, 0, `shim ready --json must exit 0: ${shimReadyRes.stderr}`);

    // The checkout's own `node bin/fgos.mjs` is the npm channel: it ships no native addon, and Work reads the Event
    // Store through it, so it refuses by name and points at fgctl. Only the shim (the activated release) answers.
    const nodeReadyRes = spawnSync('node', [path.resolve(REPO_ROOT, 'bin/fgos.mjs'), 'ready', '--json'], {
      cwd: tempProj,
      env: { ...withoutActiveRelease(process.env), FGOS_STATE_HOME: tempState, HOME: tempHome },
      encoding: 'utf8',
    });
    assert.notEqual(nodeReadyRes.status, 0, 'a Work read through the addon-less npm channel must refuse');
    assert.match(nodeReadyRes.stderr, /git-addon-unavailable: addon not shipped on this channel: onboard this project with `fgctl init`/);
    assert.equal(JSON.parse(shimReadyRes.stdout.trim()).contract, 'fgos.v1');

    // 10. Re-running init at the same digest is idempotent (R9)
    const rerunRes = runFgctl(['init', '--from', fixture.releaseDir], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });
    assert.equal(rerunRes.status, 0, `idempotent re-run must exit 0: ${rerunRes.stderr}`);

    const activationAfterRerun = JSON.parse(fs.readFileSync(activationPath, 'utf8'));
    assert.equal(
      activationAfterRerun.activationId,
      activation.activationId,
      'activationId must remain unchanged on idempotent re-run'
    );
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

test('a leftover v1 .fgos/main-checkout.lock file is never read: init passes over it', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-v1file-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-v1file-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-v1file-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    const fgosDir = path.join(tempProj, '.fgos');
    fs.mkdirSync(fgosDir, { recursive: true });
    // A record naming a live process: the old reader refused on it.
    fs.writeFileSync(path.join(fgosDir, 'main-checkout.lock'), JSON.stringify({ pid: process.pid, ts: Date.now() }));

    const res = runFgctl(['init', '--from', fixture.releaseDir], { cwd: tempProj, stateHome: tempState, env: { HOME: tempHome } });
    assert.equal(res.status, 0, `init must not read the v1 file: ${res.stderr}`);
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

test('main checkout held through the kernel lock refuses init; once the Node holder dies it passes', async () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-v3lock-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-v3lock-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-v3lock-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    const fgosDir = path.join(tempProj, '.fgos');
    const holder = await holdLock('main-checkout', { fgosDir });
    try {
      const refused = runFgctl(['init', '--from', fixture.releaseDir], { cwd: tempProj, stateHome: tempState, env: { HOME: tempHome } });
      assert.notEqual(refused.status, 0, 'a Node holder of the main checkout must refuse fgctl init');
      assert.match(refused.stderr, /lock-held: main checkout is held \(kernel lock\)/);
      assert.ok(!fs.existsSync(path.join(fgosDir, 'installation')), 'a refused init creates no installation directory');
    } finally {
      await holder.kill();
    }

    const res = runFgctl(['init', '--from', fixture.releaseDir], { cwd: tempProj, stateHome: tempState, env: { HOME: tempHome } });
    assert.equal(res.status, 0, `init must pass once nobody holds the main checkout: ${res.stderr}`);
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

test('a tombstone directory at .fgos/main-checkout.lock has no effect on init', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-tomb-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-tomb-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-tomb-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    const tombstone = path.join(tempProj, '.fgos', 'main-checkout.lock');
    fs.mkdirSync(tombstone, { recursive: true });
    fs.writeFileSync(path.join(tombstone, 'TOMBSTONE'), 'moved to .fgos/locks/main-checkout.lock\n');

    const res = runFgctl(['init', '--from', fixture.releaseDir], { cwd: tempProj, stateHome: tempState, env: { HOME: tempHome } });
    assert.equal(res.status, 0, `init must pass over a tombstone: ${res.stderr}`);
    assert.ok(fs.statSync(tombstone).isDirectory(), 'init leaves the tombstone in place');
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

test('R1 & R11: Non-git directory refuses init with clear error and no .fgos/installation created', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-nongit-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-nongit-state-'));
  const tempNonGit = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-nongit-proj-'));

  try {
    // Deliberately no `git init`
    const res = runFgctl(['init', '--from', fixture.releaseDir], {
      cwd: tempNonGit,
      stateHome: tempState,
      env: { HOME: tempHome },
    });

    assert.notEqual(res.status, 0, 'fgctl init must fail outside git repo');
    assert.match(res.stderr, /not a git repository/i, 'stderr must report not a git repository');

    // Assert no .fgos/installation created
    assert.ok(
      !fs.existsSync(path.join(tempNonGit, '.fgos', 'installation')),
      'No .fgos/installation directory must be created outside git repo'
    );
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempNonGit, { recursive: true, force: true });
  }
});

test('R10: version --runtime-json outside activated workspace reports host: "dev-source" and null fields', () => {
  const fgosBin = releaseBinaryPath(releaseOutputDir(), 'fgos');
  const tempEmptyDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-devsource-'));

  try {
    const res = spawnSync(fgosBin, ['version', '--runtime-json'], {
      cwd: tempEmptyDir,
      encoding: 'utf8',
    });

    assert.equal(res.status, 0, `version --runtime-json must exit 0: ${res.stderr}`);
    const parsed = JSON.parse(res.stdout.trim());
    assert.equal(parsed.contract, 'fgos.v1');
    assert.equal(parsed.data.host, 'dev-source');
    assert.equal(parsed.data.projectRoot, null);
    assert.equal(parsed.data.workspaceId, null);
    assert.equal(parsed.data.workHistoryRoot, null);
    assert.equal(parsed.data.workStateId, null);
    assert.equal(parsed.data.machineReleaseStore, null);
    assert.equal(parsed.data.artifactDigest, null);
    assert.equal(parsed.data.releaseVersion, null);
    assert.equal(parsed.data.schemaVersion, null);
    assert.equal(parsed.data.stateSchemas, null);
    assert.equal(parsed.data.components, null);
  } finally {
    fs.rmSync(tempEmptyDir, { recursive: true, force: true });
  }
});

test('Item 1: Concurrent fgctl init invocations against pre-staged pinned workspace observe activation-lock refusal (exactly one winner)', async () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-conc-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-conc-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-conc-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    // Pre-stage fixture into release store
    const stageRes = runFgctl(['stage', '--from', fixture.releaseDir], { stateHome: tempState });
    assert.equal(stageRes.status, 0, `Pre-staging fixture must succeed: ${stageRes.stderr}`);

    // Pre-pin workspace to fixture.digest
    const fgosDir = path.join(tempProj, '.fgos');
    fs.mkdirSync(fgosDir, { recursive: true });
    const distPin = {
      schemaVersion: 1,
      projectRuntime: {
        policy: 'exact-digest',
        artifactDigest: fixture.digest,
        releaseVersion: '0.1.0',
        channel: null,
        allowPrerelease: false,
      },
    };
    fs.writeFileSync(path.join(fgosDir, 'distribution.json'), JSON.stringify(distPin, null, 2));

    // Fire several truly concurrent fgctl init processes. A narrow window
    // between activation.lock's create and its content becoming fully
    // visible only shows up probabilistically under real concurrency, not
    // via a fixed handful of processes -- push the count up to widen the
    // odds of catching a regression of that class here.
    const procCount = 24;
    pinInitTimers({ cwd: tempProj, home: tempHome });
    const procs = Array.from({ length: procCount }, () =>
      spawn(FGCTL_BIN, ['init'], {
        cwd: tempProj,
        env: { ...withoutActiveRelease(process.env), FGOS_STATE_HOME: tempState, HOME: tempHome },
        stdio: ['ignore', 'pipe', 'pipe'],
      })
    );

    const results = await Promise.all(procs.map(waitForProcess));
    const succeeded = results.filter(activated);
    const failed = results.filter((r) => !activated(r));

    assert.equal(succeeded.length, 1, 'Exactly one concurrent init must succeed');
    assert.equal(failed.length, procCount - 1, 'Every other concurrent init must fail');
    for (const r of failed) {
      assert.match(r.stderr, /activation-lock-held/, 'Failed invocation must report activation-lock-held');
    }

    // Exactly one completed install transaction record in store
    const installsDir = path.join(tempState, 'installs');
    assert.ok(fs.existsSync(installsDir), 'installs directory must exist');
    const txFiles = fs.readdirSync(installsDir).filter((f) => f.endsWith('.json'));
    assert.equal(txFiles.length, 1, 'Release store must contain exactly one completed install transaction');

    // activation.json exists; the old lock file path holds no file (a fence tombstone directory
    // placed by the init's own doctor fix is fine)
    assert.ok(fs.existsSync(path.join(tempProj, '.fgos', 'installation', 'activation.json')));
    const oldLock = path.join(tempProj, '.fgos', 'installation', 'activation.lock');
    assert.ok(!fs.existsSync(oldLock) || fs.statSync(oldLock).isDirectory());
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

test('Item 2: Pinned workspace reconciles with matching --from source when unstaged, and refuses mismatching --from without overriding pin', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-pin-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-pin-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-pin-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    const fgosDir = path.join(tempProj, '.fgos');
    fs.mkdirSync(fgosDir, { recursive: true });

    // Pinned to fixture.digest
    const distPin = {
      schemaVersion: 1,
      projectRuntime: {
        policy: 'exact-digest',
        artifactDigest: fixture.digest,
        releaseVersion: null, // digest-only legacy pin: no tag to download
        channel: null,
        allowPrerelease: false,
      },
    };
    const pinPath = path.join(fgosDir, 'distribution.json');
    fs.writeFileSync(pinPath, JSON.stringify(distPin, null, 2));

    // A: Pinned and unstaged, NO --from: refuses clearly naming pin is unstaged
    const resNoFrom = runFgctl(['init'], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });
    assert.notEqual(resNoFrom.status, 0);
    assert.match(resNoFrom.stderr, /pinned release .* is not staged .* and no --from source was provided/);
    assert.ok(!fs.existsSync(path.join(tempProj, '.fgos', 'installation')));

    // B: Pinned and unstaged, mismatching --from: refuses clearly with pin-mismatch and writes nothing
    const mismatchDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-mismatch-'));
    const dummyManifest = JSON.parse(fs.readFileSync(path.join(fixture.releaseDir, 'manifest.json'), 'utf8'));
    dummyManifest.artifactDigest = 'sha256:0000000000000000000000000000000000000000000000000000000000000000';
    fs.writeFileSync(path.join(mismatchDir, 'manifest.json'), JSON.stringify(dummyManifest, null, 2));

    const resMismatch = runFgctl(['init', '--from', mismatchDir], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });
    assert.notEqual(resMismatch.status, 0);
    assert.match(resMismatch.stderr, /pin-mismatch/);
    assert.match(resMismatch.stderr, new RegExp(fixture.digest));
    assert.ok(!fs.existsSync(path.join(tempProj, '.fgos', 'installation')), 'Must write nothing on pin mismatch');

    // Pin file in workspace was NOT overridden
    const pinAfter = JSON.parse(fs.readFileSync(pinPath, 'utf8'));
    assert.equal(pinAfter.projectRuntime.artifactDigest, fixture.digest, 'Tracked pin must not be modified');

    // C: Pinned and unstaged, matching --from: reconciles, stages, and activates successfully
    const resMatching = runFgctl(['init', '--from', fixture.releaseDir], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });
    assert.equal(resMatching.status, 0, `Matching --from must succeed: ${resMatching.stderr}`);
    assert.ok(fs.existsSync(path.join(tempProj, '.fgos', 'installation', 'activation.json')));

    fs.rmSync(mismatchDir, { recursive: true, force: true });
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

// The selection rules of --override-pin (staged only, a pin to override, a reason, a local source)
// are owned by the distribution crate's unit tests; this proves the binary wiring they cannot reach.
test('init --override-pin activates a staged release other than the pinned one, records the reason, leaves the pin byte-identical, and still refuses a tampered release', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-override-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-override-state-'));
  const tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-override-proj-'));
  const pinned = `sha256:${'0'.repeat(64)}`;
  const pinBytes = Buffer.from(`${JSON.stringify({
    schemaVersion: 1,
    projectRuntime: { policy: 'exact-digest', artifactDigest: pinned, releaseVersion: null, channel: null, allowPrerelease: false },
  }, null, 2)}\n`);
  const project = (name) => {
    const dir = path.join(tempRoot, name);
    fs.mkdirSync(path.join(dir, '.fgos'), { recursive: true });
    execFileSync('git', ['init'], { cwd: dir });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: dir });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: dir });
    fs.writeFileSync(path.join(dir, '.fgos', 'distribution.json'), pinBytes);
    return dir;
  };

  try {
    assert.equal(runFgctl(['stage', '--from', fixture.releaseDir], { stateHome: tempState }).status, 0);
    const staged = path.join(tempState, 'releases', releaseDirName(fixture.digest));
    const opts = (cwd) => ({ cwd, stateHome: tempState, env: { HOME: tempHome } });

    // Without the flag the pin still wins.
    const proj = project('recovered');
    const plain = runFgctl(['init', '--from', staged], opts(proj));
    assert.notEqual(plain.status, 0);
    assert.match(plain.stderr, /pin-mismatch/);

    const res = runFgctl(['init', '--from', staged, '--override-pin', 'wipe recovery'], opts(proj));
    assert.equal(res.status, 0, `override init must succeed: ${res.stderr}`);
    assert.match(res.stderr, new RegExp(`pin overridden: .*pins ${pinned}; activating staged release ${fixture.digest} \\(reason: wipe recovery\\)`));
    const activation = JSON.parse(fs.readFileSync(path.join(proj, '.fgos', 'installation', 'activation.json'), 'utf8'));
    assert.equal(activation.status, 'ready');
    assert.equal(activation.artifactDigest, fixture.digest);
    assert.equal(activation.pinOverrideReason, 'wipe recovery');
    assert.equal(activation.pinSnapshot.projectRuntime.artifactDigest, pinned);
    assert.ok(fs.readFileSync(path.join(proj, '.fgos', 'distribution.json')).equals(pinBytes), 'the pin file must stay byte-identical');

    // Every check a plain init runs still applies: a staged release whose bytes no longer match
    // its manifest is refused before anything is written.
    const manifest = JSON.parse(fs.readFileSync(path.join(staged, 'manifest.json'), 'utf8'));
    const victim = path.join(staged, manifest.files.find((f) => f.kind === 'file' && f.path !== 'bin/fgos').path);
    fs.chmodSync(victim, 0o644);
    fs.appendFileSync(victim, 'tampered');
    const other = project('tampered');
    const refused = runFgctl(['init', '--from', staged, '--override-pin', 'wipe recovery'], opts(other));
    assert.notEqual(refused.status, 0);
    assert.match(refused.stderr, /preflight failed/);
    assert.ok(!fs.existsSync(path.join(other, '.fgos', 'installation')), 'a refused override writes no activation');
    assert.ok(fs.readFileSync(path.join(other, '.fgos', 'distribution.json')).equals(pinBytes));
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempRoot, { recursive: true, force: true });
  }
});

test('a fresh clone of a project already on fgOS activates the staged release with fgctl init --from <release> alone', () => {
  const tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-clone-'));
  const origin = path.join(tempRoot, 'origin');
  const clone = path.join(tempRoot, 'clone');
  const gitIn = (cwd, ...args) => execFileSync('git', args, { cwd, encoding: 'utf8' });
  try {
    fs.mkdirSync(origin);
    gitIn(origin, 'init');
    gitIn(origin, 'config', 'user.name', 'Test User');
    gitIn(origin, 'config', 'user.email', 'test@example.com');
    // A state root is owner-only, as a real one is; the driver refuses a group- or world-writable one, so the
    // directory must not depend on the umask of whoever runs the suite.
    const originState = path.join(tempRoot, 'origin-state');
    fs.mkdirSync(originState, { mode: 0o700 });
    fs.chmodSync(originState, 0o700);
    const first = runFgctl(['init', '--from', fixture.releaseDir], {
      cwd: origin,
      stateHome: originState,
      env: { HOME: path.join(tempRoot, 'origin-home') },
    });
    assert.equal(first.status, 0, `init of the origin project must succeed: ${first.stderr}`);
    // What the project shares with a clone is what git tracks; the machine-local state stays behind. A real fgOS
    // project carries these ignore entries; init writing them itself is a separate gap, so the test supplies them.
    fs.writeFileSync(
      path.join(origin, '.gitignore'),
      [
        '.fgos/cache/',
        '.fgos/observe/records/',
        '.fgos/logs/',
        '.fgos/runtime/',
        '.fgos/assignments/',
        '.fgos/coordination/',
        '.fgos/dispatch-runs/',
        '.fgos/workflow-runs/',
        '.fgos/sessions.json',
        '.fgos/gateway.json',
        '.fgos/*.lock',
        '.fgos/*.token',
        '.fgos/locks/',
        '.fgos/installation/',
        '.fgos/secrets.local.env',
        '',
      ].join('\n'),
    );
    gitIn(origin, 'add', '-A');
    gitIn(origin, 'commit', '-m', 'project on fgOS', '--no-gpg-sign');
    gitIn(tempRoot, 'clone', origin, clone);
    gitIn(clone, 'config', 'user.name', 'Test User');
    gitIn(clone, 'config', 'user.email', 'test@example.com');
    assert.ok(!fs.existsSync(path.join(clone, '.fgos', 'installation', 'activation.json')), 'a clone starts without an activation');

    const cloneState = path.join(tempRoot, 'clone-state');
    const cloneHome = path.join(tempRoot, 'clone-home');
    fs.mkdirSync(cloneHome);
    fs.mkdirSync(cloneState, { mode: 0o700 });
    fs.chmodSync(cloneState, 0o700);
    const init =runFgctl(['init', '--from', fixture.releaseDir], { cwd: clone, stateHome: cloneState, env: { HOME: cloneHome } });
    assert.equal(init.status, 0, `fgctl init in the clone must succeed: ${init.stderr}`);

    assert.ok(fs.existsSync(path.join(clone, '.fgos', 'installation', 'bin', 'fgos')), 'init installs the shim in the clone');
    const activation = JSON.parse(fs.readFileSync(path.join(clone, '.fgos', 'installation', 'activation.json'), 'utf8'));
    assert.equal(activation.status, 'ready');
    assert.equal(activation.artifactDigest, fixture.digest);
  } finally {
    removeStateHome(tempRoot);
  }
});
