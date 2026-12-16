// Owning proof: the macOS and Windows legs of the CI workflow are advisory. No other test reads
// `.github/workflows/ci.yml` (test/runner/frozen-judge.test.mjs only classifies the file as
// frozen), so a dropped `continue-on-error` or a `needs` edge onto a leg would pass unnoticed.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { parseYaml } from '../../scripts/lib/yaml.mjs';
import { REPO_ROOT } from '../../scripts/run-tests.mjs';

const CI_WORKFLOW = path.join(REPO_ROOT, '.github', 'workflows', 'ci.yml');

const asList = (needs) => (Array.isArray(needs) ? needs : needs == null ? [] : [needs]);

/** Problems that would let a cross-OS leg fail the run or gate another job. */
export function advisoryLegProblems(doc) {
  const jobs = doc.jobs ?? {};
  const legs = Object.keys(jobs).filter((id) => id.startsWith('cross-os-'));
  const problems = [];
  if (legs.length === 0) problems.push('no cross-os-* job found');
  for (const id of legs) {
    if (jobs[id]['continue-on-error'] !== true) problems.push(`${id}: continue-on-error is not true`);
    const needs = asList(jobs[id].needs);
    for (const linux of ['test', 'rust-workspace']) {
      if (!needs.includes(linux)) problems.push(`${id}: needs does not include ${linux}`);
    }
  }
  for (const [id, job] of Object.entries(jobs)) {
    for (const leg of legs) {
      if (asList(job.needs).includes(leg)) problems.push(`${id}: needs the advisory leg ${leg}`);
    }
  }
  return problems;
}

const parsed = () => parseYaml(fs.readFileSync(CI_WORKFLOW, 'utf8'), { filename: CI_WORKFLOW });

test('a cross-OS leg of the CI workflow can fail without failing the run or gating another job', () => {
  assert.deepEqual(advisoryLegProblems(parsed()), []);
});

test('the advisory-leg check reports a leg that blocks the run or gates another job', () => {
  const broken = parsed();
  broken.jobs['cross-os-macos']['continue-on-error'] = false;
  broken.jobs['addon-reproducibility'].needs = ['cross-os-windows'];
  assert.deepEqual(advisoryLegProblems(broken), [
    'cross-os-macos: continue-on-error is not true',
    'addon-reproducibility: needs the advisory leg cross-os-windows',
  ]);
});
