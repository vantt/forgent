import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { consumers, registryFiles } from '../../src/event-store/consumers.mjs';

test('the dormant registry matches the shipped manifest without import-time registration', { skip: process.platform !== 'linux' }, () => {
  const manifest = JSON.parse(fs.readFileSync(new URL('../../packages/event-store/contracts/consumers.v1.json', import.meta.url)));
  assert.deepEqual(consumers(), manifest.consumers);
  assert.equal(consumers(), consumers());
  assert.ok(Object.isFrozen(consumers()));
  assert.equal(registryFiles().length, manifest.consumers.length);
});

test('every contract file the manifest names ships in the release payload', () => {
  const manifest = JSON.parse(fs.readFileSync(new URL('../../packages/event-store/contracts/consumers.v1.json', import.meta.url)));
  const { files } = JSON.parse(fs.readFileSync(new URL('../../package.json', import.meta.url)));
  const shipped = file => files.some(entry => file === entry || file.startsWith(`${entry}/`));
  assert.deepEqual(manifest.consumers.map(entry => entry.contractFile).filter(file => !shipped(file)), []);
});

test('the manifest is the authority for contracts, and rejects duplicate, unsafe or view-keeping entries', { skip: process.platform !== 'linux' }, async t => {
  const os = await import('node:os');
  const path = await import('node:path');
  const { execFileSync } = await import('node:child_process');
  const { pathToFileURL } = await import('node:url');
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-es-consumers-'));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));
  for (const dir of ['src/event-store', 'src/native', 'packages/event-store/contracts']) fs.mkdirSync(path.join(temp, dir), { recursive: true });
  fs.copyFileSync(new URL('../../src/event-store/consumers.mjs', import.meta.url), path.join(temp, 'src/event-store/consumers.mjs'));
  fs.copyFileSync(new URL('../../src/native/payload-root.mjs', import.meta.url), path.join(temp, 'src/native/payload-root.mjs'));
  const file = path.join(temp, 'packages/event-store/contracts/consumers.v1.json');
  const entry = { id: 'example', contractFile: 'packages/event-store/contracts/example.json' };
  const url = pathToFileURL(path.join(temp, 'src/event-store/consumers.mjs')).href;
  fs.writeFileSync(file, JSON.stringify({ v: 1, consumers: [entry] }));
  execFileSync(process.execPath, ['--input-type=module', '-e', `
    import assert from 'node:assert/strict';
    const api = await import(${JSON.stringify(url)});
    assert.deepEqual(api.consumers()[0], ${JSON.stringify(entry)});
    assert.equal(api.registryFiles()[0], ${JSON.stringify(path.join(temp, entry.contractFile))});
  `]);
  for (const consumers of [[{ ...entry, cachePath: '.fgos/cache.json', rebuildModule: 'src/example/rebuild.mjs' }], [entry, entry], [entry, { ...entry, id: 'other' }], [{ ...entry, contractFile: '../escape.json' }], [{ ...entry, id: 'Bad' }]]) {
    fs.writeFileSync(file, JSON.stringify({ v: 1, consumers }));
    execFileSync(process.execPath, ['--input-type=module', '-e', `
      import assert from 'node:assert/strict';
      const api = await import(${JSON.stringify(url)});
      assert.throws(() => api.consumers(), { code: 'event-store-consumer-registry' });
    `]);
  }
});
