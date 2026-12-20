// doctor-registry.test.mjs — the doctor registry (packages/distribution/contracts/doctor-registry.v1.json) against
// the documents that list it (the Data Dictionary rows, the install-and-doctor how-to), and the release's own
// definition checks the packaged-definitions helper runs. Every row and fix is the Rust host's; the host pins its
// adapters against the registry itself (apps/fgos/src/wiring/doctor/mod.rs, `registry`).
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { execFileSync, spawnSync } from 'node:child_process';
import { registryEntries } from './helpers/setup-checks-harness.mjs';
import { allAgentYamlFiles, checkAgentClaimsResolve, checkDomainWorkflowOperationsCoverage, checkTaskSpecsResolve, findWorkflowStageOperationProblems, readAgentSkills } from '../helpers/packaged-definitions.mjs';
import { writeProjectConfig } from '../helpers/config-fixture.mjs';
import { windowsGap } from '../cli/helpers/windows-gaps.mjs';

// The claude-plugin-marketplace row runs the `claude` CLI when it is on PATH. FGOS_CLAUDE_COMMAND (the row's
// test-only seam) points it at a path that never exists for this whole test file's process, so no test here ever
// runs the real `claude`.
process.env.FGOS_CLAUDE_COMMAND = '/nonexistent/fgos-test-claude-binary';

const SPEC_PATH = new URL('../../docs/platform/packaging-distribution/contracts/setup-doctor-registry.md', import.meta.url);

/**
 * The ids a Data Dictionary row enumerates after its "Today's registered
 * ..." marker — the backticked tokens up to the end of that sentence, so
 * the row's surrounding prose (which backticks `registerCheck`, module
 * paths, and command names too) is never mistaken for an entry.
 */
function specEnumeratedIds(marker) {
  const spec = fs.readFileSync(SPEC_PATH, 'utf8');
  const start = spec.indexOf(marker);
  assert.notEqual(start, -1, `setup-doctor-registry.md no longer contains the marker "${marker}"`);
  const rest = spec.slice(start + marker.length);
  const end = rest.indexOf('. ');
  assert.notEqual(end, -1, `the "${marker}" enumeration is not terminated by a sentence break`);
  return [...rest.slice(0, end).matchAll(/`([^`]+)`/g)].map((m) => m[1]);
}

// ─── spec/registry agreement. Data Dictionary #7 and #7b used to say the
// list "grows without a spec update whenever a module registers a new one",
// which let it rot: a module registered `claude-plugin-marketplace` as both
// a check and a fix without touching the spec, and nothing noticed until a
// person audited by hand. Those rows now carry the opposite obligation —
// they name every registered entry, and a module adding one updates the row
// in the same change. These two tests are what makes that obligation real
// instead of a sentence nobody enforces.

test('Data Dictionary #7 names exactly the registry\'s doctor checks — no missing entry, no stale one', () => {
  assert.deepEqual(
    specEnumeratedIds("Today's registered checks: ").slice().sort(),
    registryEntries().rows.map((row) => row.id).sort(),
  );
});

test('Data Dictionary #7b names exactly the registry\'s doctor fixes — no missing entry, no stale one', () => {
  assert.deepEqual(
    specEnumeratedIds("Today's registered fixes: ").slice().sort(),
    registryEntries().fixes.map((fix) => fix.id).sort(),
  );
});

test('task-spec and workflow-operation checks still fail when the install root lacks its own task-specs', () => {
  const emptyRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-broken-install-'));
  try {
    const specs = checkTaskSpecsResolve(emptyRoot);
    assert.equal(specs.passed, false);
    assert.match(specs.message, /missing task-spec file/);
    const coverage = checkDomainWorkflowOperationsCoverage(emptyRoot);
    assert.equal(coverage.passed, false);
    assert.match(coverage.message, /not found/);
  } finally {
    fs.rmSync(emptyRoot, { recursive: true, force: true });
  }
});

// --- workflow step operations validation (Step 02 / D19) ---
// These fixtures state a workflow's operations as `operationMap`/`skillMap` keyed by step; the check
// reads Workflow definitions (`steps[].operations`, `steps[].skill`), so they are lifted into that shape.
function asWorkflowDomains(domains) {
  const lifted = {};
  for (const [domainName, domain] of Object.entries(domains)) {
    const workflows = {};
    for (const [wfName, wf] of Object.entries(domain.workflows ?? {})) {
      workflows[wfName] = {
        steps: Object.entries(wf.operationMap ?? {}).map(([id, operations]) => ({
          id,
          operations,
          ...(wf.skillMap?.[id] ? { skill: wf.skillMap[id] } : {}),
        })),
      };
    }
    lifted[domainName] = { ...domain, workflows };
  }
  return lifted;
}


test('findWorkflowStageOperationProblems passes on the live repository setup', () => {
  const problems = findWorkflowStageOperationProblems();
  assert.deepEqual(problems, []);
});

test('findWorkflowStageOperationProblems fails when operation taskSpec does not resolve', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              { id: 'bad-task', taskSpec: 'nonexistent-task-spec-file', role: 'implementer', skills: ['fgos-coding-planning'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.equal(problems.length > 0, true);
  assert.match(problems[0], /nonexistent-task-spec-file/);
});

test('findWorkflowStageOperationProblems fails when operation role is not in roleGraph.roles', () => {
  const customDomains = {
    coding: {
      roleGraph: {
        roles: ['implementer', 'researcher'],
      },
      workflows: {
        feature: {
          operationMap: {
            planning: [
              { id: 'shape-plan', taskSpec: 'shape-plan', role: 'unknown-role-xyz', skills: ['fgos-coding-planning'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.equal(problems.length > 0, true);
  assert.match(problems[0], /unknown-role-xyz/);
});

test('findWorkflowStageOperationProblems fails when operation skill is not provided by any agent-type', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              { id: 'shape-plan', taskSpec: 'shape-plan', role: 'implementer', skills: ['fgos-completely-fake-skill-123'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.equal(problems.length > 0, true);
  assert.match(problems[0], /fgos-completely-fake-skill-123/);
});

test('findWorkflowStageOperationProblems fails when operation reason has no matching roleGraph edge', () => {
  const customDomains = {
    coding: {
      roleGraph: {
        roles: ['implementer', 'reviewer'],
        edges: {
          planning: [
            { from: 'implementer', to: 'researcher', reason: 'consult', mode: 'sync' },
          ],
        },
      },
      workflows: {
        feature: {
          operationMap: {
            planning: [
              { id: 'validate-plan', taskSpec: 'validate-plan', role: 'reviewer', reason: 'review', skills: ['fgos-coding-validating'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.equal(problems.length > 0, true);
  assert.match(problems[0], /does not match any legal roleGraph edge/);
});

test('findWorkflowStageOperationProblems fails when multiple operations are marked primary: true', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              { id: 'shape-plan', primary: true, taskSpec: 'shape-plan', role: 'implementer', skills: ['fgos-coding-planning'] },
              { id: 'scout-blast-radius', primary: true, taskSpec: 'scout-blast-radius', role: 'researcher', skills: ['fgos-researching'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.equal(problems.length > 0, true);
  assert.match(problems[0], /2 operations marked primary: true/);
});

test('findWorkflowStageOperationProblems fails when the primary operation does not carry the step skill', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          skillMap: { planning: 'fgos-coding-planning' },
          operationMap: {
            planning: [
              { id: 'validate-plan', primary: true, taskSpec: 'validate-plan', role: 'reviewer', skills: ['fgos-coding-validating'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.ok(problems.some((p) => p.includes('does not include step skill')));
});

test('findWorkflowStageOperationProblems fails when policy rigor or preferPersona is invalid', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              {
                id: 'shape-plan',
                taskSpec: 'shape-plan',
                role: 'implementer',
                skills: ['fgos-coding-planning'],
                policy: { rigor: 'ultra-mega-rigor', preferPersona: 'alien-persona' },
              },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.equal(problems.length >= 2, true);
  assert.ok(problems.some((p) => p.includes('policy.rigor')));
  assert.ok(problems.some((p) => p.includes('policy.preferPersona')));
});

test('findWorkflowStageOperationProblems fails on invalid dispatch mode or human-only with executor policy', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              {
                id: 'bad-dispatch',
                taskSpec: 'shape-plan',
                role: 'implementer',
                skills: ['fgos-coding-planning'],
                dispatch: 'robot-only',
              },
              {
                id: 'bad-human-only',
                taskSpec: 'shape-plan',
                role: 'implementer',
                skills: ['fgos-coding-planning'],
                dispatch: 'human-only',
                policy: { preferExecutor: 'claude' },
              },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.ok(problems.some((p) => p.includes('invalid dispatch mode "robot-only"')));
  assert.ok(problems.some((p) => p.includes('dispatch: human-only operation must not declare executor policy')));
});

test('findWorkflowStageOperationProblems fails on invalid preferExecutor or visibility, and refuses the removed fallbackExecutors key', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              {
                id: 'op1',
                taskSpec: 'shape-plan',
                role: 'implementer',
                skills: ['fgos-coding-planning'],
                policy: {
                  preferExecutor: 'does-not-exist',
                  visibility: 'opaque',
                },
              },
              {
                id: 'op2',
                taskSpec: 'shape-plan',
                role: 'implementer',
                skills: ['fgos-coding-planning'],
                policy: {
                  fallbackExecutors: ['pi'],
                },
              },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.ok(problems.some((p) => p.includes('policy.preferExecutor "does-not-exist" is not a recognized executor')));
  assert.ok(problems.some((p) => p.includes('policy.visibility "opaque" must be "headless" or "visible"')));
  assert.ok(problems.some((p) => p.includes('policy contains disallowed key(s) [fallbackExecutors]')));
});

test('findWorkflowStageOperationProblems fails on duplicate operation id or empty id', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              { id: 'duplicate-id', taskSpec: 'shape-plan', role: 'implementer', skills: ['fgos-coding-planning'] },
              { id: 'duplicate-id', taskSpec: 'shape-plan', role: 'implementer', skills: ['fgos-coding-planning'] },
              { id: '', taskSpec: 'shape-plan', role: 'implementer', skills: ['fgos-coding-planning'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.ok(problems.some((p) => p.includes('duplicate operation id "duplicate-id"')));
  assert.ok(problems.some((p) => p.includes('operation id must be a non-empty string')));
});

test('findWorkflowStageOperationProblems fails when required fields taskSpec, role, or skills are missing or empty', () => {
  const customDomains = {
    coding: {
      roleGraph: {
        roles: ['implementer', 'researcher', 'reviewer'],
      },
      workflows: {
        feature: {
          operationMap: {
            planning: [
              { id: 'missing-taskSpec', role: 'implementer', skills: ['fgos-coding-planning'] },
              { id: 'missing-role', taskSpec: 'shape-plan', skills: ['fgos-coding-planning'] },
              { id: 'missing-skills', taskSpec: 'shape-plan', role: 'implementer' },
              { id: 'empty-skills', taskSpec: 'shape-plan', role: 'implementer', skills: [] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.ok(problems.some((p) => p.includes('missing-taskSpec') && p.includes('taskSpec must be a non-empty string')));
  assert.ok(problems.some((p) => p.includes('missing-role') && p.includes('role must be a non-empty string in roleGraph.roles')));
  assert.ok(problems.some((p) => p.includes('missing-skills') && p.includes('skills must be an array of strings')));
  assert.ok(problems.some((p) => p.includes('empty-skills') && p.includes('skills must be a non-empty array of skill names')));
});

test('findWorkflowStageOperationProblems strictly enforces role as TARGET role (to) for reason edges', () => {
  const customDomains = {
    coding: {
      roleGraph: {
        roles: ['implementer', 'researcher', 'reviewer'],
        edges: {
          executing: [
            // reviewer -> researcher (consult)
            { from: 'reviewer', to: 'researcher', reason: 'consult', mode: 'sync' },
          ],
        },
      },
      workflows: {
        feature: {
          operationMap: {
            executing: [
              // An operation declaring role: reviewer with reason: consult should NOT match reviewer -> researcher edge
              // because reviewer is the SOURCE (from), not the TARGET (to).
              { id: 'bad-target-op', taskSpec: 'resolve-question', role: 'reviewer', reason: 'consult', skills: ['fgos-researching'] },
              // While role: researcher with reason: consult correctly matches
              { id: 'good-target-op', taskSpec: 'resolve-question', role: 'researcher', reason: 'consult', skills: ['fgos-researching'] },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.ok(problems.some((p) => p.includes('bad-target-op') && p.includes('does not match any legal roleGraph edge')));
  assert.ok(!problems.some((p) => p.includes('good-target-op')));
});

test('findWorkflowStageOperationProblems fails when policy contains disallowed keys', () => {
  const customDomains = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: [
              {
                id: 'shape-plan',
                taskSpec: 'shape-plan',
                role: 'implementer',
                skills: ['fgos-coding-planning'],
                policy: {
                  rigor: 'standard',
                  model: 'gpt-5.5',
                  timeoutMs: 999999,
                  prompt: 'Do something',
                },
              },
            ],
          },
        },
      },
    },
  };
  const problems = findWorkflowStageOperationProblems(asWorkflowDomains(customDomains));
  assert.ok(problems.some((p) => p.includes('policy contains disallowed key(s) [model, timeoutMs, prompt]')));
});

test('findWorkflowStageOperationProblems fails when a step\'s operations is not an array', () => {
  const customDomainsNonArray = {
    coding: {
      workflows: {
        feature: {
          operationMap: {
            planning: 'not-an-array-string',
            discovery: { id: 'not-an-array-obj' },
          },
        },
      },
    },
  };
  const problemsNonArray = findWorkflowStageOperationProblems(asWorkflowDomains(customDomainsNonArray));
  assert.ok(problemsNonArray.some((p) => p.includes('coding.feature.planning.operations: must be an array of operation objects')));
  assert.ok(problemsNonArray.some((p) => p.includes('coding.feature.discovery.operations: must be an array of operation objects')));
});

test('the mailbox-hook doctor row reads the record the way fgos mailbox status does: none yet, ok, and an untrusted record fails', { skip: windowsGap('mailbox-record') }, () => {
  const host = process.env.FGOS_HOST_BIN;
  assert.ok(host, 'FGOS_HOST_BIN is not set: run this file through node scripts/run-tests.mjs');
  const temp = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-mailbox-doctor-')));
  const project = path.join(temp, 'project');
  const home = path.join(temp, 'home');
  const record = path.join(project, '.fgos', 'runtime', 'mailbox', 'record');
  const env = { ...process.env, HOME: home, USERPROFILE: home, FGOS_STATE_ROOT: path.join(temp, 'state'), FGOS_SESSION_ID: 'doctor-test' };
  const row = () => {
    const run = spawnSync(host, ['doctor', '--json'], { cwd: project, env, encoding: 'utf8' });
    return JSON.parse(run.stdout).data.checks.find((c) => c.id === 'mailbox-hook');
  };
  try {
    fs.mkdirSync(home);
    execFileSync('git', ['init', '-q', project]);
    fs.mkdirSync(path.join(project, '.fgos'));
    writeProjectConfig(project, { mailbox: { enabled: true } });

    const none = row();
    assert.equal(none.passed, true, none.message);
    assert.match(none.message, /record: none yet/);
    assert.equal(fs.existsSync(path.join(project, '.fgos', 'runtime')), false, 'the row created nothing');

    // A refused send opens the record and counts the refusal.
    const sent = spawnSync(host, ['mailbox', 'send', '--to', 'nobody', 'hi'], { cwd: project, env, encoding: 'utf8' });
    assert.equal(sent.status, 1, sent.stdout + sent.stderr);
    const snapshot = fs.readFileSync(path.join(record, 'snapshot.json'));
    const ok = row();
    assert.equal(ok.passed, true, ok.message);
    assert.match(ok.message, /record: ok \(0 head\(s\), 0 pending\)/);
    assert.deepEqual(fs.readFileSync(path.join(record, 'snapshot.json')), snapshot, 'the row wrote nothing');

    fs.chmodSync(record, 0o777);
    const broken = row();
    assert.equal(broken.passed, false, 'an untrusted record stops delivery: readiness, not an incident');
    assert.match(broken.message, /record cannot be read: record-dir-untrusted.*fgos mailbox status/);
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
});

test('agent-claims-resolve accepts a requires-skill claim only when an agent provides it and the skill is owned', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-claims-two-sided-'));
  try {
    const write = (rel, text) => {
      fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
      fs.writeFileSync(path.join(root, rel), text);
    };
    const claim = (skill) => write('core/task-specs/job.md', `# task-spec: job\n\ndomain: core | role: worker | requires-skill: ${skill}\n`);
    write('core/skills/real-skill/SKILL.md', '---\nname: real-skill\ndescription: a skill\n---\n# real\n');
    write('core/agents/worker.yaml', 'name: worker\nskills: [real-skill, dead-skill]\n');
    const run = () => checkAgentClaimsResolve(root);

    claim('dead-skill');
    const unowned = run();
    assert.equal(unowned.passed, false, 'an agent provides the name but no skill source owns it');
    assert.match(unowned.message, /"dead-skill"/);
    assert.match(unowned.message, /not an owned skill/);
    assert.doesNotMatch(unowned.message, /no agent-type provides/);

    claim('real-skill');
    write('core/agents/worker.yaml', 'name: worker\nskills: [other]\n');
    const unprovided = run();
    assert.equal(unprovided.passed, false, 'the skill is owned but no agent provides it');
    assert.match(unprovided.message, /no agent-type provides it/);
    assert.doesNotMatch(unprovided.message, /not an owned skill/);

    write('core/agents/worker.yaml', 'name: worker\nskills: [real-skill]\n');
    const both = run();
    assert.equal(both.passed, true, both.message);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('the claims walk reads agent definitions in the door tier order: first tier wins, the project\'s own domains/ is not read', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-claims-tiers-'));
  try {
    const write = (rel, text) => {
      fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
      fs.writeFileSync(path.join(root, rel), text);
    };
    write('core/agents/worker.yaml', 'name: worker\nskills: [from-core]\n');
    write('fgos/agents/worker.yaml', 'name: worker\nskills: [from-workspace]\n');
    write('domains/ghost/agents/ghost.yaml', 'name: ghost\nskills: [from-ghost]\n');
    const { agentSkillsMap, problems } = readAgentSkills(allAgentYamlFiles(root));
    assert.deepEqual(problems, []);
    assert.deepEqual([...agentSkillsMap.get('worker')], ['from-workspace']);
    assert.equal(agentSkillsMap.has('ghost'), false);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

// ─── the registry contract. The doctor's ids, order, descriptions and owners are the registry's; every entry is a
// Rust component's.

test('an owner is rust:<component>', () => {
  const { rows, fixes } = registryEntries();
  for (const { id, owner } of [...rows, ...fixes]) {
    assert.match(owner, /^rust:[a-z][a-z-]*$/, `${id}: ${owner}`);
  }
});

test('every row of the registry says what it checks, in one sentence of its own', () => {
  const { rows } = registryEntries();
  for (const row of rows.filter((entry) => entry.description !== undefined)) {
    assert.ok(row.description.trim().length > 10, `${row.id} has no description`);
  }
});

// ─── the install-and-doctor how-to lists the registry's rows. Its catalog (section 4.7) is generated from the
// registry contract by scripts/render-doctor-howto-tables.mjs, and the hand-written tables above it may name only
// rows the registry still has, so the how-to cannot lag the doctor again.

test('the how-to lists every doctor row and its registered fix exactly as the registry gives them', async () => {
  const { HOWTO_PATH, withCatalog, catalogRows } = await import('../../scripts/render-doctor-howto-tables.mjs');
  const text = fs.readFileSync(HOWTO_PATH, 'utf8');
  assert.equal(text, withCatalog(text), 'docs/how-to doctor catalog is stale: run node scripts/render-doctor-howto-tables.mjs');
  assert.deepEqual(catalogRows().map((row) => row.id), registryEntries().rows.map((row) => row.id), 'the catalog and the registry expand to different rows');
});

test('the how-to names no doctor row the registry lacks in its hand-written tables', async () => {
  const { HOWTO_PATH, catalogRows } = await import('../../scripts/render-doctor-howto-tables.mjs');
  const known = new Set(catalogRows().map((row) => row.id));
  const handWritten = fs.readFileSync(HOWTO_PATH, 'utf8').split('<!-- doctor-catalog:begin -->')[0];
  const named = [...handWritten.matchAll(/^\| `([A-Za-z0-9-]+)` \|/gm)].map((m) => m[1]);
  assert.ok(named.length > 40, 'the hand-written tables were not found');
  assert.deepEqual(named.filter((id) => !known.has(id)), [], 'the how-to names rows the registry no longer has');
});
