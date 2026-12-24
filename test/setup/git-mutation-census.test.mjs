import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { scan, productEntries } from '../../scripts/git-one-door-scan.mjs';
import { inspectRepo } from '../../scripts/lib/git-ports.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
test('the one-door scan of this checkout finds no Git or hook spawn outside the driver', () => {
  // The scan lists files through Inspect, which the dependency recorder does not see. Listing each
  // product directory records it, so a change to any file below it, a new one included, selects this test.
  for (const top of new Set(productEntries(root).map((entry) => entry.split('/')[0]))) {
    if (fs.statSync(path.join(root, top), { throwIfNoEntry: false })?.isDirectory()) fs.readdirSync(path.join(root, top));
  }
  const { sites } = scan({ root, openInspect: () => inspectRepo(root) });
  assert.deepEqual(sites.map((s) => `${s.path}:${s.line} (${s.family})`), []);
});
