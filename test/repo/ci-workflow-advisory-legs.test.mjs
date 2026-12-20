// Owning proof: no cross-os leg of the CI workflow is advisory: Windows and macOS are required like Linux. No other
// test reads `.github/workflows/ci.yml` (test/runner/frozen-judge.test.mjs only classifies the file as
// frozen), so a `continue-on-error` put back on a leg, a leg that stops waiting for the Linux jobs, or a `needs`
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

/** Problems that would let a cross-os leg fail without failing the run, or gate another job. */
export function advisoryLegProblems(doc) {
  const jobs = doc.jobs ?? {};
  const legs = Object.keys(jobs).filter((id) => id.startsWith('cross-os-'));
  const problems = [];
  for (const os of ['windows', 'macos']) {
    if (!legs.some((id) => id.startsWith(`cross-os-${os}`))) problems.push(`no cross-os-${os} job found`);
  }
  for (const id of legs) {
    if (jobs[id]['continue-on-error'] != null) problems.push(`${id}: is a required leg but sets continue-on-error`);
    const needs = asList(jobs[id].needs);
    for (const linux of ['test', 'rust-workspace']) {
      if (!needs.includes(linux)) problems.push(`${id}: needs does not include ${linux}`);
    }
  }
  for (const [id, job] of Object.entries(jobs)) {
    for (const leg of legs) {
      if (asList(job.needs).includes(leg)) problems.push(`${id}: needs the leg ${leg}`);
    }
  }
  return problems;
}

const parsed = () => parseYaml(fs.readFileSync(CI_WORKFLOW, 'utf8'), { filename: CI_WORKFLOW });

test('no cross-os leg of the CI workflow can fail without failing the run, and no leg gates another job', () => {
  assert.deepEqual(advisoryLegProblems(parsed()), []);
});

test('the advisory-leg check reports an advisory leg, a leg that stops waiting for Linux and a leg that gates another job', () => {
  const broken = parsed();
  broken.jobs['cross-os-windows-cargo']['continue-on-error'] = true;
  broken.jobs['cross-os-windows-npm'].needs = ['test'];
  broken.jobs['cross-os-macos']['continue-on-error'] = false;
  broken.jobs['assets-check'].needs = ['cross-os-windows-npm'];
  assert.deepEqual(advisoryLegProblems(broken), [
    'cross-os-macos: is a required leg but sets continue-on-error',
    'cross-os-windows-cargo: is a required leg but sets continue-on-error',
    'cross-os-windows-npm: needs does not include rust-workspace',
    'assets-check: needs the leg cross-os-windows-npm',
  ]);
});
