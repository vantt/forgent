// Activation and the store's form, with real staged releases. The release as built reads the database; the one that
// does not is the same tree under a manifest that does not say so. A new clone's store is made in the database, the
// way back gives the files back, activating the reading release converts them again, and neither activation nor repair
// brings in a release that could not read the store it finds. Repair does go back to a previous one that can.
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

let filesOnly = null;
let nextReader = null;
before(() => {
  filesOnly = restampRelease(fixture.releaseDir, 'fgctl-store-files-only-', (manifest) => {
    manifest.capabilities = (manifest.capabilities ?? []).filter((c) => c !== 'store-database');
  });
  // A later release that reads the database too: the one a failed release run goes back from.
  nextReader = restampRelease(fixture.releaseDir, 'fgctl-store-next-', (manifest) => {
    manifest.createdAt = '2099-01-01T00:00:00.000Z';
  });
});
after(() => {
  if (filesOnly) removeTree(filesOnly.dir);
  if (nextReader) removeTree(nextReader.dir);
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
  fs.mkdirSync(path.join(proj, 'plans', 'demo'), { recursive: true });
  fs.writeFileSync(path.join(proj, 'plans', 'demo', 'plan.md'), 'plan\n');
  git(['add', 'plans']);
  git(['commit', '-qm', 'start']);
  const res = runFgctl(['init', '--from', fixture.releaseDir], { cwd: proj, stateHome: state, env: { HOME: home } });
  assert.equal(res.status, 0, res.stderr);
  return { proj, state, home };
}

test('activating a release that reads the database converts the clone, and the way back returns it', () => {
  const { proj, state, home } = initializedWorkspace();
  // A named session: Windows gives no way to tell a caller without one, and a write from it is refused.
  const caller = { HOME: home, FGOS_SESSION_ID: 'store-conversion-fixture' };
  const env = { ...withoutActiveRelease(process.env), FGOS_STATE_HOME: state, ...caller };
  const fgos = (args, input) =>
    runShim(path.join(proj, '.fgos', 'installation', 'bin', 'fgos'), args, { cwd: proj, env, encoding: 'utf8', input });
  const fgctl = (args) => {
    waitForSealChildrenOf(path.dirname(proj));
    return runFgctl(args, { cwd: proj, stateHome: state, env: caller });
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
  assert.equal(form(), 2);
  const database = path.join(storeDir, 'store.db');
  assert.ok(fs.existsSync(database));
  const kept = rows();
  assert.equal(kept.length, 1);

  // The rollback of a release run: the previous release reads the database, so it comes back over the same store.
  const forward = fgctl(['upgrade', '--from', nextReader.dir]);
  assert.equal(forward.status, 0, forward.stderr);
  assert.equal(active(), nextReader.digest);
  const record = fs.readFileSync(path.join(storeDir, 'store.json'));
  const repaired = fgctl(['repair']);
  assert.equal(repaired.status, 0, repaired.stderr);
  assert.equal(active(), fixture.digest);
  assert.deepEqual(fs.readFileSync(path.join(storeDir, 'store.json')), record);
  assert.deepEqual(rows(), kept);

  const older = fgctl(['upgrade', '--from', filesOnly.dir]);
  assert.notEqual(older.status, 0);
  assert.match(older.stderr, /cannot read it.*fgos events revert-conversion/);
  assert.equal(active(), fixture.digest);

  const back = fgos(['events', 'revert-conversion', '--json']);
  assert.equal(back.status, 0, back.stderr);
  assert.equal(form(), 1);

  // The marker of the way back stops the next conversion; the release stays, so that it can remove the marker.
  const held = fgctl(['upgrade', '--from', fixture.releaseDir]);
  assert.notEqual(held.status, 0);
  assert.match(held.stderr, /revert-conversion --release-hold/);
  assert.equal(form(), 1);
  const released = fgos(['events', 'revert-conversion', '--release-hold', '--json']);
  assert.equal(released.status, 0, released.stderr);
  assert.match(released.stdout, /"released": *true/);

  const downgraded = fgctl(['upgrade', '--from', filesOnly.dir]);
  assert.equal(downgraded.status, 0, downgraded.stderr);
  assert.equal(form(), 1);

  // A conversion that fails leaves the previous release active and the files in use. A writer that was given more
  // numbers than are held is such a failure.
  // A Windows file name cannot hold the colon of a ledger id; the store writes `+` there.
  const hwm = path.join(storeDir, process.platform === 'win32' ? 'project+work-item' : 'project:work-item', 'hwm.json');
  const hint = fs.existsSync(hwm) ? fs.readFileSync(hwm) : null;
  fs.writeFileSync(hwm, `${JSON.stringify({ lastSeq: 1000 })}\n`);
  const failed = fgctl(['upgrade', '--from', fixture.releaseDir]);
  assert.notEqual(failed.status, 0, failed.stdout);
  assert.match(failed.stderr, /the previous release is active again/);
  assert.match(failed.stderr, /store-gap/);
  assert.equal(active(), filesOnly.digest);
  assert.equal(form(), 1);
  if (hint) fs.writeFileSync(hwm, hint);
  else fs.rmSync(hwm);

  const upgraded = fgctl(['upgrade', '--from', fixture.releaseDir]);
  assert.equal(upgraded.status, 0, upgraded.stderr);
  assert.equal(active(), fixture.digest);
  assert.equal(form(), 2);
  assert.deepEqual(rows(), kept);

  // The previous release is now the one that cannot read the database.
  const refused = fgctl(['repair']);
  assert.notEqual(refused.status, 0);
  assert.match(refused.stderr, /cannot read it.*fgctl upgrade --from.*fgos events revert-conversion/);
  assert.equal(active(), fixture.digest);
  assert.equal(form(), 2);

  // The converted clone runs the verbs that keep their data in the store.
  const verb = (args, input) => {
    const res = fgos(args, input);
    assert.equal(res.status, 0, `${args.join(' ')}: ${res.stderr}${res.stdout}`);
    return res.stdout;
  };
  verb(['init']);
  const report = JSON.parse(fgos(['doctor', '--json']).stdout).data;
  const storeRows = report.checks.filter((check) => /store|event|refspec|identity/.test(check.id));
  assert.ok(storeRows.length > 0, 'doctor judges the store');
  assert.deepEqual(storeRows.filter((check) => !check.passed), []);
  const question = JSON.stringify({
    stage: 'planning',
    headline: 'Which form do we keep?',
    blocks: 'plan demo phase 1',
    parts: {
      what: 'choose a form',
      cause: 'two forms exist',
      options: [
        { label: 'keep both', does: 'd', gain: 'g', harm: 'h', cost: 'c' },
        { label: 'keep one', does: 'd', gain: 'g', harm: 'h', cost: 'c', recommended: true },
      ],
      recommendation: 'keep one',
      default: 'keep one',
      scope: { allows: 'one form', forbids: 'changing other plans' },
    },
  });
  const asked = verb(['questions', 'ask', '--ref', 'plan:demo', '--input', '-'], question).trim();
  assert.match(verb(['questions', 'show', asked]), new RegExp(asked));
  verb(['mailbox', 'status', '--json']);
  verb(['events', 'seal', '--stream', 'project', '--json']);
  verb(['events', 'sync', '--json']);
  const status = JSON.parse(verb(['events', 'status', '--json'])).data;
  assert.ok(status.storeId, JSON.stringify(status));
  const out = path.join(root, 'export');
  verb(['events', 'export', '--out', out, '--stream', 'project:questions', '--json']);
  assert.match(fs.readFileSync(path.join(out, 'events.jsonl'), 'utf8'), new RegExp(asked));
  assert.match(execFileSync('git', ['for-each-ref', 'refs/fgos/'], { cwd: path.join(root, 'origin.git') }).toString(), /events/);

  // Activating it again converts nothing.
  const before = fs.statSync(database).mtimeMs;
  const again = fgctl(['upgrade', '--from', fixture.releaseDir]);
  assert.doesNotMatch(again.stderr, /store was not converted/);
  assert.equal(form(), 2);
  assert.equal(fs.statSync(database).mtimeMs, before);

  // The way back still works after those writes: what was not yet published goes out first, so the older form
  // holds it in the refs, and converting once more keeps both questions and the row.
  const late = verb(['questions', 'ask', '--ref', 'plan:demo', '--input', '-'], question.replace('Which form', 'Which late form')).trim();
  const reverted = JSON.parse(verb(['events', 'revert-conversion', '--json'])).data;
  assert.equal(form(), 1);
  assert.equal(reverted.pushed, 1, JSON.stringify(reverted));
  const origins = (args) => execFileSync('git', args, { cwd: path.join(root, 'origin.git') }).toString();
  const tips = origins(['for-each-ref', '--format=%(objectname)', 'refs/fgos/events/']).trim().split('\n');
  assert.ok(tips.some((tip) => origins(['grep', '-c', '-e', late, '-e', asked, tip]).length > 0));
  verb(['events', 'revert-conversion', '--release-hold', '--json']);
  const reconverted = fgctl(['upgrade', '--from', fixture.releaseDir]);
  assert.equal(reconverted.status, 0, reconverted.stderr);
  assert.equal(form(), 2);
  assert.deepEqual(rows(), kept);
  for (const id of [asked, late]) assert.match(verb(['questions', 'show', id]), new RegExp(id));
});
