// The distill skill's porting record (core/skills/distill/scripts/porting.mjs): the transition table, the
// append-only events file and its fold, the one-writer lock, the one-time import, and `distill.mjs move`'s resync of
// porting-log.md. The owning proofs of the porting lifecycle since the platform stopped carrying it.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';

import {
  EVENTS_FILE, STATUSES, PortingError, addPorting, foldPortingEvents, importPortingEvents, listPorting, movePorting,
  readPortingEvents, transitionPorting,
} from '../../core/skills/distill/scripts/porting.mjs';

const SCRIPTS = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../core/skills/distill/scripts');
const area = () => fs.mkdtempSync(path.join(os.tmpdir(), 'distill-porting-'));
const record = (status) => ({ id: 'p1', status });

test('the transition table allows exactly the six edges, terminal states have none, and a stale expectation is a conflict', () => {
  const legal = new Set(['candidate>planned', 'candidate>rejected', 'planned>in-progress', 'in-progress>ported', 'in-progress>adapted', 'in-progress>rejected']);
  for (const from of STATUSES) {
    for (const to of STATUSES) {
      if (legal.has(`${from}>${to}`)) assert.deepEqual(transitionPorting({ porting: record(from), to }), { type: 'porting.move', payload: { id: 'p1', from, to } });
      else assert.throws(() => transitionPorting({ porting: record(from), to }), (e) => e instanceof PortingError && e.category === 'precondition');
    }
  }
  assert.throws(() => transitionPorting({ porting: record('planned'), to: 'in-progress', expectedStatus: 'candidate' }), (e) => e.category === 'conflict');
  assert.throws(() => transitionPorting({ porting: record('candidate') }), (e) => e.category === 'precondition');
  assert.throws(() => transitionPorting({ porting: { status: 'candidate' }, to: 'planned' }), /porting.id/);
});

test('add and move append to the events file, the fold is its view, a known id is refused and the first add stands', () => {
  const root = area();
  addPorting(root, { id: 'p1', title: 'Widget', status: 'ported' });
  movePorting(root, { id: 'p1', to: 'planned', expectedStatus: 'candidate' });
  assert.deepEqual(listPorting(root).porting.p1, { id: 'p1', title: 'Widget', status: 'planned' });
  assert.throws(() => addPorting(root, { id: 'p1' }), /already exists/);
  assert.throws(() => movePorting(root, { id: 'nope', to: 'planned' }), /not found/);
  assert.deepEqual(readPortingEvents(root).map((e) => e.type), ['porting.add', 'porting.move']);
  const merged = foldPortingEvents([...readPortingEvents(root), { type: 'porting.add', payload: { id: 'p1', status: 'candidate', title: 'Second clone' } }]);
  assert.deepEqual(merged.porting.p1, { id: 'p1', title: 'Widget', status: 'planned' }, 'a later add never replaces the record or resets its status');
  fs.appendFileSync(path.join(root, EVENTS_FILE), 'not json\n');
  assert.throws(() => listPorting(root), /line 3 is not a porting event/);
});

test('processes racing one move with the same expectation: exactly one appends, the rest conflict', async () => {
  const root = area();
  addPorting(root, { id: 'race' });
  const child = `import { movePorting } from ${JSON.stringify(pathToFileURL(path.join(SCRIPTS, 'porting.mjs')).href)};
    try { movePorting(process.argv[1], { id: 'race', to: 'planned', expectedStatus: 'candidate' }); console.log('ok'); }
    catch (e) { console.log(e.category); }`;
  const runs = await Promise.all(Array.from({ length: 6 }, () => new Promise((resolve) => {
    const p = spawn(process.execPath, ['--input-type=module', '-e', child, root], { encoding: 'utf8' });
    let out = '';
    p.stdout.on('data', (d) => { out += d; });
    p.on('exit', () => resolve(out.trim()));
  })));
  assert.equal(runs.filter((r) => r === 'ok').length, 1, runs.join(','));
  assert.ok(runs.every((r) => r === 'ok' || r === 'conflict' || r === 'precondition'), runs.join(','));
  assert.equal(readPortingEvents(root).filter((e) => e.type === 'porting.move').length, 1);
});

test('the one-time import takes exported events in order, in both record shapes, and refuses a file that has events', () => {
  const root = area();
  const exported = [
    JSON.stringify({ ts: 't1', type: 'porting.add', payload: { id: 'a', status: 'candidate' } }),
    JSON.stringify({ ts: 't2', eventType: 'porting.move', payload: { id: 'a', from: 'candidate', to: 'rejected' } }),
    JSON.stringify({ ts: 't3', eventType: 'work.add', payload: { id: 'w' } }),
  ].join('\n');
  assert.equal(importPortingEvents(root, exported), 2);
  assert.equal(listPorting(root).porting.a.status, 'rejected');
  assert.throws(() => importPortingEvents(root, exported), /already holds events/);
});

test('distill.mjs move appends the move and resyncs only the Status cells of porting-log.md', () => {
  const root = area();
  fs.mkdirSync(path.join(root, 'docs/distillery'), { recursive: true });
  const log = '# Porting Log\n\n| Feature | Status | Notes |\n|---|---|---|\n| p1 | candidate   | keep  me |\n| other | candidate | x |\n';
  fs.writeFileSync(path.join(root, 'docs/distillery/porting-log.md'), log);
  addPorting(root, { id: 'p1' });
  const moved = spawnSync(process.execPath, [path.join(SCRIPTS, 'distill.mjs'), 'move', 'p1', 'planned', '--root', root], { encoding: 'utf8' });
  assert.equal(moved.status, 0, moved.stderr);
  const after = fs.readFileSync(path.join(root, 'docs/distillery/porting-log.md'), 'utf8');
  assert.match(after, /\| p1 \| planned {3}\| keep {2}me \|/);
  assert.match(after, /\| other \| candidate \| x \|/, 'a row with no record is left alone');
  const refused = spawnSync(process.execPath, [path.join(SCRIPTS, 'distill.mjs'), 'move', 'p1', 'ported', '--root', root], { encoding: 'utf8' });
  assert.notEqual(refused.status, 0);
  assert.match(refused.stderr + refused.stdout, /no transition from "planned" to "ported"/);
});
