import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import {
  capabilityServedBy,
  tasteServedBy,
  existingProjectConfigPaths,
  gatewayTokenPath,
  machineHome,
  legacyProjectConfigPath,
  projectConfigExists,
  readGatewayToken,
  readRawGlobalConfig,
  readRawProjectConfig,
  statGatewayToken,
  writeRawLegacyProjectConfig,
  globalConfigPath,
  plainConfig,
  projectConfigPath,
  readGlobalConfig,
  readEffectiveConfig,
  readProjectConfig,
  writeGlobalConfig,
  writeProjectConfig,
  writeRawGlobalConfig,
  writeRawProjectConfig,
} from './config-fixture.mjs';

const mkTemp = () => fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-config-fixture-'));
const mkRepo = () => {
  const dir = mkTemp();
  execFileSync('git', ['init', '-q'], { cwd: dir });
  return dir;
};

// There is no list of tests allowed to write a config file by hand: byte-exact and malformed
// content goes through the raw writers, and test/architecture.test.mjs fails any other write.

test('a config written by the helper is read back equal by the helper readers and accepted by the host config read, for both scopes', () => {
  const value = { runner: { timeoutMs: 120000 } };
  const dir = mkRepo();
  const home = mkTemp();
  writeProjectConfig(dir, value);
  writeGlobalConfig(home, { runner: { timeoutMs: 180000 } });
  assert.deepEqual(readProjectConfig(dir), value);
  assert.deepEqual(readGlobalConfig(home), { runner: { timeoutMs: 180000 } });
  assert.equal(projectConfigPath(dir), path.join(dir, '.fgos', 'config.yaml'));
  assert.equal(globalConfigPath(home), path.join(home, '.fgos', 'config.yaml'));
  assert.equal(readEffectiveConfig(dir, 'runner.timeoutMs', { home }), 120000);
  assert.equal(readEffectiveConfig(mkTemp(), 'runner.timeoutMs', { home }), 180000);
});

test('a raw write lands byte for byte, and the readers return an empty config for an absent file', () => {
  const dir = mkTemp();
  const home = mkTemp();
  assert.deepEqual(readProjectConfig(dir), {});
  writeRawProjectConfig(dir, '{ not yaml');
  writeRawGlobalConfig(home, '# @fgos:v1\n');
  assert.equal(fs.readFileSync(projectConfigPath(dir), 'utf8'), '{ not yaml');
  assert.equal(fs.readFileSync(globalConfigPath(home), 'utf8'), '# @fgos:v1\n');
  assert.deepEqual(readGlobalConfig(home), {});
});

test('plainConfig turns a null-prototype tree into ordinary objects that deepEqual a literal', () => {
  const tree = Object.assign(Object.create(null), { a: Object.assign(Object.create(null), { b: [1] }) });
  assert.deepEqual(plainConfig(tree), { a: { b: [1] } });
  assert.equal(Object.getPrototypeOf(plainConfig(tree)), Object.prototype);
});

test('a capability entry is served by the fixture executors alone, and the role and persona taste the standard declares is restated over them', () => {
  const entry = capabilityServedBy(['alpha', 'beta'], 'architecture:critique');
  assert.deepEqual(entry.prefer, [{ executor: 'alpha' }, { executor: 'beta' }]);
  assert.equal(entry.tier, 'standard');
  assert.equal(entry.roles, undefined, 'role taste is not a capability field');
  const taste = tasteServedBy('alpha');
  assert.deepEqual(taste.roles['red-team'], { prefer: [{ executor: 'alpha' }], tier: 'standard' }, 'the standard names real CLIs for this role; the fixture executor replaces them');
});

test('the raw readers, the existence check and the gateway token helpers name the files the writers write', () => {
  const dir = mkTemp();
  assert.equal(projectConfigExists(dir), false);
  writeRawProjectConfig(dir, 'text');
  assert.equal(projectConfigExists(dir), true);
  assert.equal(readRawProjectConfig(dir), 'text');
  assert.deepEqual(existingProjectConfigPaths(dir), [projectConfigPath(dir)]);
  writeRawLegacyProjectConfig(dir, '{}');
  assert.deepEqual(existingProjectConfigPaths(dir), [projectConfigPath(dir), legacyProjectConfigPath(dir)]);
  writeRawGlobalConfig(dir, 'global');
  assert.equal(readRawGlobalConfig(dir), 'global');
  fs.mkdirSync(path.dirname(gatewayTokenPath(path.join(dir, '.fgos'))), { recursive: true });
  fs.writeFileSync(gatewayTokenPath(path.join(dir, '.fgos')), 'tok\n', { mode: 0o600 });
  assert.equal(readGatewayToken(path.join(dir, '.fgos')), 'tok\n');
  // Windows files carry no permission bits (the stat reports 0o666), so the mode is read only where files have them.
  if (process.platform !== 'win32') assert.equal(statGatewayToken(path.join(dir, '.fgos')).mode & 0o777, 0o600);
});

test('a fixture\'s executors and aliases go to the machine home, never the project file, and read back whole', () => {
  const dir = mkRepo();
  const value = { runner: { timeoutMs: 1, executor: { command: 'x', args: [] }, executors: { a: { kind: 'agent', invocations: [{ id: 'a-cli', via: 'cli', command: 'x', args: [] }] } }, capabilities: { c: { aliases: ['d'], description: 'e' } } } };
  writeProjectConfig(dir, value);
  const onDisk = readRawProjectConfig(dir);
  assert.ok(!/executor|aliases/.test(onDisk), 'the project file holds none of the machine keys');
  assert.deepEqual(readProjectConfig(dir), value);
  const home = machineHome();
  assert.ok(home.startsWith(os.tmpdir()), 'a scratch home, never the operator\'s own');
  const global = readGlobalConfig(home);
  assert.deepEqual(global.runner.executors, value.runner.executors);
  assert.deepEqual(global.runner.capabilities.c, { aliases: ['d'] });
});
