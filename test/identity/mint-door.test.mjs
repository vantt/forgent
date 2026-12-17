// Wiring of the mint door: the CLI verb for sequence kinds. The id rules (length, alphabet, uniqueness, sequence
// claims and their races) are proven where they live, in packages/identity/rust/tests/mint.rs.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const HOST_BIN = process.env.FGOS_HOST_BIN;
const needsHost = { skip: HOST_BIN ? false : 'FGOS_HOST_BIN is not set' };

test('the verb claims consecutive D-ADR numbers on a repository without a remote', needsHost, () => {
  const repo = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-mint-adr-'));
  // boundary: a real repository is the only place the counter ref can be written.
  execFileSync('/usr/bin/git', ['init', '-q', '--initial-branch=main', repo], { stdio: 'ignore' });
  fs.mkdirSync(path.join(repo, 'docs/platform/area'), { recursive: true });
  fs.writeFileSync(path.join(repo, 'docs/platform/area/spec.md'), '### D-ADR0072 (an existing decision)\n');
  // boundary: the verb is the unit under test and runs in the repository whose counter it writes.
  const claim = () => JSON.parse(execFileSync(HOST_BIN, ['identity', 'mint', 'd-adr', '--json'], {
    cwd: repo, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'],
  })).data;
  assert.deepEqual(claim(), { kind: 'd-adr', id: 'D-ADR0073', number: 73 });
  assert.deepEqual(claim(), { kind: 'd-adr', id: 'D-ADR0074', number: 74 });
});
