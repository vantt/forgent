// test/portfolio/work-questions.test.mjs -- what the Work layer holds for the owner, as the doctor bridge's
// `work-questions` request answers it for `fgos questions`: the `fgos ask` items. The open Workflow gates are the
// host's read, owned by packages/workflow/rust/tests/projection.rs.

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { parseRequest, readWorkQuestions, serve, RESULT_PREFIX } from '../../src/setup/doctor-bridge.mjs';
import { addWork, listWork, putInAwaiting } from '../../src/state/store.mjs';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';

const ASK = '## Chuyện gì đang xảy ra\n\nThe output file has two possible owners and nobody chose one.\n\n## Nguyên nhân\n\nBoth modules write it today, checked in the code.\n\n## Các lựa chọn\n\n(a) module A; (b) module B.\n\n## Khuyến nghị\n\n(a), vì nó đã giữ file này.\n\n## Phạm vi của câu trả lời\n\nĐồng ý thì được đổi chủ sở hữu file, không được đổi định dạng.';

const readers = { listWork };

test('an item parked by `fgos ask` is listed with its question and the command that answers it', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-work-questions-ask-'));
  const storeDir = initializeWorkRepository(root);
  addWork(storeDir, {
    id: 'item-x', title: 'Produce the output file', kind: 'feature', status: 'todo', deps: [], risk: 'light', refs: [],
    verify: 'x', workflowStep: 'discovery',
  });
  putInAwaiting(storeDir, { id: 'item-x', ask: ASK });

  const { asks } = readWorkQuestions({ dir: path.dirname(storeDir) }, readers);

  assert.deepEqual(asks, [{
    ref: 'work:item-x',
    title: 'Produce the output file',
    question: ASK,
    answerDoor: 'fgos answer item-x --text "<answer>"',
  }]);
});

test('the work-questions request reaches the reader, and a failed read is one refusal line', async () => {
  assert.deepEqual(parseRequest('{"phase":"work-questions","ids":[],"dir":"/p"}'), { phase: 'work-questions', ids: [], dir: '/p' });
  assert.throws(() => parseRequest('{"phase":"work-questions","ids":["a"],"dir":"/p"}'), /no list of ids/);

  const lines = [];
  const data = { asks: [] };
  const code = await serve('{"phase":"work-questions","ids":[],"dir":"/p"}', { write: (l) => lines.push(l), workQuestions: async ({ dir }) => ({ ...data, dir }), nodeVersion: 'v0' });
  assert.equal(code, 0);
  assert.equal(lines.length, 2);
  assert.ok(lines.every((l) => l.startsWith(RESULT_PREFIX)));
  // The bytes of the data and end lines are owned by the doctor-bridge contract vectors; this proves only that the request reaches the reader.
  assert.deepEqual(lines.map((l) => JSON.parse(l.slice(RESULT_PREFIX.length)).kind), ['data', 'end']);

  const refused = [];
  const failed = await serve('{"phase":"work-questions","ids":[],"dir":"/p"}', { write: (l) => refused.push(l), workQuestions: async () => { throw new Error('corrupt-log'); } });
  assert.equal(failed, 2);
  assert.equal(refused.length, 1);
  assert.deepEqual(JSON.parse(refused[0].slice(RESULT_PREFIX.length)), { kind: 'refusal', message: 'corrupt-log' });
});
