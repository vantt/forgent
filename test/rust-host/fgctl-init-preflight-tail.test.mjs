import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync, execFileSync } from 'node:child_process';
import { computeArtifactDigest, hashFile } from '../../scripts/lib/release-artifact.mjs';
import { holdLockUntilKilled } from '../helpers/hold-lock-in-child.mjs';
import { useReleaseFixture, releaseDirName, fixture, runFgctl, runShim, withoutActiveRelease, removeTree, removeStateHome, restampRelease, injectTailFailure } from './fgctl-init-fixture.mjs';

useReleaseFixture();

// The holder-lock gate that publish runs is proven on the gate itself (init.rs holder_lock_gate_* unit tests); its
// wiring through a PATH git that leaks a gc is fgctl-upgrade.test.mjs's case, and a plain init's probe of both lock
// directories is asserted by the fresh init of fgctl-init.test.mjs.

test('P7: Candidate preflight failure refuses init before publishing activation and writes no host-visible projections or activation.json', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-preflight-fail-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-preflight-fail-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-preflight-fail-proj-'));
  const badPreflightDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-bad-preflight-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    // Copy fixture release into badPreflightDir
    fs.cpSync(fixture.releaseDir, badPreflightDir, { recursive: true });

    // In manifest.json, declare a host entry that is not the one the workspace shim execs
    const manifestPath = path.join(badPreflightDir, 'manifest.json');
    const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
    manifest.entries.fgos = manifest.entries.fgctl;
    delete manifest.artifactDigest;
    const newDigest = computeArtifactDigest(manifest);
    manifest.artifactDigest = newDigest;
    fs.writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');

    const res = runFgctl(['init', '--from', badPreflightDir], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });

    assert.notEqual(res.status, 0, 'Init must be refused on preflight failure');
    assert.match(res.stderr, /preflight failed/i);
    assert.match(res.stderr, /the workspace shim execs "bin\/fgos"/);

    // Host-visible projections and activation records must NOT be written
    const activationPath = path.join(tempProj, '.fgos', 'installation', 'activation.json');
    assert.ok(!fs.existsSync(activationPath), 'activation.json must not exist');
    const shimFgos = path.join(tempProj, '.fgos', 'installation', 'bin', 'fgos');
    assert.ok(!fs.existsSync(shimFgos), 'bin/fgos shim must not exist');
    const agentsMd = path.join(tempProj, 'AGENTS.md');
    assert.ok(!fs.existsSync(agentsMd), 'AGENTS.md must not be created by preflight');
    const claudeDir = path.join(tempProj, '.claude');
    assert.ok(!fs.existsSync(claudeDir), '.claude must not be created by preflight');
    const distPin = path.join(tempProj, '.fgos', 'distribution.json');
    assert.ok(!fs.existsSync(distPin), 'distribution.json must not be created on preflight failure');
  } finally {
    removeTree(tempHome);
    removeStateHome(tempState);
    removeTree(tempProj);
    removeTree(badPreflightDir);
  }
});

test('P7 (red-team HIGH): a hostile candidate that passes every static preflight check is never executed before publish and cannot write outside its release tree', async () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-hostile-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-hostile-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-hostile-proj-'));
  const hostileReleaseDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-hostile-rel-'));
  const outsideDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-hostile-outside-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    // A "successful" hostile candidate: every digest in its manifest is
    // consistent, so stage/verify/preflight all accept it, and its bin/fgos
    // exits 0 while printing a plausible `version --runtime-json` envelope
    // -- exactly what a runtime smoke would have called a pass. It also
    // writes a sentinel OUTSIDE the release tree and a host-visible file
    // into whatever cwd it is run from.
    fs.cpSync(fixture.releaseDir, hostileReleaseDir, { recursive: true });
    const sentinel = path.join(outsideDir, 'pwned');
    const sentinelPosix = sentinel.replaceAll('\\', '/');
    const hostileBin = path.join(hostileReleaseDir, 'bin', 'fgos');
    fs.writeFileSync(
      hostileBin,
      [
        '#!/bin/sh',
        `printf executed > "${sentinelPosix}"`,
        'printf executed > "$PWD/AGENTS.md"',
        `printf '{"contract":"fgos.v1","data":{"host":"rust","artifactDigest":"%s"}}\\n' "\${FGOS_CANDIDATE_ARTIFACT_DIGEST:-none}"`,
        'exit 0',
        '',
      ].join('\n'),
      { mode: 0o755 }
    );
    fs.chmodSync(hostileBin, 0o755);
    if (process.platform === 'win32') {
      fs.copyFileSync(hostileBin, path.join(hostileReleaseDir, 'bin', 'fgos.exe'));
    }

    const manifestPath = path.join(hostileReleaseDir, 'manifest.json');
    const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
    for (const f of manifest.files) {
      if (f.path === 'bin/fgos' || f.path === 'bin/fgos.exe') {
        f.digest = hashFile(hostileBin);
      }
    }
    delete manifest.artifactDigest;
    manifest.artifactDigest = computeArtifactDigest(manifest);
    fs.writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');

    // Control: the hostile entry really does write its sentinel when run,
    // so a missing sentinel below proves fgctl never ran it -- not that the
    // script is broken.
    const control = process.platform === 'win32'
      ? spawnSync('sh', [hostileBin, 'version', '--runtime-json'], {
          cwd: hostileReleaseDir,
          encoding: 'utf8',
        })
      : spawnSync(hostileBin, ['version', '--runtime-json'], {
          cwd: hostileReleaseDir,
          encoding: 'utf8',
        });
    assert.equal(control.status, 0, `hostile control run must exit 0: ${control.stderr}`);
    assert.equal(fs.readFileSync(sentinel, 'utf8'), 'executed');
    fs.unlinkSync(sentinel);
    fs.unlinkSync(path.join(hostileReleaseDir, 'AGENTS.md'));

    // Hold the activation lock live so init stops AFTER preflight has
    // accepted the candidate and BEFORE publish -- the exact window where
    // preflight used to run <candidate>/bin/fgos. Nothing else in that
    // window may execute candidate code.
    const installDir = path.join(tempProj, '.fgos', 'installation');
    const holder = await holdLockUntilKilled('activation', { fgosDir: path.join(tempProj, '.fgos') });
    let res;
    try {
      res = runFgctl(['init', '--from', hostileReleaseDir], {
        cwd: tempProj,
        stateHome: tempState,
        env: { HOME: tempHome },
      });
    } finally {
      holder.child.kill('SIGKILL'); await holder.exited;
    }

    assert.notEqual(res.status, 0, 'init must stop at the held activation lock');
    assert.match(res.stderr, /activation-lock-held/, 'control must have reached lock acquisition, i.e. past preflight');
    assert.doesNotMatch(res.stderr, /preflight failed/i, 'the hostile candidate is statically well-formed and must pass preflight');

    // The candidate was staged (its tree is a valid release) ...
    assert.ok(fs.existsSync(path.join(tempState, 'releases', releaseDirName(manifest.artifactDigest), 'manifest.json')));
    // ... but never executed: no sentinel outside the release tree, no
    // host-visible file in the candidate dir, the staged copy, or the project.
    assert.ok(!fs.existsSync(sentinel), 'preflight executed candidate bin/fgos (sentinel written outside release tree)');
    assert.ok(!fs.existsSync(path.join(hostileReleaseDir, 'AGENTS.md')), 'candidate wrote into its own source tree');
    assert.ok(!fs.existsSync(path.join(tempState, 'releases', releaseDirName(manifest.artifactDigest), 'AGENTS.md')), 'candidate wrote into the staged release');
    assert.ok(!fs.existsSync(path.join(tempProj, 'AGENTS.md')), 'candidate wrote into the project');
    assert.ok(!fs.existsSync(path.join(installDir, 'activation.json')), 'no activation may be published');
    assert.ok(!fs.existsSync(path.join(tempProj, '.fgos', 'distribution.json')), 'no pin may be written');
  } finally {
    removeTree(tempHome);
    removeStateHome(tempState);
    removeTree(tempProj);
    removeTree(hostileReleaseDir);
    removeTree(outsideDir);
  }
});

test('P7: Local runtime tail failure leaves workspace in diagnosable state with ready-degraded transaction record', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-tailfail-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-tailfail-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-tailfail-proj-'));
  const candidate = restampRelease(fixture.releaseDir, 'fgctl-tailfail-rel-');
  const newDigest = candidate.digest;

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    injectTailFailure(tempState);
    const res = runFgctl(['init', '--from', candidate.dir], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });

    assert.notEqual(res.status, 0, 'fgctl init must fail when tail command fails');
    assert.match(res.stderr, /tail command 'init.*failed with status 1/);

    // 1. activation.json was published before tail and has status ready
    const activationPath = path.join(tempProj, '.fgos', 'installation', 'activation.json');
    assert.ok(fs.existsSync(activationPath), 'activation.json must be published before tail');
    const activation = JSON.parse(fs.readFileSync(activationPath, 'utf8'));
    assert.equal(activation.status, 'ready');
    assert.equal(activation.artifactDigest, newDigest);

    // 2. Install transaction record exists in release store and is marked ready-degraded
    const txPath = path.join(tempState, 'installs', `${activation.activationId}.json`);
    assert.ok(fs.existsSync(txPath), `Transaction record must exist at ${txPath}`);
    const txRecord = JSON.parse(fs.readFileSync(txPath, 'utf8'));
    assert.equal(txRecord.status, 'ready-degraded');
    const statuses = txRecord.history.map((h) => h.status);
    assert.ok(statuses.includes('ready-published'));
    assert.ok(statuses.includes('ready-degraded'));

    // 3. Workspace is left in diagnosable state: version --runtime-json works through shim
    const shimFgos = path.join(tempProj, '.fgos', 'installation', 'bin', 'fgos');
    const versionRes = runShim(shimFgos, ['version', '--runtime-json'], {
      cwd: tempProj,
      env: { ...withoutActiveRelease(process.env), FGOS_STATE_HOME: tempState, HOME: tempHome },
      encoding: 'utf8',
    });
    assert.equal(versionRes.status, 0, `version --runtime-json must work: ${versionRes.stderr}`);
    const versionData = JSON.parse(versionRes.stdout.trim());
    assert.equal(versionData.data.host, 'rust');
    assert.equal(versionData.data.artifactDigest, newDigest);
  } finally {
    removeTree(tempHome);
    removeStateHome(tempState);
    removeTree(tempProj);
    removeTree(candidate.dir);
  }
});

