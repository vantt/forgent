import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

// The consumer manifest is data the event-store crate embeds at build time (packages/event-store/rust/build.rs) and
// registers (registry_identity_layout.rs, shipped_registry_registers_every_manifest_consumer_as_loading_its_files).
const manifest = JSON.parse(fs.readFileSync(new URL('../../packages/event-store/contracts/consumers.v1.json', import.meta.url)));

test('every contract file the manifest names ships in the release payload', () => {
  const { files } = JSON.parse(fs.readFileSync(new URL('../../package.json', import.meta.url)));
  const shipped = file => files.some(entry => file === entry || file.startsWith(`${entry}/`));
  assert.deepEqual(manifest.consumers.map(entry => entry.contractFile).filter(file => !shipped(file)), []);
});

test('each manifest entry registers a consumer and nothing else: a unique id, one safe relative contract file, no view to rebuild', () => {
  assert.equal(manifest.v, 1);
  const safe = value => typeof value === 'string' && value !== '' && !value.startsWith('/') && !value.includes('\\')
    && value.split('/').every(part => part && part !== '.' && part !== '..');
  for (const entry of manifest.consumers) {
    assert.deepEqual(Object.keys(entry).sort(), ['contractFile', 'id'], JSON.stringify(entry));
    assert.match(entry.id, /^[a-z][a-z0-9-]*$/);
    assert.ok(safe(entry.contractFile), entry.contractFile);
  }
  assert.equal(new Set(manifest.consumers.map(entry => entry.id)).size, manifest.consumers.length, 'ids are unique');
  assert.equal(new Set(manifest.consumers.map(entry => entry.contractFile)).size, manifest.consumers.length, 'contract files are unique');
});
