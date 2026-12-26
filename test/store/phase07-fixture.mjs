import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { randomUUID } from 'node:crypto';
import { execFileSync, spawnSync } from 'node:child_process';
import { ensureGitAddon, root } from '../../scripts/git-addon.mjs';
import { loadNativeAddon } from '../../scripts/lib/native-door.mjs';
import { readStagedManifest } from '../../scripts/lib/dev-host-manifest.mjs';
const built = ensureGitAddon();
export const loaderOptions = { descriptor: { manifest: readStagedManifest(built.manifest), releaseRoot: root } };
export const addon = loadNativeAddon(loaderOptions);
export function fixture(t, { remote = false, machine = true } = {}) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-es-p07-'));
  // A verb that finds a publish due starts a detached `events sync` child whose working directory is the repository;
  // Windows cannot remove a directory a process runs in, so the child ends first.
  // The helper is loaded here, not at the top: `gate-probe.mjs` imports this file and must not install a temp root.
  t.after(async () => {
    (await import('../helpers/process-tmp-root.mjs')).waitForSealChildrenOf(temp);
    fs.rmSync(temp, { recursive: true, force: true });
  });
  const repo = path.join(temp, 'repo');
  execFileSync('git', ['init', '-q', repo]);
  const git = (...args) => execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8' }).trim();
  git('config', 'user.name', 'Fixture'); git('config', 'user.email', 'fixture@example.test');
  if (machine) git('config', 'fgos.machineId', 'phase-seven');
  const stateRoot = path.join(temp, 'state'); fs.mkdirSync(stateRoot, { mode: 0o700 });
  const locks = path.join(repo, '.git/fgos/events/locks'); fs.mkdirSync(locks, { recursive: true, mode: 0o700 });
  fs.mkdirSync(path.join(repo, '.fgos/locks/activation.lock'), { recursive: true });
  fs.writeFileSync(path.join(repo, '.fgos/locks/activation.lock/TOMBSTONE'), JSON.stringify({ lock: 'activation', by: 'fgos git', at: 'fixture' }));
  const contracts = path.join(temp, 'contract.json');
  fs.writeFileSync(contracts, JSON.stringify({ v: 1, types: [
    ...['work.add', 'work.edit', 'porting.add', 'porting.move'].map(type => ({ type, domain: type.startsWith('porting.') ? 'porting' : 'work', schemaVersion: 1, scope: 'project', sealOnWrite: false })),
    ...['local', 'branch'].map(scope => ({ type: `private.${scope}`, domain: 'private', schemaVersion: 1, scope, sealOnWrite: false })),
  ] }));
  if (remote) { execFileSync('git', ['init', '--bare', '-q', path.join(temp, 'remote')]); git('remote', 'add', 'origin', path.join(temp, 'remote')); }
  // The config door reads the global file as `config.json` of this directory, so the path keeps that name.
  fs.mkdirSync(path.join(temp, 'global'));
  const ctx = { cwd: repo, stateRoot, loaderOptions, globalConfigPath: path.join(temp, 'global', 'config.json') };
  const store = machine ? storeOf(addon.openStore(addon.resolveStore(repo, stateRoot, repo, false), 'phase-seven', [contracts], 'origin')) : null;
  return { temp, repo, git, stateRoot, locks, store, ctx };
}
/** Runs `fn` and sets on a native refusal the code its message names (`code: detail`, or a JSON body's `code`). */
export function coded(fn) {
  try { return fn(); } catch (error) {
    let code = error.message.match(/^([a-z][a-z-]*)(?::|$)/)?.[1];
    if (!code) { try { code = JSON.parse(error.message).code; } catch { /* A plain native error. */ } }
    if (code) error.code = code;
    throw error;
  }
}

/**
 * The combined addon's store handle as these tests drive it. The test process holds no lock, so every call that takes
 * a hot-lock depth passes 0, and `ranks` defaults to none held.
 */
export function storeOf(native) {
  return {
    native,
    get ownOrigin() { return native.ownOrigin; },
    admitWrites: (ranks = []) => coded(() => native.admitWrites(ranks, 0)),
    append: (stream, events, cursor = {}, writer = 'fixture', ranks = []) => coded(() => native.append(stream, events, cursor, writer, ranks)),
    readInGate: (origin, stream, seq) => coded(() => native.readInGate(origin, stream, seq)),
    read: (streams = ['project'], ranks = []) => coded(() => native.read({ streams, cursor: null, folded: '[]', project: true }, ranks, 0).result),
    seal: (stream, ranks = []) => coded(() => native.seal(stream, ranks, 0, false, undefined)),
    status: (ranks = []) => coded(() => native.status('origin', ranks, 0)),
  };
}

export function append(store, events) {
  return store.append('project', events.map(e => ({ eventType: e.type ?? 'work.add', schemaVersion: 1, payload: e.payload ?? { id: 'one', title: 'one' }, ts: e.ts ?? new Date().toISOString() })), {}, 'fixture', []);
}

/** Install the fetch mappings through Git's own door (RepositoryConfig), the one door that writes them. */
export function installFetchMapping({ repo, stateRoot }, remote = 'origin') {
  addon.prepareGitDriverDirectories(stateRoot);
  addon.ensureGitFetchMapping(stateRoot, repo, repo, remote, addon.gitFetchMappings(remote), `fixture-${randomUUID()}`);
}

/**
 * Moves what the addon wrote as files into the database the host reads; nothing to do for a clone already there. Only
 * the activated release's host converts, so the staged host stands as that release for the length of the call.
 */
export function convertStore({ repo, stateRoot }) {
  const digest = 'a'.repeat(64);
  const bin = path.join(stateRoot, 'releases', `sha256-${digest}`, 'bin');
  const host = path.join(bin, path.basename(process.env.FGOS_HOST_BIN));
  if (!fs.existsSync(host)) {
    // A file of the release itself: a link that leads out of the release is not its host.
    fs.mkdirSync(bin, { recursive: true });
    try { fs.linkSync(process.env.FGOS_HOST_BIN, host); } catch { fs.copyFileSync(process.env.FGOS_HOST_BIN, host); }
  }
  const record = path.join(repo, '.fgos/installation/activation.json');
  fs.mkdirSync(path.dirname(record), { recursive: true });
  fs.writeFileSync(record, JSON.stringify({ status: 'ready', artifactDigest: `sha256:${digest}` }));
  const run = spawnSync(host, ['internal', 'store', 'convert'], {
    cwd: repo, encoding: 'utf8', env: Object.assign({}, process.env, { FGOS_STATE_ROOT: stateRoot }),
  });
  fs.rmSync(record);
  if (run.status !== 0) throw new Error(`store convert exited ${run.status}: ${run.stderr}`);
}

/**
 * Runs `fgos events <args>` through the staged host binary against a fixture and returns the answer's `data`. The verbs
 * run only in the host; a refusal throws with the host's message. `home` holds no global config, so no
 * setting of the person running the test reaches the call.
 */
export function hostEvents({ temp, repo, stateRoot }, args, { cwd = repo } = {}) {
  convertStore({ repo, stateRoot });
  const home = path.join(temp, 'home'); fs.mkdirSync(home, { recursive: true });
  const run = spawnSync(process.env.FGOS_HOST_BIN, ['events', ...args], {
    cwd, encoding: 'utf8', env: Object.assign({}, process.env, { FGOS_STATE_ROOT: stateRoot, HOME: home }),
  });
  if (run.status !== 0) throw new Error(`events ${args[0]} exited ${run.status}: ${run.stderr}`);
  return JSON.parse(run.stdout).data;
}
