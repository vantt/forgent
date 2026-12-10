import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnDetachedCli } from '../../src/native/spawn-detached-fgos.mjs';

test('a detached fgos child never carries the containment watch token', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-detached-'));
  try {
    const out = path.join(dir, 'env.json');
    const script = path.join(dir, 'probe.mjs');
    fs.writeFileSync(script, "import fs from 'node:fs'; fs.writeFileSync(process.argv[2] + '.tmp', JSON.stringify(process.env)); fs.renameSync(process.argv[2] + '.tmp', process.argv[2]);\n");
    const result = spawnDetachedCli({ args: [out], cwd: dir, env: { ...process.env, FGOS_BORROW_WATCH: 'token', PROBE_KEEP: 'kept' }, cliPath: script });
    assert.ok(result.pid, 'the child started');
    const deadline = Date.now() + 10000;
    while (!fs.existsSync(out) && Date.now() < deadline) await new Promise((r) => setTimeout(r, 20));
    const seen = JSON.parse(fs.readFileSync(out, 'utf8'));
    assert.equal(seen.FGOS_BORROW_WATCH, undefined);
    assert.equal(seen.PROBE_KEEP, 'kept');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
