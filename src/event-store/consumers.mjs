// Data only. Consumers retain ownership of their contracts.
import path from 'node:path';
import { OWN_PAYLOAD_ROOT } from '../native/payload-root.mjs';
import { createRequire } from 'node:module';

// The module loader reads the shipped manifest (it sits in the same payload tree), so this module does no file work.
// require() of JSON works on every supported Node; the import-attribute syntax does not.
const require = createRequire(import.meta.url);

function invalid(detail) {
  return Object.assign(new Error(`event-store-consumer-registry: ${detail}`), { code: 'event-store-consumer-registry' });
}
function relativePath(value) {
  return typeof value === 'string' && value.length > 0 && !path.isAbsolute(value)
    && !value.includes('\\') && value.split('/').every(part => part && part !== '.' && part !== '..');
}

let cached;
/** Read the shipped manifest once; importing a consumer never registers it. */
export function consumers() {
  if (cached) return cached;
  let manifest;
  try {
    manifest = require('../../packages/event-store/contracts/consumers.v1.json');
  } catch (error) {
    throw invalid(`unreadable manifest: ${error.message}`);
  }
  if (manifest?.v !== 1 || !Array.isArray(manifest.consumers)) throw invalid('unsupported manifest');
  const ids = new Set();
  const files = new Set();
  const entries = manifest.consumers.map(entry => {
    // An entry registers a consumer's streams and nothing else: no consumer keeps a view the payload rebuilds.
    if (!entry || typeof entry.id !== 'string' || !/^[a-z][a-z0-9-]*$/.test(entry.id)
      || ids.has(entry.id) || !relativePath(entry.contractFile) || files.has(entry.contractFile)
      || Object.keys(entry).some(key => key !== 'id' && key !== 'contractFile')) throw invalid('invalid or duplicate consumer');
    ids.add(entry.id);
    files.add(entry.contractFile);
    return Object.freeze({ id: entry.id, contractFile: entry.contractFile });
  });
  cached = Object.freeze(entries);
  return cached;
}

/** Absolute contract paths for Registry::load_files; stream/type data stays in those files. */
export function registryFiles() {
  return consumers().map(entry => path.join(OWN_PAYLOAD_ROOT, entry.contractFile));
}
