// outside-labels.test.mjs -- the setup step that labels the outside units a capture held or found changed.
// The host binary is a stand-in script that records every call and answers the three doors the step uses
// (`dispatch decide`, `run`, `internal context-engine label`); the logic under test is the step's own.

import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { windowsGap } from '../cli/helpers/windows-gaps.mjs';
import { relabelPending, parseLabelJson } from '../../scripts/lib/outside-labels.mjs';

const FRAME = '\u001eFGOS-CONTEXT-ENGINE ';
const DIGEST = 'a'.repeat(64);

const STUB = `#!/usr/bin/env node
const fs = require('node:fs');
const path = require('node:path');
const dir = __dirname;
const cfg = JSON.parse(fs.readFileSync(path.join(dir, 'cfg.json'), 'utf8'));
const args = process.argv.slice(2);
const input = fs.readFileSync(0, 'utf8');
fs.appendFileSync(path.join(dir, 'calls.jsonl'), JSON.stringify({ args, input }) + '\\n');
const frame = (result) => process.stdout.write('${FRAME}' + JSON.stringify({ v: 1, op: 'label', result }) + '\\n');
if (args[0] === 'dispatch') {
  process.stdout.write(JSON.stringify({ ok: true, data: cfg.decide }));
} else if (args[0] === 'run') {
  process.stdout.write(JSON.stringify({ ok: true, data: { results: [{ runResult: { agentClaim: { summary: cfg.summary } } }] } }));
} else if (args.includes('--prompt')) {
  frame({ ok: true, prompt: 'PROMPT for ' + args[args.indexOf('--prompt') + 1] });
} else {
  const body = JSON.parse(input);
  frame(cfg.refuseLabel ? { ok: false, refusals: [{ code: 'outside-label-invalid', message: 'bad label' }] } : { ok: true, stored: true, unit: body.unit });
}
`;

function fixture(t, { decide, summary = '', refuseLabel = false }) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-outside-labels-'));
  const host = path.join(root, 'host');
  fs.mkdirSync(host);
  fs.writeFileSync(path.join(host, 'fgos'), STUB, { mode: 0o755 });
  fs.writeFileSync(path.join(host, 'cfg.json'), JSON.stringify({ decide, summary, refuseLabel }));
  const saved = process.env.FGOS_HOST_BIN;
  process.env.FGOS_HOST_BIN = path.join(host, 'fgos');
  t.after(() => {
    if (saved === undefined) delete process.env.FGOS_HOST_BIN;
    else process.env.FGOS_HOST_BIN = saved;
  });
  const calls = () => {
    const file = path.join(host, 'calls.jsonl');
    return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').trim().split('\n').filter(Boolean).map((l) => JSON.parse(l)) : [];
  };
  return { root, calls };
}

const captured = {
  held: [{ tool: 'unknown:acme', unit: 'acme', digest: DIGEST, bytes: 10, was: 'unheld' }],
  changed: [{ tool: 'gitnexus', unit: 'gitnexus', digest: 'b'.repeat(64), bytes: 20, was: 'changed' }],
  unchanged: [{ tool: 'other', unit: 'same', digest: 'c'.repeat(64) }],
};

const LABEL = '{"forDigest":"x","job":"Acme rule","kind":"reference","when":{},"load":"skill"}';

test('when no out-of-process executor serves review, nothing runs and one line per pending unit says how to label it', { skip: windowsGap('script-executable') }, (t) => {
  const { root, calls } = fixture(t, { decide: { mechanism: 'unavailable' } });
  const lines = [];
  const result = relabelPending(root, captured, { write: (line) => lines.push(line) });
  assert.deepEqual(lines, [
    'outside unit unknown-acme/acme awaits a label: fgos internal context-engine label --prompt unknown-acme/acme',
    'outside unit gitnexus/gitnexus awaits a label: fgos internal context-engine label --prompt gitnexus/gitnexus',
  ]);
  assert.deepEqual(result.pending, ['unknown-acme/acme', 'gitnexus/gitnexus']);
  const names = calls().map((call) => call.args[0]);
  assert.deepEqual(names, ['dispatch'], 'decide is asked once and nothing is run or written');
});

test('an out-of-process review executor labels each held or changed unit once as the agent channel, and an unchanged unit never runs', { skip: windowsGap('script-executable') }, (t) => {
  const { root, calls } = fixture(t, {
    decide: { mechanism: 'out-of-process', executorId: 'reviewer-x' },
    summary: `Here is the label:\n\`\`\`json\n${LABEL.replace('{', '{"writer":"owner",')}\n\`\`\``,
  });
  const lines = [];
  const result = relabelPending(root, captured, { write: (line) => lines.push(line) });
  assert.deepEqual(result.labelled, ['unknown-acme/acme', 'gitnexus/gitnexus']);
  assert.deepEqual(lines, []);
  const made = calls();
  const runs = made.filter((call) => call.args[0] === 'run');
  assert.equal(runs.length, 2, 'one run per pending unit');
  for (const run of runs) {
    assert.deepEqual(run.args.slice(2), ['--capability', 'review', '--json', '--provider', 'reviewer-x']);
    assert.doesNotMatch(run.args.join(' '), /--writes/, 'the run is read-only');
  }
  assert.match(runs[0].args[1], /^PROMPT for unknown-acme\/acme$/);
  const writes = made.filter((call) => call.args[0] === 'internal' && !call.args.includes('--prompt'));
  assert.equal(writes.length, 2);
  for (const write of writes) assert.ok(!write.args.includes('--as'), 'the writer is the agent channel');
  assert.equal(JSON.parse(writes[0].input).unit, 'unknown-acme/acme');
  assert.equal(JSON.parse(writes[0].input).label.writer, undefined, 'a writer claimed in the answer never reaches the door');
  assert.doesNotMatch(made.map((call) => call.input).join('\n'), /same/, 'the unchanged unit is not touched');
});

test('a unit whose label already matches its digest is not run again', (t) => {
  const { root, calls } = fixture(t, { decide: { mechanism: 'out-of-process', executorId: 'r' }, summary: LABEL });
  const dir = path.join(root, '.fgos/instructions/outside/unknown-acme');
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'acme.label.json'), JSON.stringify({ forDigest: DIGEST }));
  const result = relabelPending(root, { held: captured.held }, { write: () => {} });
  assert.deepEqual(result, { labelled: [], pending: [], lines: [] });
  assert.deepEqual(calls(), [], 'not even decide is asked');
});

test('an answer that is not a label and a label the door refuses both leave the unit pending and are reported', { skip: windowsGap('script-executable') }, (t) => {
  const bad = fixture(t, { decide: { mechanism: 'out-of-process', executorId: 'r' }, summary: 'I cannot label this.' });
  let result = relabelPending(bad.root, { held: captured.held }, { write: () => {} });
  assert.deepEqual(result.pending, ['unknown-acme/acme']);
  assert.match(result.lines[0], /stays pending \(the answer is not a label object\)/);

  const refused = fixture(t, { decide: { mechanism: 'out-of-process', executorId: 'r' }, summary: LABEL, refuseLabel: true });
  result = relabelPending(refused.root, { held: captured.held }, { write: () => {} });
  assert.deepEqual(result.pending, ['unknown-acme/acme']);
  assert.match(result.lines[0], /outside-label-invalid: bad label/);
});

test('the label object is found in surrounding text, and anything else is no label', () => {
  assert.deepEqual(parseLabelJson(`ok ${LABEL} done`), JSON.parse(LABEL));
  assert.equal(parseLabelJson('no json here'), null);
  assert.equal(parseLabelJson('[1,2]'), null);
});
