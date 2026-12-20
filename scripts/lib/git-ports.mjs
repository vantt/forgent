// git-ports.mjs -- the one way an outer script reaches the repository it runs on (Git spec §13: outer
// scripts read through Inspect and write through the typed ports, never a `git` child of their own).
//
// Under a host (`fgos`, `npm run fgos:dev`, the test launcher) the payload's own addon loads. A script
// run as plain `node scripts/<name>.mjs` from a source checkout has no activated payload, so it stages
// this checkout's addon the same way the test launcher does before it opens the port.
//
// The Git benches and the tests drive every port (`openGitPort`) and lend a kernel lock this process holds
// (`holdLock`) to a port call. Every Git effect, authority check and recovery decision is fgos-git's; the lock
// is the holder-lock crate's.

import fs from 'node:fs';
import path from 'node:path';
import { loadNativeAddon, nativeDoor, nativeHelperExe, tryLockFile } from './native-door.mjs';
import { ensureGitAddon } from '../git-addon.mjs';
import { repositoryDirs, repositoryFiles } from './git-dir-layout.mjs';

export { nativeError } from './native-door.mjs';

/** The addon a port opens on: the one `loaderOptions` names (a descriptor the caller built), else this process's. */
const addonOf = (loaderOptions) => (loaderOptions ? loadNativeAddon(loaderOptions) : nativeDoor());

/** The machine state root a Git port keeps its journal under: a non-blank FGOS_STATE_ROOT verbatim, else the holder-lock crate's formula over this environment. */
function stateRoot(loaderOptions) {
  const pinned = process.env.FGOS_STATE_ROOT;
  return typeof pinned === 'string' && pinned.trim() !== '' ? pinned : addonOf(loaderOptions).holderLock.stateRoot({ ...process.env }).stateRoot;
}

/** What a read port of the repository at `repoPath` is opened with. `loaderOptions` names the addon (a descriptor) when the caller built it itself. */
export function gitPortOptions(repoPath, loaderOptions) {
  return { stateRoot: stateRoot(loaderOptions), repoPath, trustedMain: repoPath };
}

/** Git port `name` on `options` (see `openGitPort`), on the addon `loaderOptions` names or this process's. */
export const createGitPort = (name, options, loaderOptions) => openGitPort(addonOf(loaderOptions), name, options);

/** The Inspect port (read-only) of the Git crate, one method per operation of the port. */
export const createGitInspect = (options, loaderOptions) => openGitPort(addonOf(loaderOptions), 'Inspect', { ...options, detached: false });

/** The RepositoryConfig port of the repository `options` names (`inspectHooks`, `ensureHooks`). */
export const createGitRepositoryConfig = (options) => openGitPort(nativeDoor(), 'RepositoryConfig', options);

/** Every entry of a paged Git Inspect read (`status`, `diff`, `listWorktrees`), page after page. */
export function inspectEntries(read) {
  const entries = [];
  let cursor = null;
  do {
    const page = read({ cursor, maxEntries: 4096 });
    entries.push(...page.entries);
    cursor = page.nextCursor;
  } while (cursor);
  return entries;
}

/**
 * Whether `relativePath` names an entry at `revision`. A blob larger than the
 * read budget still exists; any other unreadable answer throws.
 */
export function pathExistsAt(root, revision, relativePath) {
  const [entry] = createGitInspect(gitPortOptions(root)).pathsAtRevision({ revision, paths: [[...Buffer.from(relativePath)]], maxBlobBytes: 1 });
  if (!entry) throw new Error(`no answer for ${relativePath}`);
  if (entry.value.kind === 'error' && entry.value.cause !== 'blob-too-large') throw new Error(`${relativePath} at ${revision}: ${entry.value.cause}`);
  return entry.value.kind !== 'absent';
}

/** The commit `name` resolves to; throws when it names none. */
export function commitAt(root, name) {
  const oid = createGitInspect(gitPortOptions(root)).resolveCommit({ name });
  if (!oid) throw new Error(`${name} is not a commit`);
  return oid;
}

/** Prune the registration of the checkout at `worktreePath`, whose directory is gone, as this session's writer. Throws the port's refusal with its own message. */
function pruneMissingCheckout(repoRoot, worktreePath) {
  const seed = gitPortOptions(repoRoot);
  const facts = createGitInspect(seed).resolveRepo();
  const ctx = facts.notARepository
    ? { repoRoot, stateRoot: seed.stateRoot, writer: '' }
    : { repoRoot: facts.trustedMainRoot, stateRoot: seed.stateRoot, writer: String(nativeDoor().sessionIdentity.resolve().id) };
  try {
    nativeDoor().checkout.pruneMissingCheckout({ ctx, path: worktreePath });
  } catch (err) {
    let refusal;
    try { refusal = JSON.parse(err.message); } catch { throw err; }
    throw typeof refusal?.message === 'string' ? new Error(refusal.message) : err;
  }
}

/** Makes the Git addon loadable for this process: the host's payload when one runs us, else this checkout's staged copy. */
export function ensureScriptAddon(env = process.env) {
  try {
    loadNativeAddon();
  } catch (err) {
    if (err.code !== 'git-addon-not-shipped') throw err;
    ensureGitAddon(env);
  }
}

function openPort(open, env) {
  ensureScriptAddon(env);
  return open();
}

export function inspectRepo(cwd = process.cwd(), env = process.env) {
  return openPort(() => createGitInspect(gitPortOptions(cwd)), env);
}

/** Tracked and untracked non-ignored paths under `root`, relative to it; null outside a repository.
 * A guard that judges only what the repository owns keeps the files in this set. */
export function ownedFileSet(root, env = process.env) {
  return repositoryDirs(root) ? repositoryFiles(root, inspectRepo(root, env)) : null;
}

/**
 * Remove the registration of every listed linked checkout whose directory is gone, through the Worktree
 * port's prune: it removes only a registration the Git component itself created, and refuses anything
 * else with a cause. A checkout that still exists is left alone. Returns each entry with `removed` and,
 * when it stayed, `reason`; never throws, so a cleanup path reports instead of failing.
 */
export function pruneGoneCheckouts(cwd, registrations, { env = process.env, prune } = {}) {
  const pruneOne = prune ?? ((checkout) => openPort(() => pruneMissingCheckout(cwd, checkout), env));
  return registrations.map((entry) => {
    if (fs.existsSync(entry.checkout)) return { ...entry, removed: false, reason: 'checkout-present' };
    try {
      pruneOne(entry.checkout);
      return { ...entry, removed: true };
    } catch (err) {
      return { ...entry, removed: false, reason: err.code ?? err.message };
    }
  });
}

/** The main checkout's root, from whichever checkout of the repository `cwd` sits in. */
export function mainCheckoutRoot(cwd = process.cwd()) {
  return openPort(() => createGitInspect(gitPortOptions(cwd)).resolveRepo().trustedMainRoot, process.env);
}

/** Every `status` entry, all pages, with `path` decoded to a string. */
export function statusEntries(port, untracked = 'all') {
  const entries = [];
  let cursor;
  do {
    const page = port.status({ untracked, maxEntries: 4096, cursor });
    entries.push(...page.entries.map(e => ({ ...e, path: Buffer.from(e.path).toString('utf8') })));
    cursor = page.nextCursor;
  } while (cursor);
  return entries;
}

/** The constructor arguments of each Git port after `(stateRoot, repoPath, trustedMain)`. */
const TAIL = {
  Inspect: (o) => [o.detached ?? false],
  Publication: (o, addon) => [o.reference, o.writer, nativeHelperExe(addon)],
  // A port that runs a borrowed Git child names the host executable that serves the holder-lock helper roles: on
  // Windows the job a borrow keeps alive needs it, and this process's own executable is `node.exe`.
  RepositoryConfig: (_o, addon) => [nativeHelperExe(addon)],
  Worktree: (o, addon) => [o.writer, nativeHelperExe(addon)],
  ScopedCommit: (o, addon) => [o.writer, nativeHelperExe(addon)],
  Sync: (o, addon) => [o.writer, nativeHelperExe(addon)],
  SafeRestore: (o, addon) => [o.writer, nativeHelperExe(addon)],
  Recovery: (o, addon) => [o.writer, nativeHelperExe(addon)],
  Land: (o, addon) => [o.writer, nativeHelperExe(addon)],
};

/**
 * Port `name` (`Inspect`, `Publication`, `Refs`, `Worktree`, `ScopedCommit`, `Sync`, `SafeRestore`, `Remote`,
 * `Recovery`, `RepositoryConfig`, `Land`) of `addon` on `{ stateRoot, repoPath, trustedMain, writer, reference?,
 * detached? }`. Every operation is a method, `port.<operation>(args, held)`, that lends each lock in `held` (from
 * `holdLock`) for that one call; `Land` answers `prepare`, `publish` and `recover` as its own methods; `close` closes.
 */
export function openGitPort(addon, name, options) {
  const tail = (TAIL[name] ?? ((o) => [o.writer]))(options, addon);
  const port = new addon[`Git${name}`](options.stateRoot, options.repoPath, options.trustedMain, ...tail);
  const own = {
    close: () => port.close(),
    ...(name === 'Land' ? {
      prepare: ({ waitMs = 0, ...args }, held = []) => lend(addon, held, (loans) => port.prepare({ ...args, waitMs }, loans)),
      recover: (args, held = []) => lend(addon, held, (loans) => port.recover(args, loans)),
      publish: (evidence, { waitMs = 0 } = {}) => port.publish(evidence, waitMs),
    } : {}),
  };
  return new Proxy(own, {
    // `then` stays absent, so a port returned from an async function is a value, not a thenable.
    get: (target, method) => target[method] ?? (typeof method === 'string' && method !== 'then'
      ? (args = {}, held = []) => lend(addon, held, (loans) => port.call(method, args, loans))
      : undefined),
  });
}

const REGISTRY = JSON.parse(fs.readFileSync(new URL('../../packages/holder-lock/contracts/lock-registry.v1.json', import.meta.url), 'utf8'));

/** `<dev>-<ino>-<birthtimeNs>` of `cwd` after realpath: the registry's `<cwdDevIno>` key, one for every spelling. */
function cwdDevIno(cwd) {
  const stat = fs.statSync(fs.realpathSync(path.resolve(cwd)), { bigint: true });
  return `${stat.dev}-${stat.ino}-${stat.birthtimeNs}`;
}

/** The lock file of registry row `name` (packages/holder-lock/contracts/lock-registry.v1.json) with its placeholders
 * filled from `params`; an unknown row or a missing placeholder throws. */
export function lockPath(name, params = {}) {
  const row = REGISTRY.locks.find((lock) => lock.name === name);
  if (!row?.v3Path) throw new Error(`lock-unknown: no registry lock named ${name}`);
  return row.v3Path.replace(/<([^<>]+)>/g, (_, key) => {
    const value = key === 'cwdDevIno' ? cwdDevIno(params.cwd) : params[key];
    if (typeof value !== 'string' || !value) throw new Error(`lock-param-missing: lock ${name} needs ${key}`);
    return value;
  });
}

let lockCapability = null; // the holder-lock capability: one per process
let handover = null; // the Git loan capability: one per process

/**
 * Take an exclusive kernel lock on `lockFile` (registry lock `name`) in this process: `{ fd, release }`, or throws
 * naming the answer when the lock is not acquired. The description is the one lent to a port call.
 */
export function holdLock(lockFile, name) {
  const { holderLock } = nativeDoor();
  lockCapability ??= holderLock.take();
  const { fd, answer } = tryLockFile(holderLock, lockCapability, lockFile);
  if (answer.result !== 'acquired') {
    throw Object.assign(new Error(`lock-not-acquired: ${name} at ${lockFile}: ${answer.result}`), { code: 'lock-not-acquired', answer });
  }
  const killWaitMs = holderLock.killWaitMs();
  let released = false;
  return {
    fd, name, path: lockFile, killWaitMs, lock: answer.lock,
    get released() { return released; },
    release() {
      if (released) return;
      released = true;
      if (fd !== null) fs.closeSync(fd);
      holderLock.releaseFd(lockCapability, answer.lock);
    },
  };
}

/** Run `call(loans)` with one Git loan per held lock (a lock the addon holds itself, `fd` null, is lent by its handle); every loan is closed when the call returns or throws. */
function lend(addon, held, call) {
  if (held.length === 0) return call([]);
  handover ??= addon.takeGitHandover();
  const loans = [];
  try {
    for (const lock of held) {
      if (lock.released) throw Object.assign(new Error(`lock-handle-released: ${lock.name}`), { code: 'lock-handle-released' });
      loans.push(addon.mintGitLoan(handover, lock.fd ?? -1, lock.name, lock.path, lock.killWaitMs, lock.lock, []));
    }
    return call(loans);
  } finally {
    for (const loan of loans) addon.closeGitLoan(loan);
  }
}
