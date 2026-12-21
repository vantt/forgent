// test/cli/execution-outcome-exit-codes.test.mjs — exit codes for execution outcomes (RUL99)

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { capabilityServedBy, writeProjectConfig } from '../helpers/config-fixture.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';
import { windowsGap } from './helpers/windows-gaps.mjs';

// The error categories' exit codes: one table the host embeds (packages/host-runtime/rust/src/exit_codes.rs).
const EXIT_CODES = JSON.parse(fs.readFileSync(new URL('../../packages/host-runtime/contracts/exit-codes.v1.json', import.meta.url), 'utf8')).categories;

seedFileLocalBwrapRegistry();


function setupTestRepo() {
  const repoDir = makeFixtureDir('fgos-exit-repo-');
  const stateDir = makeFixtureDir('fgos-exit-state-');
  execFileSync('git', ['init', '-b', 'main'], { cwd: repoDir, stdio: 'ignore' });
  execFileSync('git', ['config', 'user.name', 'Exit Test'], { cwd: repoDir, stdio: 'ignore' });
  execFileSync('git', ['config', 'user.email', 'exit@test.local'], { cwd: repoDir, stdio: 'ignore' });

  fs.writeFileSync(path.join(repoDir, 'README.md'), '# Exit Test\n');
  execFileSync('git', ['add', 'README.md'], { cwd: repoDir, stdio: 'ignore' });
  execFileSync('git', ['commit', '-m', 'init'], { cwd: repoDir, stdio: 'ignore' });
  const workerScript = path.join(repoDir, 'pass-worker.mjs');
  fs.writeFileSync(workerScript, `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
if (match) {
  const claimDir = path.dirname(match[1]);
  const outbox = path.join(claimDir, 'worker-output', 'outbox');
  const runDir = fs.existsSync(outbox) ? outbox : claimDir;
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Report\\nThe assigned work was carried out and verified in full.\\n');
  fs.writeFileSync(path.join(runDir, 'result-1.json'), JSON.stringify({ status: 'done', summary: 'The assigned work was carried out and verified in full.', assessment: { verdict: 'pass' } }));
}
`);

  fs.mkdirSync(path.join(repoDir, '.fgos'), { recursive: true });
  writeProjectConfig(repoDir, {
    runner: {
      defaultExecutor: 'mock-pass',
      defaults: { tier: 'standard' }, patterns: { seatBinding: { schema: 1 } },
      modelPolicies: { mock: { standard: 'mock-model' } },
      executors: {
        'mock-pass': {
          kind: 'agent',
          allowCrossProvider: true,
          providerModel: 'mock',
          invocations: [{
            id: 'mock-cli',
            via: 'cli',
            adapter: 'cli-spawn',
            confinement: { backend: 'bwrap' },
            command: process.execPath,
            args: [workerScript, '{prompt}'],
          }],
        },
      },
      capabilities: {
        'docs:write': capabilityServedBy('mock-pass', 'docs:write'),
        // Declared, but its executor has no model at the tier it asks for: policy refuses every unit that names it.
        'unserved-capability-pool': { prefer: [{ executor: 'mock-pass' }], tier: 'frontier' },
      },
    },
  });

  return { repoDir, stateDir };
}

// The outcome table, its classes and predicates, the infrastructure rule and the exit code of each outcome are
// proved in Rust by packages/execution/rust/tests/core_loops.rs (`outcome_tables_match_the_recorded_vocabulary`,
// `outcome_rules_replay`) over packages/execution/contracts/core-loops/outcome.v1.json. This file proves the CLI
// exits with them.

test('fgos run exits with code 0 on pass while emitting valid json envelope', { skip: macosGap('confinement') || windowsGap('confinement') }, () => {
  const { repoDir, stateDir } = setupTestRepo();
  try {
    const unitFile = path.join(repoDir, 'unit.json');
    fs.writeFileSync(unitFile, JSON.stringify({
      id: 'u-pass',
      objective: 'Run pass test',
      capability: 'docs:write',
      writes: [],
    }));

    const res = spawnFgos(['run', '--unit', unitFile, '--dir', repoDir], {
      cwd: repoDir,
      encoding: 'utf8',
      env: { ...process.env, XDG_STATE_HOME: stateDir },
    });

    assert.equal(res.status, 0, `Expected exit 0, got ${res.status}: ${res.stderr}`);
    const envelope = JSON.parse(res.stdout);
    assert.equal(envelope.contract, 'fgos.v1');
    assert.equal(envelope.data.outcome, 'pass');
  } finally {
    fs.rmSync(repoDir, { recursive: true, force: true });
    fs.rmSync(stateDir, { recursive: true, force: true });
  }
});

test('fgos run exits with code 4 on policy-refusal while emitting valid json envelope', () => {
  const { repoDir, stateDir } = setupTestRepo();
  try {
    const unitFile = path.join(repoDir, 'unit.json');
    fs.writeFileSync(unitFile, JSON.stringify({
      id: 'u-refused',
      objective: 'Run refusal test',
      capability: 'unserved-capability-pool',
      writes: [],
    }));

    const res = spawnFgos(['run', '--unit', unitFile, '--dir', repoDir], {
      cwd: repoDir,
      encoding: 'utf8',
      env: { ...process.env, XDG_STATE_HOME: stateDir },
    });

    assert.equal(res.status, 4, `Expected exit 4 (policy-refusal), got ${res.status}`);
    const envelope = JSON.parse(res.stdout);
    assert.equal(envelope.contract, 'fgos.v1');
    assert.equal(envelope.data.outcome, 'policy-refusal');
  } finally {
    fs.rmSync(repoDir, { recursive: true, force: true });
    fs.rmSync(stateDir, { recursive: true, force: true });
  }
});

test('fgos run exits with code 11 on execution-failure via real CLI', { skip: macosGap('confinement') || windowsGap('confinement') }, () => {
  const { repoDir, stateDir } = setupTestRepo();
  try {
    const workerScript = path.join(repoDir, 'fail-worker.mjs');
    fs.writeFileSync(workerScript, 'process.exit(1);\n');
    const runner = {
      defaultExecutor: 'fail-exec',
      defaults: { tier: 'standard' }, patterns: { seatBinding: { schema: 1 } },
      modelPolicies: { fail: { standard: 'fail-model' } },
      executors: {
        'fail-exec': {
          kind: 'agent',
          allowCrossProvider: true,
          providerModel: 'fail',
          invocations: [{
            id: 'fail-cli',
            via: 'cli',
            adapter: 'cli-spawn',
            confinement: { backend: 'bwrap' },
            command: process.execPath,
            args: [workerScript, '{prompt}'],
          }],
        },
      },
      capabilities: {
        'docs:write': capabilityServedBy('fail-exec', 'docs:write'),
      },
    };
    writeProjectConfig(repoDir, { runner });

    const unitFile = path.join(repoDir, 'unit.json');
    fs.writeFileSync(unitFile, JSON.stringify({
      id: 'u-exec-fail',
      objective: 'Run failure test',
      capability: 'docs:write',
      writes: [],
    }));

    const res = spawnFgos(['run', '--unit', unitFile, '--dir', repoDir], {
      cwd: repoDir,
      encoding: 'utf8',
      env: { ...process.env, XDG_STATE_HOME: stateDir },
    });

    assert.equal(res.status, 11, `Expected exit 11 (execution-failure), got ${res.status}: ${res.stderr}`);
    const envelope = JSON.parse(res.stdout);
    assert.equal(envelope.contract, 'fgos.v1');
    assert.equal(envelope.data.outcome, 'execution-failure');
  } finally {
    fs.rmSync(repoDir, { recursive: true, force: true });
    fs.rmSync(stateDir, { recursive: true, force: true });
  }
});

test('fgos workflow start detached exits 0 on successful process spawn', () => {
  const { repoDir, stateDir } = setupTestRepo();
  try {
    const unitsFile = path.join(repoDir, 'units.json');
    fs.writeFileSync(unitsFile, JSON.stringify([
      { id: 'u-detach', objective: 'Detached unit', capability: 'unserved-capability-pool' },
    ]));

    const res = spawnFgos(['workflow', 'start', '--units', unitsFile, '--dir', repoDir], {
      cwd: repoDir,
      encoding: 'utf8',
      env: { ...process.env, XDG_STATE_HOME: stateDir },
    });

    assert.equal(res.status, 0, `Expected exit 0 for detached spawn, got ${res.status}: ${res.stderr}`);
    const envelope = JSON.parse(res.stdout);
    assert.equal(envelope.contract, 'fgos.v1');
    assert.equal(envelope.data.status, 'running');

    // The detached advance runs in the repository directory, so the directory cannot be removed (EPERM on Windows)
    // until that process has exited. The start answer names it; wait for it to end, not for the case to settle.
    const advancePid = envelope.data.detached?.pid;
    assert.ok(Number.isInteger(advancePid), `the start answer names the detached advance: ${res.stdout}`);
    const deadline = Date.now() + 30000;
    const alive = () => { try { process.kill(advancePid, 0); return true; } catch (error) { return error.code === 'EPERM'; } };
    while (alive() && Date.now() < deadline) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100);
    assert.equal(alive(), false, 'the detached advance ended before its directory is removed');
  } finally {
    fs.rmSync(repoDir, { recursive: true, force: true });
    fs.rmSync(stateDir, { recursive: true, force: true });
  }
});

test('fgos workflow start --foreground exits with non-zero matching the workflow failure outcome', () => {
  const { repoDir, stateDir } = setupTestRepo();
  try {
    const unitsFile = path.join(repoDir, 'units.json');
    fs.writeFileSync(unitsFile, JSON.stringify([
      { id: 'u-fail', objective: 'Test fail', capability: 'unserved-capability-pool' },
    ]));

    const res = spawnFgos(['workflow', 'start', '--units', unitsFile, '--foreground', '--dir', repoDir], {
      cwd: repoDir,
      encoding: 'utf8',
      env: { ...process.env, XDG_STATE_HOME: stateDir },
    });

    assert.equal(res.status, 4, `Expected exit 4 for failed unit outcome, got ${res.status}`);
    const envelope = JSON.parse(res.stdout);
    assert.equal(envelope.contract, 'fgos.v1');
    assert.equal(envelope.data.status, 'failed');
    assert.equal(envelope.data.outcome, 'policy-refusal');
  } finally {
    fs.rmSync(repoDir, { recursive: true, force: true });
    fs.rmSync(stateDir, { recursive: true, force: true });
  }
});

test('fgos workflow status on a failed run always exits 0', () => {
  const { repoDir, stateDir } = setupTestRepo();
  try {
    const unitsFile = path.join(repoDir, 'units.json');
    fs.writeFileSync(unitsFile, JSON.stringify([
      { id: 'u-fail-read', objective: 'Test fail read', capability: 'unserved-capability-pool' },
    ]));

    const resRun = spawnFgos(['workflow', 'start', '--units', unitsFile, '--foreground', '--dir', repoDir], {
      cwd: repoDir,
      encoding: 'utf8',
      env: { ...process.env, XDG_STATE_HOME: stateDir },
    });
    assert.equal(resRun.status, 4);
    const runData = JSON.parse(resRun.stdout).data;
    assert.equal(runData.status, 'failed');

    const resStatus = spawnFgos(['workflow', 'status', runData.workflowRunId, '--dir', repoDir], {
      cwd: repoDir,
      encoding: 'utf8',
      env: { ...process.env, XDG_STATE_HOME: stateDir },
    });
    assert.equal(resStatus.status, 0, `workflow status must exit 0, got ${resStatus.status}: ${resStatus.stderr}`);
    const statusData = JSON.parse(resStatus.stdout).data;
    assert.equal(statusData.status, 'failed');
    assert.equal(statusData.outcome, 'policy-refusal');
  } finally {
    fs.rmSync(repoDir, { recursive: true, force: true });
    fs.rmSync(stateDir, { recursive: true, force: true });
  }
});
