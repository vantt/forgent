// git-ports.mjs -- the one way an outer script reaches the repository it runs on (Git spec §13: outer
// scripts read through Inspect and write through the typed ports, never a `git` child of their own).
//
// Under a host (`fgos`, `npm run fgos:dev`, the test launcher) the payload's own addon loads. A script
// run as plain `node scripts/<name>.mjs` from a source checkout has no activated payload, so it stages
// this checkout's addon the same way the test launcher does before it opens the port.

import fs from 'node:fs';
import { loadNativeAddon, nativeDoor } from './native-door.mjs';
import { ensureGitAddon } from '../git-addon.mjs';
import { repositoryDirs, repositoryFiles } from './git-dir-layout.mjs';

export { nativeError } from './native-door.mjs';

const INSPECT_METHODS = ['lastPathCommitTime', 'mergeTree', 'listTree', 'attributes', 'firstAncestryMerge', 'compareCommits', 'listBranches', 'checkoutFacts', 'remoteTracking', 'resolveCommit', 'resolveRepo', 'resolveRef', 'resolveLiteralRef', 'resolveTrunk', 'status', 'diff', 'diffText', 'ancestry', 'readObjects', 'pathsAtRevision', 'listWorktrees', 'compareContent', 'snapshotWrites', 'commitTime', 'countCommits', 'unmatchedCommitCount', 'patchId', 'trackedPaths', 'remoteUrl'];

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

/** The Inspect port (read-only) of the Git crate, one method per entry of the port. */
export function createGitInspect(options, loaderOptions) {
  const port = new (addonOf(loaderOptions).GitInspect)(options.stateRoot, options.repoPath, options.trustedMain, false);
  return Object.freeze(Object.fromEntries(INSPECT_METHODS.map((method) => [method, (args = {}) => port.call(method, args)])));
}

/** The RepositoryConfig port of the repository `options` names (`inspectHooks`, `ensureHooks`). */
export function createGitRepositoryConfig(options) {
  const port = new (nativeDoor().GitRepositoryConfig)(options.stateRoot, options.repoPath, options.trustedMain);
  return Object.freeze(Object.fromEntries(['inspectHooks', 'ensureHooks'].map((method) => [method, (args) => port.call(method, args)])));
}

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
