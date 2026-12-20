// Owning proof: the Windows leg of the CI workflow is advisory and the macOS leg is required. No other test reads
// `.github/workflows/ci.yml` (test/runner/frozen-judge.test.mjs only classifies the file as
// frozen), so a dropped `continue-on-error` on Windows, a `continue-on-error` back on macOS, or a `needs`
// edge onto a leg would pass unnoticed.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { parseYaml } from '../../scripts/lib/yaml.mjs';
import { REPO_ROOT } from '../../scripts/run-tests.mjs';

const CI_WORKFLOW = path.join(REPO_ROOT, '.github', 'workflows', 'ci.yml');

const asList = (needs) => (Array.isArray(needs) ? needs : needs == null ? [] : [needs]);

/** Problems that would let the advisory Windows leg fail the run, make the macOS leg advisory, or gate another job. */
export function advisoryLegProblems(doc) {
  const jobs = doc.jobs ?? {};
  const legs = Object.keys(jobs).filter((id) => id.startsWith('cross-os-'));
  const problems = [];
  if (legs.length === 0) problems.push('no cross-os-* job found');
  for (const id of legs) {
    const advisory = id === 'cross-os-windows';
    if (advisory && jobs[id]['continue-on-error'] !== true) problems.push(`${id}: continue-on-error is not true`);
    if (!advisory && jobs[id]['continue-on-error'] != null) problems.push(`${id}: is a required leg but sets continue-on-error`);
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

test('the Windows leg of the CI workflow can fail without failing the run, the macOS leg cannot, and no leg gates another job', () => {
  assert.deepEqual(advisoryLegProblems(parsed()), []);
});

test('the advisory-leg check reports a Windows leg that blocks the run, an advisory macOS leg and a leg that gates another job', () => {
  const broken = parsed();
  broken.jobs['cross-os-windows']['continue-on-error'] = false;
  broken.jobs['cross-os-macos']['continue-on-error'] = true;
  broken.jobs['assets-check'].needs = ['cross-os-windows'];
  assert.deepEqual(advisoryLegProblems(broken), [
    'cross-os-macos: is a required leg but sets continue-on-error',
    'cross-os-windows: continue-on-error is not true',
    'assets-check: needs the advisory leg cross-os-windows',
  ]);
});
