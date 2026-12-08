// Records the golden vectors of the Rust attestation store (packages/execution/engine/src/confinement/driver/) by
// running the live Node module it ports: attestation-store.mjs.
// Run: node test/golden-recorders/confinement-driver.recorder.mjs
// The live section writes attestation.v1.json under packages/execution/contracts/confinement-driver/.
// registry.v1.json and bwrap.v1.json are fixed corpora: their Rust reader owns them
// (packages/execution/engine/tests/confinement_driver.rs); the Node originals they were recorded from are deleted.
// Paths are fixed absolute strings that need not exist, so a vector is the same on every machine.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const outDir = path.join(root, 'packages', 'execution', 'contracts', 'confinement-driver');
fs.mkdirSync(outDir, { recursive: true });

// The native door and the process-identity leaf need an installed addon a checkout does not have. The recorder runs
// the real modules and swaps those two leaves for what they do (RFC 8785 text of a JSON value, a durable replace,
// "held" liveness) through a resolve hook, so the vectors do not depend on a built addon.
{
  const door = [
    'import fs from "node:fs"; import path from "node:path";',
    'const sort = (v) => Array.isArray(v) ? v.map(sort) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sort(v[k])])) : v;',
    'export const canonicalJson = (value) => JSON.stringify(sort(JSON.parse(JSON.stringify(value))));',
    'export function replaceDurably(dir, name, bytes, mode) { fs.mkdirSync(dir, { recursive: true }); const tmp = path.join(dir, `.tmp-${process.pid}-${Math.random()}`); fs.writeFileSync(tmp, bytes, { mode }); fs.renameSync(tmp, path.join(dir, name)); }',
    'export const installOnce = replaceDurably; export const nativeDoor = () => { throw new Error("no addon in the recorder"); };',
    'export const nativeHelperExe = () => null; export const nativeError = (e) => ({ cause: e.message, stderr: [] }); export const loadNativeAddon = () => { throw new Error("no addon in the recorder"); };',
    'export const abiShortfall = () => null; export const combinedAbiMatches = () => true; export const fromDoorJson = (t) => JSON.parse(t);',
  ].join('\n');
  const identity = 'export const selfRecord = () => ({ host: "recorder", pid: 1, startTime: "1" }); export const resolveHolderLiveness = () => "held"; export const judge = () => "alive"; export const observe = () => ({ kind: "absent" }); export const scan = () => []; export const signalByIdentity = () => false;';
  const swap = (url) => JSON.stringify('data:text/javascript,' + encodeURIComponent(url));
  const hooks = `export async function resolve(spec, ctx, next) { const r = await next(spec, ctx); if (r.url.endsWith("/src/native/door.mjs")) return { url: ${swap(door)}, shortCircuit: true }; if (r.url.endsWith("/src/native/process-identity.mjs")) return { url: ${swap(identity)}, shortCircuit: true }; return r; }`;
  (await import('node:module')).register(`data:text/javascript,${encodeURIComponent(hooks)}`);
}
const attest = await import('../../src/runner/dispatch/confinement/attestation-store.mjs');

export function write(name, body) {
  fs.writeFileSync(path.join(outDir, name), `${JSON.stringify(body, null, 2)}\n`);
}

const attempt = (call) => {
  try {
    return { ok: call() };
  } catch (err) {
    return { error: err.message, ...(err.code ? { code: err.code } : {}) };
  }
};
const scratch = (prefix) => fs.mkdtempSync(path.join(os.tmpdir(), prefix));

// SECTION: registry — retired with dead backend-registry.mjs; fixtures stay under registry.v1.json.

// SECTION: attestation
{
  const channels = attest.REQUIRED_CHANNELS.map((name) => ({ name, state: 'x' }));
  const good = { contract: 'confinement-attestation.v1', dispatchId: 'd1', phase: 'completed', outcome: 'enforced', channels, coverage: { 'control:hostWrite': 'satisfied' }, effectiveControls: { hostWrite: 'deny' }, mismatches: [{ code: 'a', detail: 'b' }, 'plain'] };
  const variants = [
    ['good', good],
    ['not-object', []],
    ['wrong-contract', { ...good, contract: 'x' }],
    ['no-dispatch', { ...good, dispatchId: '' }],
    ['bad-phase', { ...good, phase: 'later' }],
    ['bad-outcome', { ...good, outcome: 'ok' }],
    ['channels-not-array', { ...good, channels: {} }],
    ['channel-missing', { ...good, channels: channels.filter((c) => c.name !== 'network') }],
  ].map(([name, a]) => ({ name, attestation: a, out: attempt(() => attest.validateAttestationCompleteness(a)) }));

  const res = (resource, access, hostTarget) => ({ resource, access, hostTarget });
  const isolation = [
    ['no-resources', '/srv/state/att', []],
    ['read-only-overlap', '/srv/state/att', [res('a', 'read', '/srv/state/att')]],
    ['writable-disjoint', '/srv/state/att', [res('w', 'write', '/srv/work')]],
    ['writable-same', '/srv/state/att', [res('w', 'write', '/srv/state/att')]],
    ['store-inside-writable', '/srv/state/att', [res('w', 'read-write', '/srv/state')]],
    ['writable-inside-store', '/srv/state/att', [res('w', 'write', '/srv/state/att/sub')]],
    ['sibling-prefix', '/srv/state/att', [res('w', 'write', '/srv/state/att2')]],
    ['no-host-target', '/srv/state/att', [{ resource: 'w', access: 'write' }]],
    ['execution-target-fallback', '/srv/state/att', [{ resource: 'w', access: 'write', executionTarget: { path: '/srv/state' } }]],
    ['blank-store', '', []],
  ].map(([name, store, resources]) => ({ name, store, resources, out: attempt(() => attest.verifyAttestationStoreIsolation(store, resources)) }));

  const refs = [['good', good], ['bad', { ...good, phase: 'x' }], ['no-mismatches', { ...good, mismatches: undefined }]]
    .map(([name, a]) => ({ name, attestation: a, out: attempt(() => attest.createRedactedAttestationReference(a)) }));

  const probeFp = { backend: 'bwrap', version: 1 };
  const storeDirs = [['context', { attestationStoreDir: '/srv/ctx/att' }], ['none', {}]]
    .map(([name, ctx]) => ({ name, context: ctx, dir: ctx.attestationStoreDir ? attest.resolveAttestationStoreDir(ctx) : null }));
  const dir = scratch('cd-attest-');
  const ctx = { attestationStoreDir: dir };
  const saved = attest.saveAttestationRecord(good, ctx);
  const loaded = attest.loadAttestationRecord('d1', 'completed', ctx);
  const missing = attest.loadAttestationRecord('d1', 'failed', ctx);
  const plan = attest.savePlanRecord({ dispatchId: 'd2', resources: [res('w', 'write', '/srv/work')] }, ctx);
  const planOverlap = attempt(() => attest.savePlanRecord({ dispatchId: 'd3', resources: [res('w', 'write', dir)] }, ctx));
  if (planOverlap.error) planOverlap.error = planOverlap.error.replaceAll(fs.realpathSync(dir), '<dir>');
  attest.clearProbeCache();
  const probeSaved = attest.saveProbeCacheRecord(probeFp, { passed: true, message: 'm', results: [1] }, ctx, { now: 1000 });
  const probeFile = fs.readdirSync(dir).filter((n) => n.startsWith('probe-'));
  attest.clearProbeCache();
  const probeFresh = attest.loadProbeCacheRecord(probeFp, ctx, { ttlMs: 500, now: 1400 });
  attest.clearProbeCache();
  const probeStale = attest.loadProbeCacheRecord(probeFp, ctx, { ttlMs: 500, now: 1600 });
  const probeNotPassed = attest.saveProbeCacheRecord(probeFp, { passed: false }, ctx);
  const files = fs.readdirSync(dir).filter((n) => !n.startsWith('probe-')).sort();
  fs.rmSync(dir, { recursive: true, force: true });
  write('attestation.v1.json', {
    note: 'recorded from src/runner/dispatch/confinement/attestation-store.mjs; store directories are fixed paths that need not exist',
    contract: attest.ATTESTATION_CONTRACT, refContract: attest.ATTESTATION_REF_CONTRACT, requiredChannels: attest.REQUIRED_CHANNELS,
    phases: attest.VALID_PHASES, outcomes: attest.ATTESTATION_OUTCOMES, defaultProbeTtlMs: attest.DEFAULT_PROBE_CACHE_TTL_MS,
    good, variants, isolation, refs, storeDirs,
    store: { saved: { dispatchId: saved.dispatchId, phase: saved.phase, file: path.basename(saved.path) }, loaded, missing, plan: { dispatchId: plan.dispatchId, file: path.basename(plan.path) }, planOverlap, files },
    probe: { fingerprint: probeFp, saved: probeSaved, fileCount: probeFile.length, fresh: probeFresh, stale: probeStale, notPassed: probeNotPassed },
  });
}
