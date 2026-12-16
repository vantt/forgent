// checks.test.mjs -- the Node rows `fgos doctor` still bridges (src/setup/registrations.mjs). The Work rows
// `root-drift` and `delivered-not-on-trunk` went with the Work merge verbs (harden-next-round phase 5f).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DOCTOR_CHECKS } from '../../src/setup/registrations.mjs';

test('DOCTOR_CHECKS has exactly the registered setup/doctor checks, with no repo-rule row', () => {
  assert.deepEqual(DOCTOR_CHECKS.map((c) => c.id).sort(), ['domain-registry-compiled']);
});
