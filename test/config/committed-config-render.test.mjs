// The land gate's proof that this repository's committed `.fgos/config.yaml` carries the @fgos:doc lines its schemas
// and standards render. A config-standard or config-schema change landed without its regenerated file is refused
// here; the repair is `fgos config refresh-docs`. How drift is judged is owned by the fgos-config crate (doc-drift
// finding); this file proves only that the committed file is clean of it.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fromDoorJson, nativeDoor } from '../../scripts/lib/native-door.mjs';
import { committedProjectRoot, readRawProjectConfig, writeRawProjectConfig } from '../helpers/config-fixture.mjs';

process.env.FGOS_STATE_HOME = fs.mkdtempSync(path.join(os.tmpdir(), 'committed-config-render-state-'));
const REPO_ROOT = path.join(import.meta.dirname, '..', '..');

// The file alone in a fresh project and an empty machine directory, so no local layer changes the verdict.
const driftOf = (text) => {
  const root = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'committed-config-render-')));
  const project = path.join(root, 'project');
  fs.mkdirSync(project, { recursive: true });
  fs.mkdirSync(path.join(root, 'home/.fgos'), { recursive: true });
  writeRawProjectConfig(project, text);
  const args = { projectRoot: project, globalDir: path.join(root, 'home/.fgos'), class: 'unconfined', rows: ['config-doc-drift'] };
  return fromDoorJson(nativeDoor().config.check(args), { nullPrototype: true }).findings;
};

test('the committed project config has no @fgos:doc line that differs from its render, and a stale line is caught', () => {
  const committed = readRawProjectConfig(committedProjectRoot(REPO_ROOT));
  const stale = driftOf(committed);
  assert.deepEqual(
    stale.map((f) => `${f.path} (line ${f.line})`),
    [],
    'run `fgos config refresh-docs` and commit .fgos/config.yaml with the config-standard change',
  );
  const doc = committed.match(/^( *# @fgos:doc )(.+)$/m);
  assert.ok(doc, 'the committed config carries @fgos:doc lines');
  const drifted = driftOf(committed.replace(doc[0], `${doc[1]}${doc[2]} (hand edited)`));
  assert.equal(drifted.length, 1, 'a hand-edited doc line is reported as drift, so the check above can fail');
});
