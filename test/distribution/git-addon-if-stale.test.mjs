// `scripts/git-addon.mjs --check` and `--if-stale`, the two flags the keeper drives, run as the script itself in a
// stub checkout with a stub cargo. The stage itself (publishing, reuse, pruning) is owned by native-addon.test.mjs.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { gitAddonDirectory, gitAddonRoot, gitAddonSourceDigest } from '../../scripts/lib/git-addon-stage.mjs';
import { archiveDirectory, ARCHIVE_SHA256 } from '../../scripts/ort-static.mjs';
import { nativeAddonLibraryName } from '../../scripts/lib/release-artifact.mjs';
import { ensureGitAddon, root } from '../helpers/git-addon.mjs';

// `--check` loads the staged addon, so the stub cargo hands out a real one.
const built = ensureGitAddon();
const skip = process.platform === 'win32';

// Records every build; `CARGO_DOES=fail` fails it, `CARGO_DOES=edit` changes a source while it runs.
const STUB_CARGO = `const fs=require('node:fs'),path=require('node:path');
if(process.argv[2]==='--version')process.exit(0);
fs.appendFileSync(process.env.CARGO_CALLS,process.argv.slice(2).join(' ')+'\\n');
if(process.env.CARGO_DOES==='fail'){process.stderr.write('error: stub-compile-error\\n');process.exit(101);}
if(process.env.CARGO_DOES==='edit')fs.appendFileSync('apps/fgos/src/main.rs','// edited during the build\\n');
const output=path.join(process.env.CARGO_TARGET_DIR,'debug');fs.mkdirSync(output,{recursive:true});
for(const [from,name] of [[process.env.ADDON_BYTES,${JSON.stringify(nativeAddonLibraryName())}],[process.env.HOST_BYTES,'fgos']]){
  fs.rmSync(path.join(output,name),{force:true});fs.copyFileSync(from,path.join(output,name));
}`;

/** A checkout holding its own copy of the scripts, so the script under test resolves this checkout as its own. */
function stubCheckout(t) {
  const temp = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-addon-if-stale-')));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));
  const repo = path.join(temp, 'checkout');
  fs.mkdirSync(path.join(repo, 'apps/fgos/src'), { recursive: true });
  fs.writeFileSync(path.join(repo, 'Cargo.toml'), '[workspace]\nmembers = [\n    "apps/fgos",\n]\n');
  fs.copyFileSync(path.join(root, 'Cargo.lock'), path.join(repo, 'Cargo.lock'));
  fs.writeFileSync(path.join(repo, 'apps/fgos/src/main.rs'), 'fn main() {}\n');
  fs.cpSync(path.join(root, 'scripts'), path.join(repo, 'scripts'), { recursive: true });
  fs.symlinkSync(path.join(root, 'src'), path.join(repo, 'src'), 'dir');
  // The stager reads where its stage lives from the Convention declaration.
  const rules = 'packages/convention/contracts/convention.rules.v1.json';
  fs.mkdirSync(path.dirname(path.join(repo, rules)), { recursive: true });
  fs.copyFileSync(path.join(root, rules), path.join(repo, rules));
  const hostBytes = path.join(temp, 'host');
  fs.writeFileSync(hostBytes, '#!/bin/sh\nexit 0\n', { mode: 0o755 });
  fs.writeFileSync(path.join(temp, 'cargo'), `#!${process.execPath}\n${STUB_CARGO}\n`, { mode: 0o755 });

  const cache = path.join(temp, 'cache');
  const archive = path.join(archiveDirectory({ XDG_CACHE_HOME: cache }), 'libonnxruntime.a');
  fs.mkdirSync(path.dirname(archive), { recursive: true });
  fs.writeFileSync(archive, 'seeded archive');
  const { size, mtimeMs } = fs.statSync(archive);
  fs.writeFileSync(`${archive}.verified`, `${ARCHIVE_SHA256} ${size} ${mtimeMs}\n`);

  const calls = path.join(temp, 'cargo-calls');
  const env = { ...process.env, PATH: `${temp}${path.delimiter}${process.env.PATH}`, XDG_CACHE_HOME: cache, ADDON_BYTES: built.addon, HOST_BYTES: hostBytes, CARGO_CALLS: calls, CARGO_TARGET_DIR: path.join(temp, 'target') };
  delete env.FGOS_HOST_BIN;
  delete env.FGOS_ACTIVE_MANIFEST_PATH;
  delete env.FGOS_ACTIVE_RELEASE_PATH;

  const run = (flag, extra = {}) => spawnSync(process.execPath, [path.join(repo, 'scripts/git-addon.mjs'), flag], { cwd: repo, env: { ...env, ...extra }, encoding: 'utf8' });
  const builds = () => (fs.existsSync(calls) ? fs.readFileSync(calls, 'utf8').trim().split('\n').length : 0);
  const source = path.join(repo, 'apps/fgos/src/main.rs');
  const edit = () => fs.appendFileSync(source, '// edited\n');
  return { temp, repo, env, run, builds, edit };
}

const lastLine = (result) => result.stdout.trim().split('\n').at(-1);

test('--check builds nothing, prints the source digest and stage directory, and exits 3 until --if-stale has staged these sources', { skip }, (t) => {
  const { repo, run, builds, edit } = stubCheckout(t);
  const digest = gitAddonSourceDigest(repo);
  const missing = run('--check');
  assert.equal(missing.status, 3, missing.stderr);
  assert.equal(missing.stdout, `digest: ${digest}\nstage: ${gitAddonDirectory(repo, digest)}\n`);
  assert.equal(builds(), 0, '--check builds nothing');

  const first = run('--if-stale');
  assert.equal(first.status, 0, first.stdout + first.stderr);
  assert.equal(lastLine(first), `git-addon: if-stale ended built ${digest}`);
  const after = builds();
  assert.ok(after > 0);
  assert.equal(run('--check').status, 0);
  const again = run('--if-stale');
  assert.equal(again.status, 0, again.stderr);
  assert.equal(lastLine(again), `git-addon: if-stale ended fresh ${digest}`);
  assert.equal(builds(), after, 'a fresh stage is not built again');

  edit();
  assert.equal(run('--check').status, 3, 'an uncommitted edit makes the stage stale');
});

test('--check and --if-stale ignore an inherited release manifest, which would answer for a stale stage', { skip }, (t) => {
  const { repo, run, builds, edit } = stubCheckout(t);
  assert.equal(run('--if-stale').status, 0);
  const inherited = { FGOS_ACTIVE_MANIFEST_PATH: path.join(gitAddonDirectory(repo), 'manifest.json'), FGOS_ACTIVE_RELEASE_PATH: repo };
  edit();
  assert.equal(run('--check', inherited).status, 3);
  const before = builds();
  const rebuilt = run('--if-stale', inherited);
  assert.equal(lastLine(rebuilt), `git-addon: if-stale ended built ${gitAddonSourceDigest(repo)}`, rebuilt.stderr);
  assert.ok(builds() > before);
});

test('a damaged stage is stale and --if-stale replaces it', { skip }, (t) => {
  const { repo, run } = stubCheckout(t);
  assert.equal(run('--if-stale').status, 0);
  fs.writeFileSync(path.join(gitAddonDirectory(repo), 'fgos.node'), 'damaged');
  assert.equal(run('--check').status, 3);
  const repaired = run('--if-stale');
  assert.equal(repaired.status, 0, repaired.stdout + repaired.stderr);
  assert.match(lastLine(repaired), /^git-addon: if-stale ended built /);
  assert.equal(run('--check').status, 0);
});

test('sources that change during a build publish nothing, so old bytes never carry the new digest', { skip }, (t) => {
  const { repo, run } = stubCheckout(t);
  const before = gitAddonSourceDigest(repo);
  const result = run('--if-stale', { CARGO_DOES: 'edit' });
  assert.equal(result.status, 1, result.stdout);
  assert.match(lastLine(result), new RegExp(`^git-addon: if-stale ended sources-changed ${before}`));
  assert.notEqual(gitAddonSourceDigest(repo), before);
  assert.equal(fs.existsSync(gitAddonRoot(repo)), false, 'nothing is staged under either digest');
  assert.equal(run('--check').status, 3);
});

test('a failed --if-stale build ends its log with one line naming the digest and the cause, a missing cargo included', { skip }, (t) => {
  const { temp, repo, run } = stubCheckout(t);
  const digest = gitAddonSourceDigest(repo);
  const failed = run('--if-stale', { CARGO_DOES: 'fail' });
  assert.equal(failed.status, 1);
  assert.match(lastLine(failed), new RegExp(`^git-addon: if-stale ended failed ${digest}: .*cargo`));
  fs.rmSync(path.join(temp, 'cargo'));
  const absent = run('--if-stale', { PATH: temp });
  assert.equal(absent.status, 1);
  assert.match(lastLine(absent), new RegExp(`^git-addon: if-stale ended failed ${digest}: .*cargo ENOENT`));
});
