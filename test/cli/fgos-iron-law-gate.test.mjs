// The Iron Law gate's own boundary and level behavior
// (docs/history/iron-law-gate-human-ux/CONTEXT.md D1/D3/D7/D8).
//
// Two things are proven here, and they are deliberately paired: the gate
// no longer fires when the merge target is a work branch, AND it still
// fires unchanged when the target is trunk. Only the second half proves
// the gate is still alive — a suite carrying just the first would go green
// on a gate that had been deleted outright.
//
// The discriminator differs per call site and the two expressions are NOT
// interchangeable (plan.md A1b): `approve`/`merge next` ask
// `resolveRoot(view, id) === id`, `sync-root` asks `!item.parent`. They
// disagree on an item whose `parent` names an id no longer in the view —
// `resolveRoot` returns the item itself there (root-affinity.mjs:75's
// `!work[parent]` bail), while `sync-root` still targets `fgw/<parent>`.
// The last sync-root test below pins exactly that divergence.

import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import { writeProjectConfig, readProjectConfig } from '../helpers/config-fixture.mjs';
import { assert, path, run, stateView, eventLines, gitHead, commitPending, commitPendingBeforeApprove, envelopeData, initGitCwdMainFast, makeRunnerProposedItemTouching } from './helpers/fgos-cli-harness.mjs';

const GATED_MODULE = 'src/runner/iron-law-gate-probe.mjs';

function writeIronLawLevel(cwd, level) {
  const existing = readProjectConfig(cwd);
  writeProjectConfig(cwd, { ...existing, ironLaw: { level } });
  commitPending(cwd, `config: ironLaw.level = ${level}`);
}

// A root item (no parent) whose own branch touches a gated module, parked
// at awaiting-approval and ready for a real `approve` into trunk.
async function makeGatedRoot(cwd, id) {
  await makeRunnerProposedItemTouching(cwd, id, GATED_MODULE, { verify: `test -f ${GATED_MODULE}` });
  commitPendingBeforeApprove(cwd, id);
}

function ironLawSkipRecords(cwd, id) {
  return eventLines(cwd)
    .map((line) => JSON.parse(line))
    .filter((e) => e.type === 'decision' && e.payload?.id === id && /iron law/i.test(e.payload?.text ?? ''));
}

// ─── D1: the trunk boundary ────────────────────────────────────────────────

test('approve of a ROOT item (target is trunk) whose diff touches a gated module still REFUSES — the gate is alive at the only boundary it guards', async () => {
  const cwd = initGitCwdMainFast();
  await makeGatedRoot(cwd, 'gate-root-trip');

  const headBefore = gitHead(cwd);
  const result = run(cwd, ['approve', 'gate-root-trip']);
  assert.equal(result.status, 4, `a root merges into trunk — the gate must still refuse: ${result.stdout}${result.stderr}`);
  assert.match(result.stderr, /Iron Law/);
  assert.match(result.stderr, new RegExp(GATED_MODULE.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
  assert.equal(gitHead(cwd), headBefore, 'a refused approve attempts no merge');
  assert.equal(stateView(cwd).work['gate-root-trip'].status, 'awaiting-approval');
});

// ─── D3/D7: ironLaw.level, fail-closed to ask ──────────────────────────────

test('a missing ironLaw key fails closed to ask — the root approve above still refuses (D7)', async () => {
  const cwd = initGitCwdMainFast();
  await makeGatedRoot(cwd, 'gate-level-absent');
  assert.ok(
    readProjectConfig(cwd).ironLaw === undefined,
    'this case only means anything while the key is genuinely absent',
  );

  const result = run(cwd, ['approve', 'gate-level-absent']);
  assert.equal(result.status, 4, `absent config must behave exactly like level ask: ${result.stdout}${result.stderr}`);
  assert.match(result.stderr, /Iron Law/);
});

test('an unrecognized ironLaw.level is refused by name and the approve never proceeds, so it never reads as warn (D7)', async () => {
  const cwd = initGitCwdMainFast();
  await makeGatedRoot(cwd, 'gate-level-bogus');
  writeIronLawLevel(cwd, 'whatever');

  const result = run(cwd, ['approve', 'gate-level-bogus']);
  // A refused config file is a validation refusal (exit 4), never the permissive level.
  assert.equal(result.status, 4, `an unknown level is never the permissive one: ${result.stdout}${result.stderr}`);
  assert.match(result.stderr, /config-schema .*ironLaw\.level/, 'the refusal names the config file path that holds the bad level');
  assert.notEqual(stateView(cwd).work['gate-level-bogus'].status, 'delivered', 'the approve did not go through');
});

// ─── D8: the warn-level record ─────────────────────────────────────────────

test('ironLaw.level = warn lets the same root approve through AND writes exactly one decision record with kind engine (D3/D8)', async () => {
  const cwd = initGitCwdMainFast();
  await makeGatedRoot(cwd, 'gate-level-warn');
  writeIronLawLevel(cwd, 'warn');

  const result = run(cwd, ['approve', 'gate-level-warn']);
  assert.equal(result.status, 0, `warn prints and records instead of refusing: ${result.stdout}${result.stderr}`);
  assert.equal(stateView(cwd).work['gate-level-warn'].status, 'delivered');

  const records = ironLawSkipRecords(cwd, 'gate-level-warn');
  assert.equal(records.length, 1, `expected exactly one skip record, got ${records.length}`);
  assert.equal(
    records[0].payload.kind,
    'engine',
    "a machine-written skip must be kind engine — addDecision's own default is design, which the retrospective gate reads as human reflection",
  );
  assert.match(records[0].payload.text, new RegExp(GATED_MODULE.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
});

test('ironLaw.level = ask writes NO skip record when it refuses — the record marks a real skip, never an attempt (D8)', async () => {
  const cwd = initGitCwdMainFast();
  await makeGatedRoot(cwd, 'gate-ask-no-record');
  writeIronLawLevel(cwd, 'ask');

  assert.equal(run(cwd, ['approve', 'gate-ask-no-record']).status, 4);
  assert.equal(ironLawSkipRecords(cwd, 'gate-ask-no-record').length, 0);
});

test('merge next at level warn does NOT skip an Iron-Law item — the pure pre-check reads the same level the real gate does', async () => {
  const cwd = initGitCwdMainFast();
  await makeGatedRoot(cwd, 'gate-merge-next-warn');
  writeIronLawLevel(cwd, 'warn');

  const result = run(cwd, ['merge', 'next']);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  const data = envelopeData(result.stdout);
  assert.equal(data.picked, 'gate-merge-next-warn', 'at warn the candidate is merged, never parked in `skipped`');
  assert.equal(data.skipped, undefined);
});

// ─── tsk-sdr: the acknowledge-path record ──────────────────────────────────
//
// Before this, `--acknowledge-iron-law` on an item that actually tripped
// the gate proceeded silently — no record of any kind distinguished "never
// tripped" from "tripped, human acknowledged". These pin the new record and
// its own distinct wording (never "skipped") against the SAME loose
// `/iron law/i` grep `ironLawSkipRecords` already uses.

test('approve with --acknowledge-iron-law on a gated ROOT proceeds AND writes exactly one "acknowledged" decision record with kind engine, never "skipped" (tsk-sdr)', async () => {
  const cwd = initGitCwdMainFast();
  await makeGatedRoot(cwd, 'gate-ack-approve');

  const result = run(cwd, ['approve', 'gate-ack-approve', '--acknowledge-iron-law']);
  assert.equal(result.status, 0, `an explicit acknowledgment must let the merge through: ${result.stdout}${result.stderr}`);
  assert.equal(stateView(cwd).work['gate-ack-approve'].status, 'delivered');

  const records = ironLawSkipRecords(cwd, 'gate-ack-approve');
  assert.equal(records.length, 1, `expected exactly one Iron Law record, got ${records.length}`);
  assert.equal(records[0].payload.kind, 'engine', 'a machine-written record must be kind engine');
  assert.match(records[0].payload.text, /acknowledged/i);
  assert.doesNotMatch(records[0].payload.text, /skipped/i, 'must stay distinguishable from a warn-level skip record');
});
