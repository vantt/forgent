// A seat id becomes a path and ref segment, so traversal never reaches one through a hand-off ref. The seat id
// rule itself is Convention's, proven over the golden vectors by packages/convention/rust/tests/golden.rs.

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { handoffRef, RunnerConfigError } from '../../src/native/execution-door.mjs';

test('a hand-off ref cannot reach outside the run directory through a seat segment', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-seat-id-'));
  fs.mkdirSync(path.join(root, '.fgos', 'assignments', 'unit-run-a'), { recursive: true });
  for (const seat of ['../unit-run-a', 'a%2Fb', '..', 'runs']) {
    assert.throws(() => handoffRef(`unit-run:unit-run-a/${seat}`, root), (err) => err instanceof RunnerConfigError || /seat|ref/i.test(err.message), seat);
  }
});
