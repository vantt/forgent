// native-door.mjs -- the combined addon as repository tooling reaches it: the loader, the durable-file and
// canonical-JSON entries, the process facts, and the stop of everything that runs inside a directory.
// A script loads the addon of the release that carries it, or the one a staged manifest names
// (`scripts/lib/git-addon-stage.mjs`); nothing here decides anything the addon's crates decide.

import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { resolveActiveHostBin } from './host-bin.mjs';
// A dev host's manifest is a version 2 release, which carries no addon: its addon is described beside it.
import { readDevAddon, withDevAddon } from './dev-host-manifest.mjs';

/** The payload this module belongs to (the checkout or release tree that holds scripts/). */
const OWN_PAYLOAD_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

function realpathOrNull(p) {
  try { return fs.realpathSync(p); } catch { return null; }
}

/** The payload root a release manifest names: a version 2 content payload, or a version 1 release's Node package. */
const payloadRoot = (manifest) => manifest.components?.payload?.root ?? manifest.components?.legacyNode?.root;

/** Manifest locator shared by native components. A dev pointer is tied to this payload. */
function releasePayloadManifest(hostBin, manifestPath = process.env.FGOS_ACTIVE_MANIFEST_PATH) {
  const host = realpathOrNull(hostBin);
  if (manifestPath && host) {
    try {
      const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
      const entry = manifest.entries?.fgos;
      if (typeof entry === 'string' && !path.isAbsolute(entry) && !entry.split(/[\\/]/).includes('..')
          && realpathOrNull(path.join(OWN_PAYLOAD_ROOT, entry)) === host
          && payloadRoot(manifest) === '.') {
        return { manifest: withDevAddon(manifest, readDevAddon(manifestPath)), releaseRoot: OWN_PAYLOAD_ROOT };
      }
    } catch {}
  }
  if (!host) return null;
  const up = (n) => { let p = host; for (let i = 0; i < n; i += 1) p = path.dirname(p); return p; };
  for (const [releaseRoot, file] of [[up(3), path.join(up(3), 'manifest.json')], [up(3), path.join(up(3), 'target/dev-manifest.json')], [up(2), path.join(up(2), 'manifest.json')]]) {
    try {
      const manifest = JSON.parse(fs.readFileSync(file, 'utf8'));
      const root = payloadRoot(manifest);
      if (typeof root !== 'string' || path.isAbsolute(root) || root.split(/[\\/]/).includes('..')) continue;
      return { manifest: withDevAddon(manifest, readDevAddon(file)), releaseRoot };
    } catch {}
  }
  return null;
}

const require = createRequire(import.meta.url);
const verified = new Map(); // file -> identity key verified in this process
let loaded = null; // the one { file, addon } of this process
let own = null;
const helperExes = new WeakMap(); // the release's own `fgos` host beside each loaded addon
const unavailable = (cause) => Object.assign(new Error(`git-addon-unavailable: ${cause}`), { code: 'git-addon-unavailable' });
const safeRelative = (p) => typeof p === 'string' && p && !path.isAbsolute(p) && !p.split(/[\\/]/).some(s => s === '..' || s === '');
/** The verified `fgos` host executable of the release `addon` was loaded from, or null. */
export const nativeHelperExe = (addon) => helperExes.get(addon) ?? null;
/** The typed fields a native port error carries (`cause`, `stderr` bytes, ...), or undefined for an error that is not one. */
const nativeFields = (error) => { try { return JSON.parse(error.message); } catch { return undefined; } };
/** A native port error as its typed fields; an error that is not one keeps its message as the cause. */
export const nativeError = (error) => nativeFields(error) ?? { cause: error.message ?? error.code, stderr: [] };
// A release manifest counts only when its payload is this running payload: a cwd's activation may be another release.
function ownRelease(bin) {
  const found = releasePayloadManifest(bin);
  try {
    const payload = found && payloadRoot(found.manifest);
    return typeof payload === 'string' && !path.isAbsolute(payload) && !payload.split(/[\\/]/).includes('..')
      && fs.realpathSync(path.join(found.releaseRoot, payload)) === fs.realpathSync(OWN_PAYLOAD_ROOT) ? found : null;
  } catch { return null; }
}
/** Whether `versions()` of an addon names every namespace this payload calls, each at the version it needs: `config` 6 adds `sessionClass`, 5 `source`; 4 is
 * the first with `eventStore`, `eventStoreConfig` and `globalDir` (3 added `snapshot`, `init` and `standardValue`), so an addon from before them fails by name instead of at its first call; `holderLock` 2 and `sessionIdentity` 2 add `killWaitMs` and `sharedDirectory`, `holderLock` 3 the hot record read and clear, 4 adds hotExecRefusal and hotErrorCategory, `sessionIdentity` 3 `envOrder`, 4 `dropDirectoryCache`; `agentProtocol` 1 is the first with `classifyDirect`; `yaml` 2 is the first with `emit`; `runResult` 2 is the first with `parseUsage`; `checkout` 1 is the first with the Work checkout lifecycle; `graph` 1 is the first with `graph.analyze`; `writeScope` 1 is the first with `overlaps` and `collidingPairs`, 2 with `globsMeet`, 3 with `matchesIncludingStore`; `execution` 1 is the first with the Execution Core helpers, 2 with the outcome, seat, run result, hand-off and Work reads, 3 with `seatSessionDir` and `headOf`. */
const abiClauses = [
  ['git', (x) => typeof x === 'string'], ['eventStore', (x) => typeof x === 'string'], ['process', (x) => typeof x === 'number'],
  ['durableFile', (x) => typeof x === 'string'], ['canonicalJson', (x) => typeof x === 'number'], ['holderLock', (x) => x >= 4],
  ['sessionIdentity', (x) => x >= 4], ['checkout', (x) => x >= 1], ['yaml', (x) => x >= 2], ['config', (x) => x >= 6],
  ['runResult', (x) => x >= 2], ['agentProtocol', (x) => typeof x === 'number'], ['graph', (x) => x >= 1], ['writeScope', (x) => x >= 3], ['execution', (x) => x >= 3],
];
/** The first field of `versions()` this payload cannot use (`napi` for a Node-API line other than `napiVersion`), or `null` when the addon matches. */
export const abiShortfall = (v, napiVersion) => (v.napi === napiVersion ? abiClauses.find(([name, ok]) => !ok(v[name]))?.[0] ?? null : 'napi');
export const combinedAbiMatches = (v, napiVersion) => abiShortfall(v, napiVersion) === null;
/** Load the addon named by `descriptor`, else this payload's own release: FGOS_HOST_BIN, then the cwd's activation.
 * `hostBin: null` skips the host lookups. A second, different file in one process is refused by name. */
export function loadNativeAddon({ hostBin, descriptor } = {}) {
  const found = descriptor ?? ownRelease(hostBin === undefined ? resolveActiveHostBin({ cwd: process.cwd() }).bin : hostBin);
  if (!found || (!descriptor && !found.manifest.components?.nativeAddon)) throw Object.assign(unavailable('addon not shipped on this channel: onboard this project with `fgctl init`'), { code: 'git-addon-not-shipped' });
  const entry = found.manifest?.components?.nativeAddon;
  if (!entry || !safeRelative(entry.path)) throw unavailable('missing or unsafe addon path');
  if (entry.target !== `${process.platform}-${process.arch}` || entry.napiVersion !== 8 || Number(process.versions.napi) < 8) throw unavailable('target or Node-API mismatch');
  try {
    const root = fs.realpathSync(found.releaseRoot);
    if (fs.lstatSync(path.join(root, entry.path)).isSymbolicLink()) throw unavailable('addon is a symlink');
    const file = fs.realpathSync(path.join(root, entry.path));
    if (!file.startsWith(`${root}${path.sep}`)) throw unavailable('addon escaped release');
    if (loaded && loaded.file !== file) throw new Error(`git-addon-second-load: ${loaded.file} is loaded, ${file} refused`);
    // Hash once per process per file identity; any stat change verifies again.
    const stat = fs.statSync(file, { bigint: true });
    const identity = `${found.manifest.artifactDigest}:${entry.digest}:${stat.dev}:${stat.ino}:${stat.size}:${stat.mtimeNs}:${stat.ctimeNs}`;
    if (verified.get(file) !== identity) {
      if (createHash('sha256').update(fs.readFileSync(file)).digest('hex') !== entry.digest) throw unavailable('digest mismatch');
      verified.set(file, identity);
    }
    if (loaded) return loaded.addon;
    const addon = require(file);
    const helper = found.manifest.entries?.fgos;
    if (safeRelative(helper)) {
      const resolved = fs.realpathSync(path.join(root, helper));
      if (!resolved.startsWith(`${root}${path.sep}`)) throw unavailable('helper escaped release');
      helperExes.set(addon, resolved);
      // The Event Store builds its own Git driver inside the addon; its borrowed children name the same host.
      addon.holderLock.setHelperExe(resolved);
    }
    const v = addon.versions(); // Enforce the process marker before exposing any crate.
    const short = abiShortfall(v, entry.napiVersion);
    if (short !== null) throw unavailable(`combined addon ABI mismatch: ${short} is missing or too old`);
    loaded = { file, addon };
    return addon;
  } catch (err) {
    if (err.message.includes('git-addon-second-load')) throw Object.assign(err, { code: 'git-addon-second-load' });
    throw unavailable(err.message);
  }
}
/** The addon of this process, memoised: the one a descriptor already loaded (the release builder reads a checkout with the
 * addon it just built), else this payload's own release. A process holds one addon, so a second file is refused anyway. */
export const nativeDoor = () => own ??= loaded?.addon ?? loadNativeAddon();

/**
 * One exclusive try on `lockFile` (created when absent) in this process, through the addon's `holderLock` namespace and its
 * once-per-process `capability`. `{ fd, answer }`: on an `acquired` answer the lock is held, and `fd` is the descriptor
 * to close before `holderLock.releaseFd(capability, answer.lock)`; any other answer leaves nothing open and `fd` null.
 * Where a description can be shared (Linux, macOS) the descriptor is Node's own and the addon locks it. On Windows a
 * descriptor of Node's C runtime means nothing to the addon's, so the addon opens the file itself and `fd` is null.
 */
export function tryLockFile(holderLock, capability, lockFile) {
  fs.mkdirSync(path.dirname(lockFile), { recursive: true });
  const killWaitMs = holderLock.killWaitMs();
  const wait = { kind: 'try' };
  if (process.platform === 'win32') return { fd: null, answer: holderLock.lockPath(capability, lockFile, 'ex', wait, killWaitMs, []) };
  const fd = fs.openSync(lockFile, fs.constants.O_RDWR | fs.constants.O_CREAT, 0o644);
  let answer;
  try {
    answer = holderLock.lockFd(capability, fd, 'ex', wait, killWaitMs, []);
  } catch (err) {
    fs.closeSync(fd);
    throw err;
  }
  if (answer.result !== 'acquired') {
    fs.closeSync(fd);
    return { fd: null, answer };
  }
  return { fd, answer };
}
/** The value of a JSON text an addon entry returned. `JSON.parse` defines each key as an own property, so a `__proto__`
 * key stays data (and with `nullPrototype` every object has no prototype at all, so a config key can never name one); `special` lists `[path, 'nan' | 'inf' | '-inf']` for the floats JSON has no form for. */
export function fromDoorJson(text, { special = [], nullPrototype = false } = {}) {
  let value = JSON.parse(text, nullPrototype ? (_key, node) => (node !== null && typeof node === 'object' && !Array.isArray(node) ? Object.setPrototypeOf(node, null) : node) : undefined);
  for (const [path, word] of special) {
    const restored = word === 'nan' ? NaN : word === 'inf' ? Infinity : -Infinity;
    if (path.length === 0) { value = restored; continue; }
    const parent = path.slice(0, -1).reduce((node, key) => node[key], value);
    Object.defineProperty(parent, path.at(-1), { value: restored, writable: true, enumerable: true, configurable: true });
  }
  return value;
}
const notJson = (cause) => Object.assign(new Error(`canonical-json-not-json: ${cause}`), { code: 'canonical-json-not-json' });
/** The replacer that makes `JSON.stringify` refuse what it would silently turn into `null` or drop from an array. */
function validating(key, value) {
  if (typeof value === 'function') throw new TypeError(`${key === '' ? 'the value' : `"${key}"`} is a function`);
  if (typeof value === 'number' && !Number.isFinite(value)) throw new TypeError(`${key === '' ? 'the value' : `"${key}"`} is ${value}`);
  if (value === undefined && Array.isArray(this)) throw new TypeError(`array member ${key} is undefined or a hole`);
  return value;
}
/** RFC 8785 bytes of `value`, serialised as `JSON.stringify` does (`toJSON` honoured, an `undefined` member absent) and canonicalised from the text. A hole, an `undefined` array member, a non-finite number, a `bigint` or a function is refused by name. */
export function canonicalJson(value) {
  let text;
  try { text = JSON.stringify(value, validating); } catch (err) { throw notJson(err.message); }
  if (text === undefined) throw notJson('the value has no JSON form');
  try { return nativeDoor().canonicalJson.canonicalJson(text); } catch (err) { throw err.code === 'InvalidArg' ? notJson(err.message) : err; }
}
/** Write `bytes` to `dir/name` durably, replacing any file; `mode` is explicit. A failure removes the retained temporary and carries `installed`. */
export const replaceDurably = (dir, name, bytes, mode) => durable('replaceDurably', dir, name, bytes, mode);
/** Install `bytes` as `dir/name` without replacing: `'created'` or `'already-exists'`. */
export const installOnce = (dir, name, bytes, mode) => durable('installOnce', dir, name, bytes, mode);
function durable(call, dir, name, bytes, mode) {
  if (!Number.isInteger(mode) || mode < 0 || mode > 0o7777) {
    throw Object.assign(new Error(`durable-file-mode-invalid: mode must be an integer from 0 to 0o7777, got ${JSON.stringify(mode)}`), { code: 'durable-file-mode-invalid', installed: 'none' });
  }
  try { return nativeDoor().durableFile[call](dir, name, Buffer.from(bytes), mode); } catch (err) {
    const fields = nativeFields(err) ?? {};
    if (fields.temporary) fs.rmSync(fields.temporary, { force: true });
    if (fields.cause) err.message = `durable-file-${call}: ${fields.cause}`;
    throw Object.assign(err, { installed: fields.installed ?? 'none' });
  }
}

const NAMED = { 'git-addon-unavailable': 'process-door-unavailable', 'git-addon-not-shipped': 'process-door-not-shipped' };
function facts() {
  try { return nativeDoor().process; } catch (err) {
    const code = NAMED[err.code];
    if (!code) throw err;
    const cause = code === 'process-door-not-shipped' ? 'onboard this project with fgctl init' : `${err.message.replace(/^git-addon-unavailable: /, '')}; restage the active release with fgctl init`;
    throw Object.assign(new Error(`${code}: ${cause}`), { code, cause: err });
  }
}

/** 'alive' | 'dead' | 'unknown' for a recorded `{host?, bootId?, pidNs?, pid, startTime}`. */
export const judge = (record) => facts().judge(record);
/** One look at `pid`: `{kind: 'live', host, bootId?, pidNs, pid, startTime}` (a full identity) | `{kind: 'absent' | 'zombie'}` | `{kind: 'unreadable', cause}`. */
export const observe = (pid) => facts().observe(pid);
/** This process's identity `{host, bootId?, pidNs, pid, startTime}`. */
export const selfRecord = () => facts().selfRecord();
/** Signal ('term' | 'kill' | 'int') the process `record` names, only if it is still that process. */
export const signalByIdentity = (record, signal) => facts().signalByIdentity(record, signal);
/** Every live process with `{pid, tuple, exe, cwd, cmdline, env, unreadable}`, or 'unsupported'. */
export const scan = (filter) => facts().scan(filter);

const sleepSync = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

// readlink reports an executable that was deleted from under a running process as "<path> (deleted)".
const withoutDeletedSuffix = (p) => (typeof p === 'string' && p.endsWith(' (deleted)') ? p.slice(0, -' (deleted)'.length) : p);

/**
 * The process views (other than this one and its parent) whose executable or working directory is inside `dir`,
 * or whose environment variable named in `envKeys` holds a path inside `dir`.
 * A view is the door's `{pid, tuple, exe, cwd, ...}`; `tuple` is null when the identity could not be read.
 * @param {string} dir
 * @param {{ envKeys?: string[], views?: object[]|'unsupported' }} [options] `views` is a scan the caller already took, so one scan serves many directories
 * @returns {object[]}
 */
export function processesInside(dir, { envKeys = [], views = scan({ envKeys }) } = {}) {
  let root;
  try { root = fs.realpathSync(dir); } catch { root = path.resolve(dir); }
  const inside = (p) => typeof p === 'string' && (p === root || p.startsWith(root + path.sep));

  if (views === 'unsupported') return [];
  return views.filter((view) => view.pid !== process.pid && view.pid !== process.ppid
    && (inside(withoutDeletedSuffix(view.exe)) || inside(withoutDeletedSuffix(view.cwd))
      || envKeys.some((key) => inside(view.env?.[key]))));
}

const stillThere = (view) => view.tuple === null || judge(view.tuple) === 'alive';

/** Poll for up to `graceMs` while any of `views` is still alive; returns whether any still is. */
function waitWhileAlive(views, graceMs) {
  const deadline = Date.now() + graceMs;
  while (Date.now() < deadline && views.some(stillThere)) sleepSync(50);
  return views.some(stillThere);
}

/**
 * Stop what runs inside `dir`: SIGTERM, a grace window, SIGKILL, a second window. Each signal goes to the
 * recorded identity only, so a pid reused since the scan is never hit. A view without a readable identity
 * cannot be signalled safely and is reported in `left`, as is any view still alive after the kill window.
 * @param {string} dir directory whose processes are stopped
 * @param {{ graceMs?: number, envKeys?: string[], views?: object[]|'unsupported' }} [options] how long each signal gets to take effect; `envKeys` and `views` are `processesInside`'s
 * @returns {{ found: number, stopped: number, left: object[] }}
 */
export function stopProcessesInside(dir, { graceMs = 1500, envKeys = [], views = undefined } = {}) {
  const found = processesInside(dir, views === undefined ? { envKeys } : { envKeys, views });
  const signalAll = (signal) => {
    for (const view of found) {
      if (view.tuple === null) continue;
      const outcome = signalByIdentity(view.tuple, signal);
      // 'sent', or nothing was sent because the process is not that one any more; anything else is not a stop.
      if (!['sent', 'identity-mismatch', 'not-found', 'unsupported'].includes(outcome)) {
        throw new Error(`stop-processes-inside-signal-refused: ${signal} to pid ${view.pid} gave ${outcome}`);
      }
    }
  };
  signalAll('term');
  if (waitWhileAlive(found, graceMs)) {
    signalAll('kill');
    waitWhileAlive(found, graceMs);
  }
  const left = found.filter(stillThere);
  return { found: found.length, stopped: found.length - left.length, left };
}
