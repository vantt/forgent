// Every native verb rejects a flag its manifest entry does not declare (exit 4,
// the usage-error code) and accepts --dir. The route table is driven by the
// manifest (apps/fgos/src/routing.rs proves each route's flag list is the
// manifest's parameters with the global and retired flags), so a new verb or
// flag is covered the moment it is declared.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { manifestEntry } from '../helpers/command-manifest.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../..');
const BOGUS = 'no-such-flag-xyz';

const NATIVE_ROUTES = Object.values(JSON.parse(fs.readFileSync(path.join(REPO_ROOT, 'packages/host-runtime/contracts/command-routes.json'), 'utf8')))
  .filter((r) => r.operation_id);

const HOST = process.env.FGOS_HOST_BIN;
test('the Rust host rejects an undeclared flag on every native verb and accepts --dir', { skip: !HOST || !fs.existsSync(HOST) }, () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-native-flag-'));
  for (const route of NATIVE_ROUTES) {
    const entry = manifestEntry(route.selector);
    const subs = entry.subcommands ? Object.keys(entry.subcommands) : [null];
    for (const sub of subs) {
      const args = [route.selector, ...(sub ? [sub] : []), `--${BOGUS}`];
      const result = spawnSync(HOST, args, { cwd, encoding: 'utf8', input: '' });
      assert.equal(result.status, 4, `${args.join(' ')}: ${result.stderr}`);
      assert.match(result.stderr, new RegExp(`unknown flag "--${BOGUS}"`));
    }
  }
  const ok = spawnSync(HOST, ['version', '--dir', cwd, '--json'], { cwd, encoding: 'utf8', input: '' });
  assert.equal(ok.status, 0, ok.stderr);
});

test('the host lets the shard compaction dry run through to the observe store', { skip: !HOST || !fs.existsSync(HOST) }, () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-compact-flag-'));
  const result = spawnSync(HOST, ['metrics', 'prune', '--compact', '--dir', cwd, '--json'], { cwd, encoding: 'utf8', input: '' });
  assert.equal(result.status, 0, result.stderr);
});
