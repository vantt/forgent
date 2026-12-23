// test/workflow/guide-schema.test.mjs — a Workflow run records the normalised guide of its definition in its start
// snapshot. The guide model itself (playbook and explicit forms, the load errors) is proved in Rust:
// packages/workflow/rust/tests/definition.rs replays every definition the retired Node kernel validated
// (packages/workflow/contracts/definition/validate.v1.json) and judges the shipped guides over the live catalog.

import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

import { eventsOf } from '../helpers/workflow-case-fixture.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';
import { compileWorkflows } from '../helpers/compile-workflows.mjs';

const ROOT = path.resolve('.');
const made = [];
after(() => {
  for (const dir of made) fs.rmSync(dir, { recursive: true, force: true });
});

// The guide the definition below normalises to, as the retired Node kernel normalised it (frozen in harden 5n).
const NORMALISED_GUIDE = {
  "id": "snapshot-test",
  "kind": "playbook",
  "purpose": null,
  "roles": [],
  "milestones": [
    {
      "id": "only.settled",
      "subject": "unit reports of only",
      "evidence": "unit-report",
      "acceptedBy": "runner"
    }
  ],
  "activities": [
    {
      "id": "only",
      "entry": [],
      "produces": [
        "only.settled"
      ],
      "effects": "none"
    }
  ],
  "decisions": [],
  "must": [
    {
      "id": "blind",
      "guard": "independence-blind",
      "subject": "only.settled",
      "reason": "independent seats"
    }
  ],
  "unenforced": [],
  "frameDefaults": null,
  "closure": []
};

test('a run records the normalised guide in its start snapshot', async () => {
  const repo = makeFixtureDir('fgos-guide-snapshot-');
  made.push(repo);
  execFileSync('git', ['init', '-b', 'main'], { cwd: repo, stdio: 'ignore' });
  execFileSync('git', ['-c', 'user.name=Guide Test', '-c', 'user.email=guide@test.local', 'commit', '--allow-empty', '-m', 'fixture'], { cwd: repo, stdio: 'ignore' });
  const raw = {
    id: 'snapshot-test',
    steps: [{ id: 'only' }],
    must: [{ id: 'blind', guard: 'independence-blind', subject: 'only.settled', reason: 'independent seats' }],
  };
  fs.mkdirSync(path.join(repo, 'core', 'workflows'), { recursive: true });
  fs.writeFileSync(path.join(repo, 'core', 'workflows', 'snapshot-test.json'), JSON.stringify(raw));
  compileWorkflows(repo);
  const started = spawnFgos(['workflow', 'start', 'snapshot-test', '--foreground', '--json', '--dir', repo], { cwd: repo, encoding: 'utf8' });
  assert.equal(started.status, 0, started.stderr);
  const state = JSON.parse(started.stdout).data;
  assert.equal(state.status, 'completed');
  const [start] = eventsOf({ repoRoot: repo, caseId: state.workflowRunId });
  assert.equal(start.type, 'workflow.start');
  assert.deepEqual(start.payload.workflow.guide, NORMALISED_GUIDE);
  assert.deepEqual(start.payload.workflow.guide.must.map((m) => m.guard), ['independence-blind']);
});
