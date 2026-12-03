// Records the golden vectors of the Rust controller (packages/run-supervisor/rust/src/controller/). No Node module of
// src/run-supervisor/ is left to run, so the one live section reads the config standard directly.
// Run: node test/golden-recorders/run-supervisor-controller.recorder.mjs
// Each live section writes one file under packages/run-supervisor/contracts/controller/.
// Dead-source fixtures stay on disk; their Rust readers own them:
//   lease.v1.json      → packages/run-supervisor/rust/tests/controller_lease.rs
//   launch.v1.json     → packages/run-supervisor/rust/tests/controller_launch.rs
//   trust-store.v1.json → packages/run-supervisor/rust/tests/controller_trust_store.rs
//   cwd-lock.v1.json   → packages/run-supervisor/rust/tests/controller_cwd_lock.rs
//   runtime-dir.v1.json → packages/run-supervisor/rust/tests/controller_runtime_dir.rs
//   cancel.v1.json     → packages/run-supervisor/rust/tests/controller_cancel.rs
//   sweep.v1.json      → packages/run-supervisor/rust/tests/controller_sweep.rs (open_attempt_dirs_match_the_recorded_listing)

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const outDir = path.join(root, 'packages', 'run-supervisor', 'contracts', 'controller');
fs.mkdirSync(outDir, { recursive: true });

export function write(name, body) {
  fs.writeFileSync(path.join(outDir, name), `${JSON.stringify(body, null, 2)}\n`);
}

// The native door first: loading it from inside the config/yaml import cycle fails on a missing export.
await import('../../src/native/door.mjs');

export const scratch = (prefix) => fs.mkdtempSync(path.join(os.tmpdir(), prefix));

// SECTION: config (layering from the contract over core/config-standard/dispatch.yaml; no dead import)
{
  const standardText = fs.readFileSync(path.join(root, 'core', 'config-standard', 'dispatch.yaml'), 'utf8');
  const standardOf = (key) => Number(new RegExp(`^  ${key}: (\\d+)$`, 'm').exec(standardText)[1]);
  const standard = { gateKillGraceMs: standardOf('gateKillGraceMs'), cancelWaitMs: standardOf('cancelWaitMs') };
  const cases = [
    { name: 'standard only', global: null, project: null },
    { name: 'global overrides the grace', global: { gateKillGraceMs: 2000 }, project: null },
    { name: 'project overrides the wait, global the grace', global: { gateKillGraceMs: 2000 }, project: { cancelWaitMs: 3000 } },
    { name: 'project beats global', global: { cancelWaitMs: 9000 }, project: { cancelWaitMs: 3000 } },
  ].map((entry) => {
    const pick = (key) => {
      if (entry.project?.[key] !== undefined) return { value: entry.project[key], source: 'project' };
      if (entry.global?.[key] !== undefined) return { value: entry.global[key], source: 'global' };
      return { value: standard[key], source: 'standard' };
    };
    return { ...entry, gateKillGrace: pick('gateKillGraceMs'), cancelWait: pick('cancelWaitMs') };
  });
  write('config.v1.json', { v: 1, source: 'dispatch gateKillGraceMs/cancelWaitMs layering from the contract over core/config-standard/dispatch.yaml', cases });
}

// SECTION: sweep listing — fixed corpus already under sweep.v1.json; open dirs walked inline only if re-recording.
// The dead client.mjs listOpenAttemptDirs is owned by packages/run-supervisor/rust/tests/controller_sweep.rs.
