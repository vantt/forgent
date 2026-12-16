#!/usr/bin/env bash
# Event Store real-forge probe (spec section 23.2 item 5, last step; owner
# authorization Q3). Through the addon's store handle, clone A appends one event; the host's
# `fgos events sync` then pushes refs/fgos/events/<probe-id> to the forge; a fresh
# clone B installs the fetch refspec, syncs without pushing and must read the event.
# Pushes one ref to the forge; the last line prints how to delete it.
#   node scripts/git-addon.mjs                       # once, builds the addon
#   FGOS_HOST_BIN=<host binary>                      # or an active installation: the sync runs in the host
#   scripts/event-store/forge-probe.sh <forge-url>   # from the checkout
set -euo pipefail
FORGE=$1; CHECKOUT=$(cd "$(dirname "$0")/../.." && pwd)
export FORGE
P=$(mktemp -d); trap 'rm -rf "$P"' EXIT
# The two clones are sandbox repositories under $P: they go through the sandbox door.
SANDBOX_GIT=(node "$CHECKOUT/scripts/lib/sandbox-git.mjs" --root "$P" --)
# Fresh repositories with the forge as origin, not clones: a clone of a repository that still
# tracks the legacy event files is the Work cutover's concern, not what this probe proves (one event
# ref through the real forge).
for r in a b; do "${SANDBOX_GIT[@]}" init -q "$P/$r"; "${SANDBOX_GIT[@]}" -C "$P/$r" remote add origin "$FORGE"; done
cd "$CHECKOUT" && node --input-type=module - "$P" <<'EOF'
import fs from 'node:fs'; import path from 'node:path';
import { sandboxGit } from './scripts/lib/sandbox-git.mjs';
import { loadNativeAddon } from './scripts/lib/native-door.mjs';
import { gitAddonDirectory } from './scripts/lib/git-addon-stage.mjs';
import { readStagedManifest } from './scripts/lib/dev-host-manifest.mjs';
import { resolveHostBin } from './scripts/lib/host-bin.mjs';
import { execFileSync } from 'node:child_process';
const P = process.argv[2];
const git = sandboxGit(P);
const loaderOptions = { descriptor: { manifest: readStagedManifest(path.join(gitAddonDirectory(process.cwd()), 'manifest.json')), releaseRoot: process.cwd() } };
const addon = loadNativeAddon(loaderOptions);
const contract = path.join(P, 'contract.json');
fs.writeFileSync(contract, JSON.stringify({ v: 1, types: [{ type: 'forge.probe', domain: 'forge', schemaVersion: 1, scope: 'project', sealOnWrite: false }] }));
const host = resolveHostBin(process.cwd());
if (!host) throw new Error('no host binary: set FGOS_HOST_BIN or activate an installation');
// `fgos events sync` is a host verb; the clone's own state root and a clean guard decide which store it opens.
const hostSync = (clone, ...flags) => {
  const env = { ...process.env, FGOS_STATE_ROOT: clone.state };
  delete env.FGOS_RUST_HOST_RECURSION_GUARD;
  return JSON.parse(execFileSync(host, ['events', 'sync', '--remote', 'origin', ...flags, '--dir', clone.repo], { cwd: clone.repo, encoding: 'utf8', env })).data;
};
const id = `forge-probe-${Date.now().toString(36)}`;
function clone(name, machine) {
  const repo = path.join(P, name), state = path.join(P, `${name}-state`);
  fs.mkdirSync(state, { mode: 0o700 });
  git(['-C', repo, 'config', 'fgos.machineId', machine]);
  fs.mkdirSync(path.join(repo, '.git/fgos/events/locks'), { recursive: true, mode: 0o700 });
  fs.mkdirSync(path.join(repo, '.fgos/locks/activation.lock'), { recursive: true });
  fs.writeFileSync(path.join(repo, '.fgos/locks/activation.lock/TOMBSTONE'), JSON.stringify({ lock: 'activation', by: 'fgos git', at: 'forge-probe' }));
  process.env.FGOS_STATE_ROOT = state;
  // The fetch mappings go in through RepositoryConfig, the one door that writes them (what `fgos doctor --fix` runs).
  addon.prepareGitDriverDirectories(state);
  addon.ensureGitFetchMapping(state, repo, repo, 'origin', addon.gitFetchMappings('origin'), `forge-probe-${machine}`);
  const resolved = addon.resolveEventStore(repo, state, repo, false);
  // The raw store handle: no lock is held, so every call passes no held ranks and a hot-lock depth of 0.
  return { repo, state, store: addon.openStore(resolved, resolved.machineId, [contract], 'origin') };
}
const a = clone('a', id);
const appended = a.store.append('project', [{ eventType: 'forge.probe', schemaVersion: 1, payload: { id }, ts: new Date().toISOString() }], {}, 'forge-probe', []);
const pushed = hostSync(a);
const ref = `refs/fgos/events/${id}`;
const b = clone('b', `${id}-reader`);
const fetched = hostSync(b, '--no-push');
// The fresh clone's mirror of A's ref is what the forge served.
const remoteTip = Object.entries(b.store.status('origin', [], 0).refs).find(([name]) => name.endsWith(`/events/${id}`))?.[1] ?? null;
const seen = b.store.read({ streams: ['project'], cursor: null, folded: '[]', project: true }, [], 0).result.events.some(e => e.h === appended.events[0].h);
const result = { forgeRef: ref, remoteTip, pushWarnings: pushed.warnings, fetchWarnings: fetched.warnings, freshCloneReadsEvent: seen, verdict: remoteTip && seen ? 'PASS' : 'FAIL' };
console.log(JSON.stringify(result));
console.log(`remove the probe ref afterwards: git push ${process.env.FORGE ?? '<forge-url>'} :${ref}`);
process.exitCode = result.verdict === 'PASS' ? 0 : 1;
EOF
