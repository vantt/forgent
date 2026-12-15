// The scheduling records are Workflow's own read in the host (packages/workflow/rust/src/records.rs); their cases
// (capability needs, question and actor waits, settled outcomes, stale milestones, legacy prose gates, broken
// ledgers) are owned by packages/workflow/rust/tests/projection.rs. This file keeps the one wiring proof: the host
// route reaches that read and keeps the CLI envelope.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import { conductorWorkflow, openCase } from '../helpers/workflow-case-fixture.mjs';
import { workflowRecords } from '../helpers/workflow-status.mjs';

test('the host answers the records of two parallel open activities with the approved frame cap', () => {
  const workflow = conductorWorkflow({ activities: [
    { id: 'left', entry: ['request-received'], produces: ['plan-ready'], effects: 'none', unit: { capability: 'review' } },
    { id: 'right', entry: ['request-received'], produces: ['findings-report'], effects: 'none', unit: { capability: 'advise' } },
  ], decisions: [] });
  const run = openCase({ workflow });
  assert.deepEqual(workflowRecords({ repoRoot: run.repoRoot }), {
    records: [
      { item: run.caseId, step: 'left', needs: { kind: 'capability', ref: 'review', maxRounds: 8 } },
      { item: run.caseId, step: 'right', needs: { kind: 'capability', ref: 'advise', maxRounds: 8 } },
    ],
    closedItems: [],
  });
});
