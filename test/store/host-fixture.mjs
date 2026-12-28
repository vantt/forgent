// A clone the host's Store verbs run against: it is seeded through a verb that writes an event, so nothing here opens
// a store itself. `home` holds no global config, so no setting of the person running the test reaches a call.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { waitForSealChildrenOf } from '../helpers/process-tmp-root.mjs';
import { ensureGitAddon, root } from '../../scripts/git-addon.mjs';
import { loadNativeAddon } from '../../scripts/lib/native-door.mjs';
import { readStagedManifest } from '../../scripts/lib/dev-host-manifest.mjs';

const built = ensureGitAddon();
const addon = loadNativeAddon({ descriptor: { manifest: readStagedManifest(built.manifest), releaseRoot: root } });

/** Install the fetch mappings through Git's own door (RepositoryConfig), the one door that writes them. */
export function installFetchMapping({ repo, stateRoot }, remote = 'origin') {
  addon.prepareGitDriverDirectories(stateRoot);
  addon.ensureGitFetchMapping(stateRoot, repo, repo, remote, addon.gitFetchMappings(remote), `fixture-${randomUUID()}`);
}

/** The ledger the seeding verb writes. */
export const LEDGER = 'project:questions';
export const MACHINE = 'phase-seven';

export function fixture(t, { remote = false } = {}) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-store-verbs-'));
  // A verb that finds a publish due starts a detached `events sync` child whose working directory is the repository;
  // Windows cannot remove a directory a process runs in, so the child ends first.
  t.after(() => {
    waitForSealChildrenOf(temp);
    fs.rmSync(temp, { recursive: true, force: true });
  });
  const [repo, stateRoot, home] = ['repo', 'state', 'home'].map((name) => path.join(temp, name));
  execFileSync('git', ['init', '-q', repo]);
  const git = (...args) => execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8' }).trim();
  git('config', 'user.name', 'Fixture'); git('config', 'user.email', 'fixture@example.test');
  git('config', 'fgos.machineId', MACHINE);
  fs.mkdirSync(stateRoot, { mode: 0o700 });
  fs.writeFileSync(path.join(stateRoot, 'machine-id'), `${MACHINE}\n`);
  fs.mkdirSync(home);
  // Git's writers refuse a workspace without the activation fence.
  const fence = path.join(repo, '.fgos/locks/activation.lock');
  fs.mkdirSync(fence, { recursive: true });
  fs.writeFileSync(path.join(fence, 'TOMBSTONE'), JSON.stringify({ lock: 'activation', by: 'fgos git', at: 'fixture' }));
  fs.mkdirSync(path.join(repo, 'plans', 'demo'), { recursive: true });
  fs.writeFileSync(path.join(repo, 'plans', 'demo', 'plan.md'), 'plan\n');
  git('add', 'plans'); git('commit', '-qm', 'start');
  if (remote) { execFileSync('git', ['init', '--bare', '-q', path.join(temp, 'remote')]); git('remote', 'add', 'origin', path.join(temp, 'remote')); }

  const run = (args, { cwd = repo, input, dispatched = false } = {}) => {
    // The caller names its session: with no session id a writer is told by its terminal or process session, which
    // Windows gives no way to read, so there a caller without one is refused.
    const env = { ...process.env, FGOS_STATE_ROOT: stateRoot, HOME: home, FGOS_SESSION_ID: 'store-fixture' };
    delete env.FGOS_DISPATCH_DEPTH;
    if (dispatched) env.FGOS_DISPATCH_DEPTH = '1';
    // boundary: these cases are about what the built host does for a clone: its verbs, its end triggers and the
    // detached children they start; no in-process call reaches them.
    return spawnSync(process.env.FGOS_HOST_BIN, args, { cwd, env, input, encoding: 'utf8' });
  };
  const ok = (args, options) => {
    const result = run(args, options);
    if (result.status !== 0) throw new Error(`${args.slice(0, 2).join(' ')} exited ${result.status}: ${result.stderr}`);
    return result.stdout;
  };
  /** Writes one event, as a dispatched worker does: its end starts no publish child, which would seal behind the test. */
  const write = (headline = 'Which form do we keep?') => ok(['questions', 'ask', '--ref', 'plan:demo', '--input', '-'], {
    dispatched: true,
    input: JSON.stringify({
      stage: 'planning', headline, blocks: 'plan demo phase 1',
      parts: {
        what: 'choose a form', cause: 'two forms exist',
        options: [
          { label: 'keep both', does: 'd', gain: 'g', harm: 'h', cost: 'c' },
          { label: 'keep one', does: 'd', gain: 'g', harm: 'h', cost: 'c', recommended: true },
        ],
        recommendation: 'keep one', default: 'keep one',
        scope: { allows: 'one form', forbids: 'changing other plans' },
      },
    }),
  });
  /** The `data` of `fgos events <args>`. */
  const events = (args, options) => JSON.parse(ok(['events', ...args, '--json'], options)).data;
  return { temp, repo, stateRoot, git, run, write, events };
}
