// Activation and the store's form, with real staged releases. The release that reads the database is this checkout's
// tree under a manifest that says so; the one that does not is the same tree as built. Activating the first converts
// the clone's store, activation refuses a release that could not read it, and the way back gives the files back.
import { waitForSealChildrenOf } from '../helpers/process-tmp-root.mjs';
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

import {
  fixture,
  restampRelease,
  removeStateHome,
  removeTree,
  runFgctl,
  runShim,
  useReleaseFixture,
  withoutActiveRelease,
} from './fgctl-init-fixture.mjs';

useReleaseFixture();

let capable = null;
before(() => {
  capable = restampRelease(fixture.releaseDir, 'fgctl-store-capable-', (manifest) => {
    manifest.capabilities = [...(manifest.capabilities ?? []), 'store-database'];
  });
});
after(() => {
  if (capable) removeTree(capable.dir);
});

// A workspace of its own, not a copy of a shared one: a copied clone is a renumbered clone to Git's journal.
let root = null;
after(() => {
  if (root) removeStateHome(root);
});
function initializedWorkspace() {
  root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-store-conversion-'));
  const [proj, state, home, origin] = ['proj', 'state', 'home', 'origin.git'].map((name) => path.join(root, name));
  fs.mkdirSync(proj);
  fs.mkdirSync(state, { mode: 0o700 });
  fs.mkdirSync(home);
  const git = (args) => execFileSync('git', args, { cwd: proj });
  git(['init', '-q']);
  git(['config', 'user.name', 'Test User']);
  git(['config', 'user.email', 'test@example.com']);
  git(['init', '--bare', '-q', origin]);
  git(['remote', 'add', 'origin', origin]);
  git(['commit', '--allow-empty', '-qm', 'start']);
  const res = runFgctl(['init', '--from', fixture.releaseDir], { cwd: proj, stateHome: state, env: { HOME: home } });
  assert.equal(res.status, 0, res.stderr);
  return { proj, state, home };
}

test('activating a release that reads the database converts the clone, and the way back returns it', () => {
  const { proj, state, home } = initializedWorkspace();
  const env = { ...withoutActiveRelease(process.env), FGOS_STATE_HOME: state, HOME: home };
  const fgos = (args, input) =>
    runShim(path.join(proj, '.fgos', 'installation', 'bin', 'fgos'), args, { cwd: proj, env, encoding: 'utf8', input });
  const fgctl = (args) => {
    waitForSealChildrenOf(path.dirname(proj));
    return runFgctl(args, { cwd: proj, stateHome: state, env: { HOME: home } });
  };
  const storeDir = path.join(proj, '.git', 'fgos', 'events');
  const form = () => JSON.parse(fs.readFileSync(path.join(storeDir, 'store.json'), 'utf8')).v;
  const active = () =>
    JSON.parse(fs.readFileSync(path.join(proj, '.fgos', 'installation', 'activation.json'), 'utf8')).artifactDigest;
  const row = (title) =>
    fgos(['backlog', 'add', '--input', '-'], JSON.stringify({ title, why: 'w', doneWhen: 'd', notes: 'n', area: 'a' }));
  const rows = () => {
    const res = fgos(['backlog', 'query', 'order', '--json']);
    assert.equal(res.status, 0, res.stderr);
    return JSON.parse(res.stdout).data.items.map((item) => item.id).sort();
  };

  const added = row('kept through both forms');
  assert.equal(added.status, 0, added.stderr);
  assert.equal(form(), 1);
  const kept = rows();
  assert.equal(kept.length, 1);

  // A conversion that fails leaves the previous release active and the files in use. A writer that was given more
  // numbers than are held is such a failure.
  const hwm = path.join(storeDir, 'project:work-item', 'hwm.json');
  const sealed = path.join(storeDir, 'project:work-item', 'sealed.json');
  const hint = fs.existsSync(hwm) ? fs.readFileSync(hwm) : null;
  fs.writeFileSync(hwm, `${JSON.stringify({ lastSeq: 1000 })}\n`);
  const failed = fgctl(['upgrade', '--from', capable.dir]);
  assert.notEqual(failed.status, 0, failed.stdout);
  assert.match(failed.stderr, /the previous release is active again/);
  assert.match(failed.stderr, /store-gap/);
  assert.equal(active(), fixture.digest);
  assert.equal(form(), 1);
  if (hint) fs.writeFileSync(hwm, hint);
  else fs.rmSync(hwm);
  assert.ok(fs.existsSync(sealed) || hint, 'the files of the ledger are as they were');

  // The upgrade converts; verbs of this release's later passes are not asserted here.
  fgctl(['upgrade', '--from', capable.dir]);
  assert.equal(active(), capable.digest);
  assert.equal(form(), 2);
  const database = path.join(storeDir, 'store.db');
  assert.ok(fs.existsSync(database));

  // Activating it again converts nothing.
  const before = fs.statSync(database).mtimeMs;
  const again = fgctl(['upgrade', '--from', capable.dir]);
  assert.doesNotMatch(again.stderr, /store was not converted/);
  assert.equal(form(), 2);
  assert.equal(fs.statSync(database).mtimeMs, before);

  const repaired = fgctl(['repair']);
  assert.notEqual(repaired.status, 0);
  assert.match(repaired.stderr, /fgos events revert-conversion/);
  const older = fgctl(['upgrade', '--from', fixture.releaseDir]);
  assert.notEqual(older.status, 0);
  assert.match(older.stderr, /cannot read it.*fgos events revert-conversion/);
  assert.equal(active(), capable.digest);

  const back = fgos(['events', 'revert-conversion', '--json']);
  assert.equal(back.status, 0, back.stderr);
  assert.equal(form(), 1);
  assert.deepEqual(rows(), kept);

  // The marker of the way back stops the next conversion; the release stays, so that it can remove the marker.
  const held = fgctl(['upgrade', '--from', capable.dir]);
  assert.notEqual(held.status, 0);
  assert.match(held.stderr, /revert-conversion --release-hold/);
  assert.equal(form(), 1);
  const released = fgos(['events', 'revert-conversion', '--release-hold', '--json']);
  assert.equal(released.status, 0, released.stderr);
  assert.match(released.stdout, /"released": *true/);

  // Killed between activation and conversion leaves exactly this: the release active over the files.
  fgctl(['upgrade', '--from', capable.dir]);
  assert.equal(active(), capable.digest);
  assert.equal(form(), 2);
});
