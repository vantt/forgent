import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { holdLockUntilKilled } from '../helpers/hold-lock-in-child.mjs';
import { useReleaseFixture, releaseDirName, fixture, runFgctl, removeStateHome } from './fgctl-init-fixture.mjs';

useReleaseFixture();

test('Item 5: Staged release whose manifest.json digest mismatches pin is refused', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-l7-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-l7-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-l7-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    // Pre-stage fixture into release store
    const stageRes = runFgctl(['stage', '--from', fixture.releaseDir], { stateHome: tempState });
    assert.equal(stageRes.status, 0);

    // Tamper with manifest in staged release dir
    const stagedManifestPath = path.join(tempState, 'releases', releaseDirName(fixture.digest), 'manifest.json');
    const manifest = JSON.parse(fs.readFileSync(stagedManifestPath, 'utf8'));
    manifest.artifactDigest = 'sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff';
    fs.writeFileSync(stagedManifestPath, JSON.stringify(manifest, null, 2));

    // Pin workspace to fixture.digest (no --from provided)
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

    // fgctl init without --from must detect the tampered manifest and refuse clearly
    const res = runFgctl(['init'], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });
    assert.notEqual(res.status, 0);
    assert.match(res.stderr, /manifest digest mismatch/);
    assert.ok(!fs.existsSync(path.join(tempProj, '.fgos', 'installation')));
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

test('Item 5 (widened): a tampered staged release is refused on the pin+matching --from NoOp arm too, not just the pin-only arm', () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-l7-noop-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-l7-noop-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-l7-noop-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    // Pre-stage fixture, then tamper with the staged copy's manifest so
    // releases/<fixture.digest>/manifest.json declares a different digest --
    // stage_release's own NoOp path (dir already exists) never re-verifies,
    // so only init's own post-match digest assertion can catch this.
    const stageRes = runFgctl(['stage', '--from', fixture.releaseDir], { stateHome: tempState });
    assert.equal(stageRes.status, 0);
    const stagedManifestPath = path.join(tempState, 'releases', releaseDirName(fixture.digest), 'manifest.json');
    const manifest = JSON.parse(fs.readFileSync(stagedManifestPath, 'utf8'));
    manifest.artifactDigest = 'sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee';
    fs.writeFileSync(stagedManifestPath, JSON.stringify(manifest, null, 2));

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

    // Pin + matching --from source (resolves to fixture.digest, matches the
    // pin) -> stage_release takes the NoOp path since releases/<digest>/
    // already exists -- the tampered on-disk manifest must still be caught.
    const res = runFgctl(['init', '--from', fixture.releaseDir], {
      cwd: tempProj,
      stateHome: tempState,
      env: { HOME: tempHome },
    });
    assert.notEqual(res.status, 0, 'Tampered staged release must be refused even via the --from NoOp arm');
    assert.match(res.stderr, /manifest digest mismatch/);
    assert.ok(!fs.existsSync(path.join(tempProj, '.fgos', 'installation')));
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});

// The one wiring proof of the activation lock and the publish around it; the lock's own exclusion and its
// no-reclaim-window release are proven on the guard in activation_lock_multiprocess.rs.
test('a live activation holder refuses init and changes nothing under installation/; once it is killed the next init takes the lock at once, cleans every stale activation.json.tmp.* file and publishes a whole activation.json', async () => {
  const tempHome = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-lockreclaim-home-'));
  const tempState = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-lockreclaim-state-'));
  const tempProj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-lockreclaim-proj-'));

  try {
    execFileSync('git', ['init'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: tempProj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: tempProj });

    const fgosDir = path.join(tempProj, '.fgos');
    const installDir = path.join(fgosDir, 'installation');
    fs.mkdirSync(installDir, { recursive: true });
    // Publish tmp files left by processes SIGKILLed between lock-acquire and rename, or by any other interrupted run.
    const staleTmp = [
      ['activation.json.tmp.act_deadbeef12345678', '{"partial": true}'],
      ['activation.json.tmp.act_0000111122223333', '{"corrupt": true}'],
      ['activation.json.tmp.orphaned999', '{"status": "partial-junk"}'],
    ].map(([name, body]) => {
      const file = path.join(installDir, name);
      fs.writeFileSync(file, body);
      return file;
    });

    const holder = await holdLockUntilKilled('activation', { fgosDir });
    try {
      const refused = runFgctl(['init', '--from', fixture.releaseDir], { cwd: tempProj, stateHome: tempState, env: { HOME: tempHome } });
      assert.notEqual(refused.status, 0, 'a live holder must refuse init');
      assert.match(refused.stderr, /activation-lock-held/);
      assert.ok(!fs.existsSync(path.join(installDir, 'activation.json')), 'a refused init publishes nothing');
      for (const file of staleTmp) assert.ok(fs.existsSync(file), `a refused init leaves ${path.basename(file)} alone`);
    } finally {
      holder.child.kill('SIGKILL'); await holder.exited;
    }

    const res = runFgctl(['init', '--from', fixture.releaseDir], { cwd: tempProj, stateHome: tempState, env: { HOME: tempHome } });
    assert.equal(res.status, 0, `init must take the lock right after the holder died: ${res.stderr}`);
    for (const file of staleTmp) assert.ok(!fs.existsSync(file), `stale ${path.basename(file)} must be cleaned up`);
    assert.deepEqual(fs.readdirSync(installDir).filter((f) => f.startsWith('activation.json.tmp.')), [], 'no tmp files remain');

    // activation.json is published whole: present and fully parseable.
    const activation = JSON.parse(fs.readFileSync(path.join(installDir, 'activation.json'), 'utf8'));
    assert.equal(activation.status, 'ready');
    assert.equal(activation.schemaVersion, 1);
    assert.equal(activation.artifactDigest, fixture.digest);
  } finally {
    fs.rmSync(tempHome, { recursive: true, force: true });
    removeStateHome(tempState);
    fs.rmSync(tempProj, { recursive: true, force: true });
  }
});
