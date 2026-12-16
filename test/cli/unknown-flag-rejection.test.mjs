// Every native verb rejects a flag its registry entry does not declare (exit 4,
// the usage-error code) and accepts --dir. The registry is the only list: this
// test is driven by it, so a new verb or flag is covered the moment it is
// declared.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { COMMAND_REGISTRY } from '../../src/cli/command-registry.mjs';
import { acceptedFlags } from '../../src/cli/flag-check.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../..');
const BOGUS = 'no-such-flag-xyz';

const NATIVE_ROUTES = Object.values(JSON.parse(fs.readFileSync(path.join(REPO_ROOT, 'packages/host-runtime/contracts/command-routes.json'), 'utf8')))
  .filter((r) => r.route_kind === 'native');

function invocations(entry) {
  return entry.subcommands ? Object.keys(entry.subcommands).map((sub) => [sub]) : [[]];
}

test('--dir, the flag the fgos shell function appends to every call, is accepted by every verb', () => {
  for (const entry of COMMAND_REGISTRY) {
    for (const positional of invocations(entry)) {
      assert.ok(acceptedFlags(entry, positional).has('dir'), `${entry.name} ${positional.join(' ')}`);
    }
  }
});

test('every native route carries the registry projection of its flags', () => {
  assert.ok(NATIVE_ROUTES.length > 0);
  for (const route of NATIVE_ROUTES) {
    const entry = COMMAND_REGISTRY.find((e) => e.name === route.selector);
    if (entry.subcommands) {
      for (const sub of Object.keys(entry.subcommands)) {
        assert.deepEqual(route.subcommand_flags[sub], [...acceptedFlags(entry, [sub])], `${route.selector} ${sub}`);
      }
    } else {
      assert.deepEqual(route.accepted_flags, [...acceptedFlags(entry)], route.selector);
    }
  }
});

const HOST = process.env.FGOS_HOST_BIN;
test('the Rust host rejects an undeclared flag on every native verb and accepts --dir', { skip: !HOST || !fs.existsSync(HOST) }, () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-native-flag-'));
  for (const route of NATIVE_ROUTES) {
    const entry = COMMAND_REGISTRY.find((e) => e.name === route.selector);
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
